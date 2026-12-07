"""Rebuild the source-aware rbel core and verify its Wasm successor."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
COMMAND = ROOT / 'implementation/native/wasm/command'
sys.path.insert(0, str(Path(__file__).resolve().parent))
from check import extract, published_fragment
sys.path.insert(0, str(COMMAND))
from module_loader import load_bundle


def source_tree(source):
    """A balanced tree of seed-readable strings, stored as one quoted constant."""
    chunks = [part.replace('\\', '\\\\').replace('"', '\\"').encode('utf-8')
              for part in (source[i:i + 96] for i in range(0, len(source), 96))]
    tree = [b'"' + chunk + b'"' for chunk in chunks]
    while len(tree) > 1:
        tree = [b'(' + tree[i] + b' . ' + tree[i + 1] + b')'
                if i + 1 < len(tree) else tree[i] for i in range(0, len(tree), 2)]
    return tree[0]


def composition():
    paths = [COMMAND / 'frontend.rbel.md', ROOT / 'rbel.md', *[ROOT / 'literate' / name for name in
             ['reader.rbel.md', 'integers.rbel.md', 'floats.rbel.md']],
             COMMAND.parent / 'self-compiler.rbel.md', COMMAND.parent / 'core-runtime.rbel.md',
             COMMAND / 'modules.rbel.md', COMMAND / 'bel-values.rbel.md', COMMAND / 'macro-evaluator.rbel.md',
             COMMAND / 'macros.rbel.md', COMMAND / 'bel-data.rbel.md', COMMAND / 'live-compile.rbel.md', COMMAND / 'dynamic-compile.rbel.md']
    snapshots = {p:p.read_bytes() for p in paths}
    def component_source(path):
        data = snapshots[path]
        if path.suffix != '.md':
            return data
        if path.parent == ROOT / 'literate' or path == ROOT / 'rbel.md':
            return extract(data.decode('utf-8'))[0]
        return published_fragment(path, data)

    pieces = [component_source(path) for path in paths]
    # The compiler stages macros in its own heap. Each emitted Bel world
    # carries its evaluator, resumable frames, and scheduler as rbel source.
    runtime = [COMMAND / name for name in ('bel-values.rbel.md', 'bel-world.rbel.md', 'bel-streams.rbel.md',
               'bel-frames.rbel.md', 'bel-frame-forms.rbel.md', 'bel-control.rbel.md', 'bel-fast.rbel.md', 'bel-fast-char.rbel.md', 'bel-template.rbel.md')]
    for path in runtime:
        if path not in snapshots:
            snapshots[path] = path.read_bytes()
    # Quoted string leaves use static Wasm data segments. This keeps the
    # seed reader's depth small and avoids one initializer per syntax node.
    library = source_tree(b'\n'.join(component_source(path) for path in runtime).decode('utf-8'))
    pieces.append(b"(def mx-dynamic-library () (rn-read-all (dc-source-text '" + library + b' nil)))')
    bindings = COMMAND / 'world-bindings.wat'
    snapshots[bindings] = bindings.read_bytes()
    pieces.append(b"(def dc-binding-runtime () '" + source_tree(snapshots[bindings].decode('utf-8')) + b')')
    arguments = COMMAND / 'world-arguments.wat'
    snapshots[arguments] = arguments.read_bytes()
    pieces.append(b"(def dc-argument-runtime () '" + source_tree(snapshots[arguments].decode('utf-8')) + b')')
    live = COMMAND / 'world-live.wat'
    snapshots[live] = live.read_bytes()
    pieces.append(b"(def dc-live-kernel () '" + source_tree(snapshots[live].decode('utf-8')) + b')')
    return b'\n'.join(pieces), snapshots


def verified_seed(work):
    bootstrap = ROOT / 'bootstrap'
    pin = json.loads((bootstrap / 'seed.json').read_text())
    if not isinstance(pin, dict):
        raise ValueError('bootstrap/seed.json must contain an object')
    for key in ('wasm_sha256', 'source_sha256'):
        if not isinstance(pin.get(key), str) or not re.fullmatch('[0-9a-f]{64}', pin[key]):
            raise ValueError(f'invalid {key} in bootstrap/seed.json')
    seed = (bootstrap / 'core.wasm').read_bytes()
    if hashlib.sha256(seed).hexdigest() != pin['wasm_sha256']:
        raise ValueError('bootstrap/core.wasm does not match its pinned SHA-256')
    # Execute the bytes just verified even if the checkout changes during a build.
    binary = work / 'seed.wasm'
    binary.write_bytes(seed)
    return binary, pin


def compile_generation(compiler, source, output, assembler):
    request = output.with_suffix('.json')

    def query(value, mode='value'):
        request.write_text(json.dumps(value, ensure_ascii=False))
        result = subprocess.run([
            'node', COMMAND / 'module-query.mjs', compiler, request, mode,
        ], check=True, stdout=subprocess.PIPE, timeout=300)
        return result.stdout if mode == 'wat' else json.loads(result.stdout)

    bundle = load_bundle([source], query)
    wat = output.with_suffix('.wat')
    wat.write_bytes(query(['compile-bundle', bundle], 'wat'))
    subprocess.run([assembler, wat, '-o', output], check=True)
    return wat, output


def same_generation(first, second):
    return all(a.read_bytes() == b.read_bytes() for a, b in zip(first, second))


def verify_document_scanner(binary, document, work):
    """The bootstrap extraction of rbel.md must match the rebuilt rbel scanner."""
    request = work / 'scan-document.json'
    request.write_text(json.dumps(['scan-document', [{'char': c} for c in document]],
                                  ensure_ascii=False))
    result = subprocess.run(
        ['node', COMMAND / 'module-query.mjs', binary, request],
        check=True, stdout=subprocess.PIPE, timeout=300)
    rows = json.loads(result.stdout)
    extracted = ''.join(''.join(c['char'] for c in body)
                        for kind, _name, _line, body in rows if kind == 'code')
    bootstrap = extract(document)[0].decode('utf-8')
    if extracted != bootstrap:
        raise ValueError('rebuilt rbel scanner differs from bootstrap extraction of rbel.md')


def build_core(directory, assembler=None):
    directory = Path(directory).resolve()
    directory.mkdir(parents=True, exist_ok=True)
    assembler = Path(assembler or ROOT / 'target/bel-wasm-tools/node_modules/.bin/wat2wasm')
    with tempfile.TemporaryDirectory(prefix='core-build-', dir=directory) as scratch:
        work = Path(scratch)
        body, snapshots = composition()
        source = work / 'core.rbel'
        source.write_bytes(body)
        source_sha = hashlib.sha256(body).hexdigest()
        pin = None
        initial, pin = verified_seed(work)

        current = compile_generation(initial, source, work / 'first.wasm', assembler)
        pinned_source = pin is not None and source_sha == pin['source_sha256']
        if pinned_source and current[1].read_bytes() != initial.read_bytes():
            raise ValueError('rebuilding the pinned compiler source did not reproduce bootstrap/core.wasm')

        successor = compile_generation(current[1], source, work / 'second.wasm', assembler)
        if not same_generation(current, successor):
            if pinned_source:
                raise ValueError('compiler successor differs from the pinned rebuild')
            # A change to the emitter can first affect compiler output when
            # the new emitter executes. Verify that generation's own successor.
            current = successor
            successor = compile_generation(current[1], source, work / 'third.wasm', assembler)
            if not same_generation(current, successor):
                raise ValueError('successive compiler generations differ in WAT or Wasm')

        if any(path.read_bytes() != data for path, data in snapshots.items()):
            raise ValueError('core source changed during build; no current-source acceptance')
        wat, binary = current
        verify_document_scanner(binary, snapshots[ROOT / 'rbel.md'].decode('utf-8'), work)
        receipt = {
            'abi_version': 2, 'language_version': 2, 'canonical_label': 'core.rbel',
            'bootstrap_method': 'wasm-seed',
            'source_sha256': source_sha,
            'canonical_wat_sha256': hashlib.sha256(wat.read_bytes()).hexdigest(),
            'canonical_wasm_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
            'successor_wasm_sha256': hashlib.sha256(successor[1].read_bytes()).hexdigest(),
            'source_aware_reproduction': True,
            'components': {str(path.relative_to(ROOT)): hashlib.sha256(data).hexdigest()
                           for path, data in snapshots.items()},
        }
        if pin:
            receipt.update(seed_wasm_sha256=pin['wasm_sha256'], seed_source_sha256=pin['source_sha256'],
                           seed_binary_identical=True if pinned_source else None)
        manifest = work / 'core-build.json'
        manifest.write_text(json.dumps(receipt, indent=2) + '\n')
        # Switch only verified artifacts into place. Publish the receipt last.
        for artifact, name in [(wat, 'core.wat'), (binary, 'core.wasm'), (source, 'core.rbel'),
                               (manifest, 'core-build.json')]:
            artifact.replace(directory / name)
    return directory / 'core.wat', directory / 'core.wasm', directory / 'core.rbel'
