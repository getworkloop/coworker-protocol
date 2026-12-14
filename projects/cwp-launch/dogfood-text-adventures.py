#!/usr/bin/env python3
"""Play both adventures through a real RBel PTY, including live Codex turns.

Run from the repository development shell. Saves each completed phase, partial
output on failure, a readable transcript, and monotonic timings under results/.
"""
import argparse
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import termios
import time

ROOT = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output-base', type=Path,
                    default=ROOT / 'projects/cwp-launch/results/text-adventures-dogfood-2026-12-03')
parser.add_argument('--door-continuity-only', action='store_true',
                    help='Check only a live opening, software door turn, and live continuation.')
args = parser.parse_args()
parser.exit(1, "Pending: live adventure turns need a new Codex adapter.\n")
BASE = args.output_base.resolve()
BASE.parent.mkdir(parents=True, exist_ok=True)
PROMPT = re.compile(rb'\x1b\[Jrbel (?:example|code|md)> $')
ANSI = re.compile(r'\x1b\[[0-9;?<>]*[A-Za-z]')
records = []
result = dict(completed=False, live_turns_requested=0, phases=records,
              head=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
              dirty=bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=ROOT)))


def save():
    BASE.with_suffix('.json').write_text(json.dumps(result, indent=2) + '\n')
    text = '# Text adventures: REPL dogfood\n\n'
    text += ('Real REPL: live Dungeon Crawler opening, software door turn, and live continuation.\n\n'
             if args.door_continuity_only else
             'Real REPL, stock Dungeon Crawler and custom-coworker Pocket Monsters, with live Codex.\n\n')
    for record in records:
        text += f"## {record['phase']} ({record['elapsed_seconds']} seconds)\n\n"
        if record['submission']:
            text += 'Submitted:\n\n````text\n' + record['submission'] + '\n````\n\n'
        text += 'Observed:\n\n````text\n' + record['output'] + '\n````\n\n'
    if 'error' in result:
        text += 'Stopped: ' + result['error'] + '\n'
    BASE.with_suffix('.md').write_text(text)


def collect(label, began, command=None):
    data = b''
    last_notice = began
    try:
        while time.perf_counter() - began < 900:
            ready, _, _ = select.select([master], [], [], 5)
            if ready:
                try:
                    part = os.read(master, 65536)
                except OSError:
                    part = b''
                if not part:
                    raise RuntimeError('REPL exited during ' + label)
                data += part
                if PROMPT.search(data):
                    break
            now = time.perf_counter()
            if now - last_notice > 20:
                print(label, 'still running', round(now - began, 1), 'seconds', flush=True)
                last_notice = now
        else:
            raise TimeoutError(label)
    finally:
        output = ANSI.sub('', data.decode(errors='replace')).replace('\r', '')
        record = dict(phase=label, elapsed_seconds=round(time.perf_counter() - began, 3),
                      submission=command, output=output)
        records.append(record)
        save()
        print(label, record['elapsed_seconds'], 'seconds\n' + output, flush=True)
    if re.search(r'^err> ', output, re.M):
        raise RuntimeError('REPL evaluation failed in ' + label)


def submit(label, command, live=False):
    if live:
        result['live_turns_requested'] += 1
    began = time.perf_counter()
    os.write(master, b'\x1b[200~' + command.encode() + b'\x1b[201~\r')
    collect(label, began, command)


master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 50, 160, 0, 0))
started = time.perf_counter()
process = subprocess.Popen([str(ROOT / 'coworkers/bin/rbel')], stdin=slave, stdout=slave,
                           stderr=slave, start_new_session=True, cwd=ROOT)
os.close(slave)
try:
    collect('startup', started)
    submit('load_both_play_guides', '''```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(bel/map car (record/get (car dungeon-crawler/graph) 'bindings))
(bel/map car (record/get (car pocket-monster/graph) 'bindings))
''')
    submit('dungeon_live_opening', '(dungeon-crawler/move "Let\'s play. I am Mira, and I carry a torch and a rope.")\n', live=True)
    if not args.door_continuity_only:
        submit('pocket_live_opening', '(pocket-monster/move "Let\'s play. I am Rowan. I crouch at the meadow edge and listen to the rustling without approaching.")\n', live=True)
    submit('define_rule_turn', '''```
```rbel code
(def dogfood/rule-turn (play target integration text)
  (let (session conversation counter) play
    (withs (post (cwr/send--message session conversation
                   (list '(send_id "dogfood-rule") (list 'text text)) '(you-invocation-grant))
            invocation (cwr/request--invocation session target 'respond_to--message
                         (list '(request_id "dogfood-rule-response")
                               (list 'source_message_ref (record/get post 'message_ref))
                               (list 'required_execution_integration_ref integration))
                         '(you-request-response-grant))
            outcome (record/get (cwr/read--resource session (cwr/await--outcome session invocation)
                                                'latest '(you-read-grant)) 'data)
            reply (record/get (cwr/read--resource session
                              (record/get (record/get outcome 'result) 'reply_message_ref)
                              'latest '(you-read-grant)) 'data)
            roll (record/get (cwr/read--resource session (car (record/get reply 'evidence_refs))
                                              'latest '(you-read-grant)) 'data))
      (list (list 'author (record/get reply 'author_ref))
            (list 'text (record/get reply 'text))
            (list 'roll (record/get (record/get roll 'result) 'value))
            (list 'reply_to (record/get reply 'reply_to_message_ref))))))
```
```rbel example
''')
    submit('dungeon_stock_software_door', '''(dogfood/rule-turn dungeon-crawler/play 'gm 'gm-software-integration "I push the stone door open.")
''')
    if args.door_continuity_only:
        submit('dungeon_live_after_open_door', '''(dungeon-crawler/move "I hold my torch through the open doorway. What do I see beyond it?")
''', live=True)
    else:
        submit('pocket_custom_software_berry', '''(dogfood/rule-turn pocket-monster/play 'monsterGM 'software-gm-integration "I step into the tall grass, crouch down, and offer the creature a berry.")
''')
        submit('dungeon_live_examine_bell', '''(dungeon-crawler/move "I examine the bronze bell without touching it. What markings do I see?")
''', live=True)
        submit('pocket_live_watchtower', '''(pocket-monster/move "I let the creature follow at its own pace, and walk toward the ruined watchtower. What do we see at the entrance?")
''', live=True)
        submit('dungeon_live_leave', '''(dungeon-crawler/move "I decide to leave the crypt. I climb back to the chapel and step outside into daylight. What is around me now?")
''', live=True)
        submit('pocket_live_recall', '''(pocket-monster/move "Before entering, I pause beside my companion. Remind me how we met and what we know about this tower so far.")
''', live=True)
        submit('inspect_records_and_state', '''(bel/map (fn (play) (let (session conversation counter) play (let data (record/get (cwr/read--resource session conversation 'latest '(you-read-grant)) 'data) (list (len (record/get data 'message_refs)) (bel/map (fn (ref) (record/get (record/get (cwr/read--resource session ref 'latest '(you-read-grant)) 'data) 'author_ref)) (record/get data 'message_refs)))))) (list dungeon-crawler/play pocket-monster/play))
(dungeon-crawler/scene)
(pocket-monster/scene)
''')
    result['completed'] = True
except Exception as error:
    result['error'] = str(error)
    result['error_type'] = type(error).__name__
    print('ERROR:', error, flush=True)
finally:
    result['elapsed_seconds'] = round(time.perf_counter() - started, 3)
    result['repl_exit_before_cleanup'] = process.poll()
    save()
    try:
        os.write(master, b'\x04')
    except OSError:
        pass
    try:
        process.wait(timeout=10)
    except subprocess.TimeoutExpired:
        process.terminate()
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
    result['repl_exit_code'] = process.returncode
    save()
    os.close(master)
    print('Saved', BASE, flush=True)
if not result['completed']:
    raise SystemExit(1)
