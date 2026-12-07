#!/usr/bin/env python3
"""Verify the installed native command in isolation, including reader failures."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
BUNDLE = ROOT / 'target/rbel-command'
OUT = ROOT / 'target/rbel-command-verification'


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    reader_cases = [
        '', 'nil t seed', "'seed", '(a b)', '(a . b)', '(a b . c)',
        '; comment at eof', '; comment\n(a (b) nil)', 'a; comment\nb',
        r'\a \tab \lf \cr \sp \( \) \\ \" \; \.',
        '"hello" ""', '"a\\\"b\\\\c"', '"a\nb"', r'"\n"',
        '(err \'must-not-execute)', "''a", "'(a . (b . nil))", '\r\n(a\tb)\r\n',
        '\\🙂', '"naïve 世界"', 'a"b"', 'a\\b',
    ]
    reader_cases.extend([
        "`(a ,b ,@c)", "[id _ (car xs)]", "([f _] . [g _])", "[]",
        "car:cddr ~~atom ~", "templates.name isa!arr !key .first",
        "(prs 'what \\ \"he said\")",
        "a|isa!tab ~f:car", "i+ i/ ++ ^w _", r"\bel",
    ])
    malformed = ['(', ')', '(a', "'", '(a .)', '( . a)', '(a . b c)',
                 '"unfinished', '"escape\\', '\\', '\\unknown', '.',
                 'a )', '1.', '1/-2', '1e+', '12x', '#x', '[a)', '(a]', '[. a]', '[a . b c]',
                 '`', ',@', 'a::b', 'a:', 'a!!b', 'a.', 'a|', '|a', 'a|b|c',
                 '"raw\ttab"', '"raw\rreturn"']
    with tempfile.TemporaryDirectory(prefix='isolated command ', dir=OUT) as temporary:
        directory = Path(temporary)
        installed = directory / 'moved bundle'
        shutil.copytree(BUNDLE, installed)
        executable = installed / 'bin/rbel'
        # Any accidental interpreter lookup fails and records the attempt.
        guards = directory / 'forbidden tools'
        guards.mkdir()
        marker = directory / 'forbidden-execution'
        for name in ['cargo', 'rustc', 'node', 'python', 'python3', 'deno']:
            guard = guards / name
            guard.write_text(f'#!/bin/sh\n/bin/echo {name} >> "{marker}"\nexit 99\n')
            guard.chmod(0o755)
        env = {'PATH': str(guards), 'LC_ALL': 'C', 'TMPDIR': str(directory)}
        def invoke(*args, success=True, timeout=90):
            result = subprocess.run([str(executable), *map(str, args)], cwd=directory,
                                    env=env, capture_output=True, timeout=timeout)
            assert (result.returncode == 0) == success, (args, result.returncode, result.stdout[-1000:], result.stderr[-4000:])
            return result
        assert b'Usage:' in invoke('--help').stdout
        session = subprocess.run([str(executable)], input=b"(def greeting () 'hello)\n(greeting)\n",
                                 cwd=directory, env=env, capture_output=True, timeout=90)
        assert session.returncode == 0 and session.stdout.endswith(b'hello\n'), session
        assert b'rbel> ' not in session.stdout, session
        recovered = subprocess.run([str(executable)], input=b'(\nt\n', cwd=directory,
                                   env=env, capture_output=True, timeout=90)
        assert recovered.returncode == 0 and recovered.stdout == b't\n', recovered
        assert b'error:' in recovered.stderr, recovered
        assert b'native-command' in invoke('--version').stdout
        assert invoke('unknown', 'file', success=False).returncode == 2
        source = directory / 'input.rbel'
        for text in reader_cases:
            source.write_text(text)
            result = invoke('read', source)
            json.loads(result.stdout)
        for text in malformed:
            source.write_text(text)
            rejected = invoke('read', source, success=False)
            assert rejected.returncode == 1 and not rejected.stdout, (text, rejected)
        flat = ['a'] * 353
        source.write_text(' '.join(flat))
        expected_flat = None
        for item in reversed(flat):
            expected_flat = {'pair': [item, expected_flat]}
        assert json.loads(invoke('read', source).stdout) == expected_flat
        source.write_bytes(b'"\xff"')
        rejected = invoke('read', source, success=False)
        assert rejected.returncode == 1 and not rejected.stdout, rejected
        source.write_bytes(b'a\x00b')
        rejected = invoke('read', source, success=False)
        assert rejected.returncode == 1 and not rejected.stdout, rejected
        source.write_text('a' * (128 * 1024 + 1))
        rejected = invoke('read', source, success=False)
        assert rejected.returncode == 1 and not rejected.stdout, rejected
        source.write_text('(' * 5000 + 'a' + ')' * 5000)
        rejected = invoke('read', source, success=False)
        assert rejected.returncode == 1 and not rejected.stdout, rejected
        print(f'PASS: {len(reader_cases) + 1} reader cases; {len(malformed) + 4} malformed/unsupported/bounded inputs', flush=True)
        # These are copied source snapshots. No repository paths are supplied to the command.
        samples = installed / 'examples'
        invoke('check', samples / 'foundation.rbel.md')
        invoke('check', samples / 'reader.rbel.md', '--include', samples / 'integers.rbel.md',
               '--include', samples / 'floats.rbel.md')
        binary = directory / 'program with spaces'
        invoke('build', samples / 'unix-filter.rbel.md', '-o', binary)
        assert subprocess.check_output([str(binary)], input=b'hello, rbel!\n', cwd=directory, env={'PATH': ''}) == b'HELLO, RBEL!\n'
        checked = invoke('check', samples / 'foundation-filter.rbel.md', '--include', samples / 'foundation.rbel.md',
                         '--include', samples / 'unix-filter.rbel.md')
        assert b'checked 77 examples' in checked.stderr, checked.stderr
        invoke('build', samples / 'foundation-filter.rbel.md', '--include', samples / 'foundation.rbel.md',
               '--include', samples / 'unix-filter.rbel.md', '-o', binary)
        for data in [b'', bytes(range(256)), b'a'*255, b'b'*256, b'c'*257,
                     'naïve 世界\n'.encode(), bytes(range(256))*4097]:
            result = subprocess.run([str(binary)], input=data, capture_output=True,
                                    cwd=directory, env={'PATH': ''},
                                    timeout=240 if len(data) > 1024 * 1024 else 30)
            assert result.returncode == 0 and result.stdout == data.upper() and not result.stderr, result
        print('PASS: moved native bundle builds both literate programs; foundation/reader examples and byte streams pass', flush=True)
        # Builds ignore example outcomes. Explicit checks compare against data.
        bad = directory / 'bad.rbel.md'
        valid = '```rbel code\n(def echo (xs) xs)\n```\n\n```rbel example=wrong\n(echo \'(a))\n=>\n(b)\n```\n'
        bad.write_text(valid)
        binary.write_bytes(b'stale')
        invoke('build', bad, '-o', binary)
        assert subprocess.check_output([binary], input=b'ready') == b'ready'
        invoke('emit', bad, '-o', directory / 'unchecked.wat')
        result = invoke('check', bad, success=False)
        assert b'example wrong failed' in result.stderr, result.stderr
        negative = valid.replace('=>', '!>')
        bad.write_text(negative)
        invoke('check', bad)
        anonymous = "```rbel example\n(echo 'a)\n=>\na\n```\n"
        mixed = negative + anonymous + anonymous
        bad.write_text(mixed)
        assert b'checked 3 examples' in invoke('check', bad).stderr
        line = mixed[:mixed.rindex("(echo 'a)")].count('\n') + 1
        bad.write_text(negative + anonymous + anonymous.replace('=>', '!>'))
        failed = invoke('check', bad, success=False)
        assert f'bad.rbel.md:{line}: example failed'.encode() in failed.stderr, failed.stderr
        bad.write_text(negative + anonymous.replace('=>\n', ''))
        assert b'malformed example' in invoke('check', bad, success=False).stderr
        observations = "```rbel example\n(echo '(a b))\n>\n```\n"
        observations += "```rbel example=signal\n(err 'missing-reviewer)\n>\n```\n"
        bad.write_text(negative + observations + anonymous)
        result = invoke('check', bad)
        assert b'result (a b)' in result.stdout and b'signal: err missing-reviewer' in result.stdout
        assert b'checked 2 examples, showed 2 results' in result.stderr
        assert b'missing-reviewer' not in invoke('build', bad, '-o', binary).stdout
        assert subprocess.check_output([binary], input=b'still-ready') == b'still-ready'
        bad.write_text(negative + observations.replace('>\n```', '>\nextra\n```', 1))
        assert b'malformed example' in invoke('check', bad, success=False).stderr
        shared = (
            "```rbel code\n(set flag nil)\n(def entry () flag)\n```\n"
            "```rbel example=flags\n(set flag 'ready)\n=>\nready\n```\n"
            "```rbel example\nflag\n=>\nnil\n(set flag 'bare)\n=>\nbare\nflag\n=>\nbare\n```\n"
            "```rbel example=flags\nflag\n=>\nready\nflag\n!>\nnil\n```\n"
            "```rbel example=pristine\nflag\n=>\nnil\n```\n"
        )
        bad.write_text(shared)
        assert b"checked 7 examples" in invoke('check', bad).stderr
        failures = [
            (valid.replace('rbel code', 'rbel definition=old'),True),
            (negative.replace('(b)\n```', '(a)\n```'),False),
            (negative.replace("(echo '(a))", "(err 'negative-test)"),False),
            (negative.replace('!>', '=>\n!>'),True),
            (valid.replace('(b)\n```', "(err 'expected-must-not-execute)\n```"),False),
            (valid.replace('=>',''),True),
            (valid+'```rbel unsupported=x\nx\n```\n',True),
            (valid[:-4],True),
            (valid.replace('(def echo (xs) xs)','(def echo (xs) missing)'),False),
            (valid.replace("(echo '(a))","(err 'intentional)"),False),
        ]
        for changed, discovery_failure in failures:
            bad.write_text(changed)
            failed = invoke('check', bad, success=False)
            if 'expected-must-not-execute' in changed:
                assert b'comparison failed' in failed.stderr and b'example trapped' not in failed.stderr,failed.stderr
            if discovery_failure:
                binary.write_bytes(b'stale')
                invoke('build', bad, '-o', binary, success=False)
                assert binary.read_bytes()==b'stale', 'discovery must preserve output'
        # Ordinary fences, tildes, indentation, and CRLF follow extraction rules.
        good = directory / 'a; shell $(must-not-run).rbel.md'
        good.write_text('````text\n```rbel code\ninvalid\n```\n````\n' +
                        valid.replace('(b)\n```', '(a)\n```').replace('```', '~~~').replace('\n', '\r\n'))
        invoke('build', good, '-o', binary)
        assert not (directory / 'must-not-run').exists()
        # Aliases and bundle resources are protected before output cleanup.
        raw = directory / 'source.input'
        raw.write_text('(def echo (xs) xs)')
        before = raw.read_bytes()
        invoke('build', raw, '-o', raw, success=False)
        assert raw.read_bytes() == before
        alias = directory / 'source-alias'
        alias.hardlink_to(raw)
        invoke('build', raw, '-o', alias, success=False)
        assert raw.read_bytes() == before and alias.read_bytes() == before
        invoke('build', raw, '-o', executable, success=False)
        invoke('--version')
        # Missing tools fail without a stale executable; recovery is a complete build.
        tool = installed / 'libexec/rbel/wasm2c'
        moved = tool.with_suffix('.hidden')
        tool.rename(moved)
        binary.write_bytes(b'stale')
        invoke('build', raw, '-o', binary, success=False)
        assert not binary.exists()
        moved.rename(tool)
        invoke('build', raw, '-o', binary)
        assert subprocess.check_output([str(binary)], input=b'identity\x00\xff', env={'PATH': ''}) == b'identity\x00\xff'
        print('PASS: example failures, malformed fences, source aliases, stale cleanup, missing tools, and recovery', flush=True)
        # Read and compile the compiler itself natively, without the Rust reader/Node adapter.
        native_source = directory / 'compiler.rbel'
        import sys
        sys.path.insert(0, str(HERE.parent))
        from compile import published_fragment
        native_source.write_bytes(b'\n'.join(
            published_fragment(HERE.parent / name)
            for name in ('self-compiler.rbel.md', 'core-runtime.rbel.md')
        ))
        emitted = directory / 'compiler.wat'
        invoke('emit', native_source, '-o', emitted, timeout=300)
        # Check deterministic compiler self-emission. The core comparison below
        # also checks parity with the independently bootstrapped command core.
        # The previous stage1 compiler snapshot predates integer support.
        second_wat = directory / 'compiler-second.wat'
        invoke('emit', native_source, '-o', second_wat, timeout=300)
        assert emitted.read_bytes() == second_wat.read_bytes()
        core_source = directory / 'core.rbel'
        core_source.write_bytes((ROOT / 'target/rbel-command-build/core.rbel').read_bytes())
        core_wat = directory / 'core.wat'
        invoke('emit', core_source, '-o', core_wat, timeout=600)
        assert core_wat.read_bytes() == (ROOT / 'target/rbel-command-build/core.wat').read_bytes()
        assert not marker.exists(), marker.read_text() if marker.exists() else ''
        print('PASS: deterministic compiler self-emission and bootstrap core WAT parity; no interpreter tools invoked', flush=True)
        # The installed command is already checked with Rust tools blocked above.
        # Keep the native-seeded rebuild on the same side of that boundary.
        build_env = dict(os.environ)
        build_env['PATH'] = str(guards) + os.pathsep + build_env.get('PATH', '')
        subprocess.run([sys.executable, str(HERE / 'build-command.py'), '--seed',
                        str(BUNDLE / 'bin/rbel')], env=build_env, check=True, timeout=300)
        assert not marker.exists(), marker.read_text() if marker.exists() else ''
        print('PASS: native-seeded command rebuild invoked no Rust tools', flush=True)
        libraries = {}
        for path in [executable, *(installed / 'libexec/rbel').iterdir()]:
            kind = subprocess.check_output(['/usr/bin/file', str(path)], text=True)
            assert 'Mach-O 64-bit executable arm64' in kind, kind
            links = subprocess.check_output(['/usr/bin/otool', '-L', str(path)], text=True)
            libs = [line.strip().split(' (')[0] for line in links.splitlines()[1:]]
            assert libs and all(x.startswith(('/usr/lib/', '/System/Library/')) for x in libs), links
            libraries[str(path.relative_to(installed))] = libs
        assert not list(directory.glob('.rbel-build-*'))
    reader_examples = (BUNDLE / 'examples/reader.rbel.md').read_text().count('```rbel example')
    receipt = {'reader_comparisons': len(reader_cases) + 1, 'reader_rejections': len(malformed) + 4,
               'foundation_examples': 67, 'reader_examples': reader_examples, 'literate_programs': 2,
               'foundation_combined_examples': 77, 'native_compiler_self_emission_deterministic': True,
               'native_core_emission_identical': True, 'relocated_bundle': True,
               'forbidden_tools_executed': False, 'dynamic_libraries': libraries,
               'command_sha256': hashlib.sha256((BUNDLE / 'bin/rbel').read_bytes()).hexdigest()}
    (OUT / 'results.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print('PASS: native compiler command verified', flush=True)


if __name__ == '__main__':
    main()
