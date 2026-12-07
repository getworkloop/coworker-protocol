#!/usr/bin/env python3
"""Verify the relocated portable CLI runs examples only on check."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / 'target/bootstrap-command-verification'


def chapter(definitions, label, expression, expected, separator='=>'):
    return (f'```rbel code\n{definitions}\n```\n'
            f'```rbel example={label}\n{expression}\n{separator}\n{expected}\n```\n')


def unpairs(value):
    if isinstance(value, dict) and set(value) == {'pair'}:
        items, tail = [], value
        while isinstance(tail, dict) and set(tail) == {'pair'}:
            items.append(unpairs(tail['pair'][0]))
            tail = tail['pair'][1]
        return items if tail is None else {'items': items, 'tail': unpairs(tail)}
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bundle', type=Path, default=ROOT / 'target/rbel-wasm-bootstrap')
    args = parser.parse_args()
    OUTPUT.mkdir(parents=True, exist_ok=True)
    report_path = OUTPUT / 'results.json'
    report = {'passed': False, 'checks': [],
              'core_sha256': hashlib.sha256((args.bundle / 'libexec/rbel/core.wasm').read_bytes()).hexdigest()}
    report_path.write_text(json.dumps(report, indent=2) + '\n')
    try:
        with tempfile.TemporaryDirectory(prefix='portable CLI with spaces ', dir=OUTPUT) as directory:
            work = Path(directory)
            bundle = work / 'moved portable bundle'
            shutil.copytree(args.bundle, bundle)
            command = bundle / 'bin/rbel'
            root = work / 'main.rbel.md'
            dependency = work / 'words.rbel.md'
            output = work / 'result.wat'
            definitions = '(import "words.rbel.md" as words)\n(def main (x) (words/finish x))'
            library = '(module words)\n(export finish)\n(def helper (x) (join \'welcome x))\n(def finish (x) (helper x))'
            good_root = chapter(definitions, 'greet', "(main '(friend))", '(welcome friend)')
            good_dependency = chapter(library, 'private-greet', "(helper '(friend))", '(welcome friend)')
            root.write_text(good_root)
            dependency.write_text(good_dependency)

            def invoke(label, mode='emit', success=True, source=root, destination=output):
                arguments = [str(command), mode, str(source)]
                if mode == 'emit':
                    arguments += ['-o', str(destination)]
                result = subprocess.run(arguments, text=True, capture_output=True, timeout=300, cwd=work)
                if (result.returncode == 0) != success:
                    raise AssertionError((label, result.returncode, result.stdout[-2000:], result.stderr[-5000:]))
                if not success and (result.stdout or not result.stderr):
                    raise AssertionError((label, 'failure must have diagnostics and no stdout'))
                report['checks'].append(label)
                print('PASS', label, flush=True)
                return result

            invoke('relocated-module-emit')
            program_wat = output.read_bytes()
            if not program_wat.startswith(b'(module'):
                raise AssertionError('emit did not publish a Wasm module')
            read = invoke('relocated-module-read', mode='read')
            forms = unpairs(json.loads(read.stdout))
            if not forms or forms[0][:2] != ['def', 'main'] or len(forms) != 3:
                raise AssertionError(('read-module-forms', forms))
            plain = work / 'data.rbel'
            obsolete = work / 'obsolete.rbel.md'
            obsolete.write_text(good_root.replace('rbel code', 'rbel definition=old', 1))
            rejected = invoke('reject-retired-definition-fence', mode='read', source=obsolete, success=False)
            if 'unsupported rbel fence' not in rejected.stderr:
                raise AssertionError(rejected.stderr)
            plain.write_text('nil t 1/3 "é世界🦉" \\u{0}')
            read = invoke('ordinary-data-unicode-and-scalar-read', mode='read', source=plain)
            forms = unpairs(json.loads(read.stdout))
            if len(forms) != 5 or forms[0] is not None or forms[-1] != {'char': '\0'}:
                raise AssertionError(('read-data', forms))

            ascii_source = work / 'ascii.rbel.md'
            ascii_output = work / 'ascii.wat'
            ascii_source.write_text(chapter('(def identity (x) x)', 'ascii-equality', "(identity '(a))", '(a)'))
            invoke('simple-ascii-example-passes', mode='check', source=ascii_source, destination=ascii_output)
            ascii_source.write_text(chapter('(def identity (x) x)', 'ascii-equality', "(identity '(a))", '(b)'))
            ascii_output.write_bytes(b'stale-success')
            failed = invoke('simple-ascii-false-example-fails', mode='check', success=False,
                            source=ascii_source, destination=ascii_output)
            if ascii_output.read_bytes() != b'stale-success' or 'example ascii-equality failed' not in failed.stderr:
                raise AssertionError(('ascii-false-example', failed.stderr))

            ascii_source.write_text(chapter('(def main (x) x)', 'shown', "(err 'read-only)", '', '>'))
            read = invoke('read-skips-display', mode='read', source=ascii_source)
            if unpairs(json.loads(read.stdout)) != [['def', 'main', ['x'], 'x']]:
                raise AssertionError(read.stdout)

            named = chapter('(def main (x) x)', 'named', "(main 'a)", 'a')
            anonymous = "```rbel example\n(main 'b)\n~=>\na\n```\n"
            mixed = named + anonymous + anonymous
            ascii_source.write_text(mixed)
            invoke('multiple-anonymous-examples-with-named-check', mode='check', source=ascii_source)
            line = mixed[:mixed.rindex("(main 'b)")].count('\n') + 1
            ascii_source.write_text(named + anonymous + anonymous.replace('~=>', '=>'))
            result = invoke('anonymous-failure-location', mode='check', source=ascii_source, success=False)
            if f'ascii.rbel.md:{line}: example failed' not in result.stderr:
                raise AssertionError(result.stderr)
            ascii_source.write_text(named + anonymous.replace('~=>\n', ''))
            result = invoke('anonymous-example-requires-arrow', mode='check', source=ascii_source, success=False)
            if 'malformed example' not in result.stderr:
                raise AssertionError(result.stderr)

            for engine, declarations in [('linked', '(module review)'),
                                         ('dynamic', '(set seen nil)')]:
                code = declarations + '\n(def main (x) x)'
                for case, expression, expected, passes in [
                    ('unequal', "(join 'a nil)", "(err 'data-only)", True),
                    ('equal', "(join 'a nil)", '(a)', False),
                    ('error', "(err 'comparison-error)", 'nil', False),
                ]:
                    ascii_source.write_text(chapter(code, case, expression, expected, '~=>'))
                    result = invoke(f'{engine}-inequality-{case}', mode='check', source=ascii_source,
                                    destination=ascii_output, success=passes)
                    if not passes and f'example {case} failed' not in result.stderr:
                        raise AssertionError(result.stderr)
            ascii_source.write_text(chapter('(def main (x) x)', 'mixed', 'nil', 'nil\n=>\nt', '~=>'))
            result = invoke('mixed-separators-rejected', mode='check', source=ascii_source, success=False)
            if 'malformed example' not in result.stderr:
                raise AssertionError(result.stderr)

            for engine, declarations in [('linked', '(module demo)'), ('dynamic', '(set seen nil)')]:
                observed = '```rbel code\n' + declarations + '\n(def main (x) x)\n```\n'
                observed += "```rbel example\n(main '(a . b))\n>\n```\n"
                observed += "```rbel example=signal\n(err 'missing-reviewer)\n>\n```\n"
                observed += "```rbel example\nnil\n=>\nnil\n```\n"
                ascii_source.write_text(observed)
                result = invoke('display-result-and-error-' + engine, mode='check', source=ascii_source)
                if ('result (a . b)' not in result.stdout or 'signal: err missing-reviewer' not in result.stdout
                        or 'checked 1 example, showed 2 results' not in result.stderr):
                    raise AssertionError((result.stdout, result.stderr))
            ascii_source.write_text(observed.replace('>\n```', '>\nunexpected\n```', 1))
            invoke('display-rejects-expected-value', mode='check', source=ascii_source, success=False)

            ordered = work / 'ordered.rbel.md'
            ordered_text = chapter("(set flag nil)\n(def entry (x) flag)", 'flag-session', "(set flag 'ready)", 'ready')
            ordered_text += "```rbel example\nflag\n=>\nnil\n(set flag 'bare)\n=>\nbare\nflag\n!>\nnil\n```\n"
            ordered_text += "```rbel example=other-session\nflag\n=>\nnil\n```\n"
            ordered_text += "```rbel example=flag-session\n(set flag (join 'x flag))\n!>\nnil\nflag\n=>\n(x . ready)\n```\n"
            ordered.write_text(ordered_text)
            invoke('named-session-keeps-state-and-isolates-other-examples', mode='check', source=ordered)
            ordered.write_text(ordered_text.replace("flag\n=>\n(x . ready)", "flag\n=>\nwrong"))
            failed = invoke('second-prompt-reports-its-own-line', mode='check', source=ordered, success=False)
            prompt_line = max(i for i, line in enumerate(ordered_text.splitlines(), 1) if line == 'flag')
            if f'ordered.rbel.md:{prompt_line}: example flag-session failed' not in failed.stderr:
                raise AssertionError(failed.stderr)
            boundaries = chapter("(def main (x) x)", "boundaries", "'(before\n=>\nafter)", "(before\n=>\nafter)")
            boundaries = boundaries.removesuffix("```\n") + "'=>\n=>\n=>\n(err 'sample)\n>\n'next\n=>\nnext\n```\n"
            ordered.write_text(boundaries)
            result = invoke('reader-finds-multiline-values-and-arrows', mode='check', source=ordered)
            if 'err sample' not in result.stdout or 'checked 3 examples, showed 1 result' not in result.stderr:
                raise AssertionError((result.stdout, result.stderr))
            ordered_text += "```rbel example=late-error\n(err 'distinctive-marker)\n=>\nnil\n```\n"
            ordered.write_text(ordered_text)
            failed = invoke('ordered-runtime-error-reports-failing-label-and-cause', mode='check', success=False,
                            source=ordered, destination=ascii_output)
            error_line = ordered_text.splitlines().index("(err 'distinctive-marker)") + 1
            if (ascii_output.read_bytes() != b'stale-success' or f'ordered.rbel.md:{error_line}: example late-error failed' not in failed.stderr
                    or 'distinctive-marker' not in failed.stderr):
                raise AssertionError(('ordered-runtime-error', failed.stderr))

            root.write_text(chapter(definitions, 'greet', "(main '(friend))", '(wrong)'))
            output.write_bytes(b'stale-success')
            invoke('emit-skips-root-example')
            failed = invoke('check-reports-root-example', mode='check', success=False)
            if output.read_bytes() != program_wat or 'example greet failed' not in failed.stderr:
                raise AssertionError(('false-root-example', failed.stderr))
            root.write_text(good_root)
            dependency.write_text(chapter(library, 'private-greet', "(helper '(friend))", '(wrong)'))
            output.write_bytes(b'stale-success')
            invoke('emit-skips-imported-example')
            failed = invoke('check-reports-imported-example', mode='check', success=False)
            if output.read_bytes() != program_wat or 'words.rbel.md:' not in failed.stderr or 'example private-greet failed' not in failed.stderr:
                raise AssertionError(('false-imported-example', failed.stderr))
            dependency.write_text(good_dependency)
            root.write_text(chapter(definitions, 'raises', "(err 'deliberate-example-error)", 'nil'))
            output.write_bytes(b'stale-success')
            invoke('emit-skips-raising-example')
            failed = invoke('check-reports-raising-example', mode='check', success=False)
            if output.read_bytes() != program_wat or 'deliberate-example-error' not in failed.stderr:
                raise AssertionError(('runtime-example-error', failed.stderr))

            # Discovery fails before old output is removed; semantic checks fail after.
            root.write_text('```rbel code\n(import "absent.rbel")\n(def main (x) x)\n```\n')
            output.write_bytes(b'keep-existing')
            missing = invoke('missing-import-preserves-old-output', success=False)
            if 'absent.rbel' not in missing.stderr:
                raise AssertionError(('missing-import', missing.stderr))
            if output.read_bytes() != b'keep-existing':
                raise AssertionError('discovery failure removed output')
            root.write_bytes(b'\xff')
            failed = invoke('invalid-utf8-preserves-old-output', success=False)
            if output.read_bytes() != b'keep-existing' or 'UTF-8' not in failed.stderr:
                raise AssertionError(('invalid-utf8', failed.stderr))
            root.write_text('```rbel code\n(import "words.rbel.md" as words)\n(def main (x) (words/helper x))\n```\n')
            output.write_bytes(b'stale-success')
            invoke('private-reference-clears-old-output', success=False)
            if output.exists():
                raise AssertionError('semantic failure retained stale output')

            root.write_text(good_root)
            before = dependency.read_bytes()
            alias = work / 'source hardlink.wat'
            os.link(dependency, alias)
            invoke('transitive-source-hardlink-protected', success=False, destination=alias)
            if dependency.read_bytes() != before or alias.read_bytes() != before:
                raise AssertionError('source alias damaged')
            resource = bundle / 'libexec/rbel/core.wasm'
            resource_before = hashlib.sha256(resource.read_bytes()).hexdigest()
            resource_alias = work / 'bundle hardlink.wat'
            os.link(resource, resource_alias)
            invoke('bundle-hardlink-protected', success=False, destination=resource_alias)
            if hashlib.sha256(resource.read_bytes()).hexdigest() != resource_before:
                raise AssertionError('bundle alias damaged')
            protected = work / 'unrelated-source.rbel'
            protected.write_text('(def retained (x) x)')
            invoke('protected-source-extension', success=False, destination=protected)
            if protected.read_text() != '(def retained (x) x)':
                raise AssertionError('protected extension overwritten')
        report['passed'] = True
    finally:
        report_path.write_text(json.dumps(report, indent=2) + '\n')
    print(f"{len(report['checks'])} portable CLI verification groups passed")


if __name__ == '__main__':
    main()
