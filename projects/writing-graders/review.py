#!/usr/bin/env python3
"""Local active-voice review. Run from any directory: python3 review.py."""
import hashlib
import json
import os
from pathlib import Path
import secrets
import sys
import threading
import urllib.error
import urllib.request
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
DATA = Path(os.environ.get('VOICE_REVIEW_DIR', str(Path.home() / '.local/share/writing-graders/reviews'))).expanduser()
JEV = 'typesafe/jev-1.14-20261014'
SEGMENTER = os.environ.get('VOICE_SEGMENTER_MODEL', 'openai/gpt-6-luna')
TOKEN = secrets.token_urlsafe(24)


def api(path, payload, key):
    req = urllib.request.Request('https://openrouter.ai/api/' + path, data=json.dumps(payload).encode(), headers={'Authorization': 'Bearer ' + key, 'Content-Type': 'application/json'})
    try:
        with urllib.request.urlopen(req, timeout=120) as response:
            return json.load(response)
    except urllib.error.HTTPError as e:
        raise ValueError(f'OpenRouter returned HTTP {e.code}; check your key, model access, and account balance.') from e
    except (urllib.error.URLError, TimeoutError) as e:
        raise ValueError('Could not reach OpenRouter. Check your network connection.') from e


class ReviewSession:
    def __init__(self, key, *, reuse_evaluator=True):
        if not key:
            raise ValueError('Set OPENROUTER_API_KEY before starting the app.')
        import importlib.util

        wasm = Path(os.environ.get('VOICE_RBEL_WASM', str(Path.home() / '.cache/rbel/rbel-python-bridge.wasm'))).expanduser()
        if not wasm.is_file():
            raise ValueError('Build the RBel Wasm host first; see the writing-graders README.')
        def http(request):
            endpoints = {
                'https://openrouter.ai/api/v1/responses': 'v1/responses',
                'https://openrouter.ai/api/alpha/decisions': 'alpha/decisions',
            }
            path = endpoints.get(request.get('endpoint'))
            if path is None:
                raise ValueError('Unsupported model endpoint.')
            return api(path, request['body'], key)
        spec = importlib.util.spec_from_file_location('cwr', ROOT / 'areas/cwr/python/cwr.py')
        cwr = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cwr)
        self.runtime = cwr.CwrRuntime(wasm, http, reuse_evaluator=reuse_evaluator)

    def assess(self, text):
        result = self.runtime.run_text(HERE / 'active-voice.rbel.md', 'voice/assess', text, SEGMENTER,
                                       result_schema='voice/result-schema')
        candidates = result.get('clauses')
        if not isinstance(candidates, list) or not candidates or len(candidates) > 200:
            raise ValueError('The model must return between 1 and 200 clauses.')
        jev = json.loads(result['jev_response'])
        answers = jev.get('answers', {})
        clarity = json.loads(result['clarity_response'])
        actors = clarity.get('answers', {})
        clauses = []
        offset = 0
        for i, candidate in enumerate(candidates):
            if not isinstance(candidate, str) or not candidate.strip():
                raise ValueError('The model returned an invalid clause.')
            start = text.find(candidate, offset)
            if start < 0:
                raise ValueError('A clause was not an exact, ordered match in the source.')
            answer = answers.get('clause_' + str(i), {})
            if answer.get('type') != 'choice' or answer.get('choice') not in ('active', 'passive', 'unclear'):
                raise ValueError('Jev returned an incomplete or invalid classification; no review was saved.')
            actor = actors.get('actor_' + str(i), {})
            if actor.get('type') != 'choice' or actor.get('choice') not in CLARITY:
                raise ValueError('Invalid actor clarity assessment. No review saved.')
            clauses.append({'text': candidate, 'start': start, 'end': start + len(candidate),
                            'original': answer['choice'], 'correction': None,
                            'clarity': clarity_grade(actor['choice'], clarity.get('model', JEV))})
            offset = start + len(candidate)
        return clauses, {'segmentation_model': result.get('segmenter_model'),
                         'segmentation_response_id': result.get('segmenter_response_id'),
                         'jev_model': jev.get('model', JEV), 'jev_response': jev,
                         'clarity_response': clarity}


def assess(text, key, *, reuse_evaluator=True):
    return ReviewSession(key, reuse_evaluator=reuse_evaluator).assess(text)


CLARITY = {
    'explicit': (3, 'The passage names who controls a consequential action.'),
    'clear': (2, 'The reader can identify who handles the handoff.'),
    'resolved': (1, 'Context resolves a minor reference.'),
    'ambiguous': (-1, 'A minor reference remains ambiguous.'),
    'competing': (-2, 'Two coworkers could own this handoff.'),
    'obscured': (-3, 'The passage obscures who controls a consequential action.'),
    'abstain': (None, 'The actor is irrelevant or evidence is insufficient.'),
}


def clarity_grade(label, grader):
    result, reason = CLARITY[label]
    return {'dimension': 'rubrics.md#actor-clarity-v1',
            'rubric': 'rubrics.md#clarity-rubric-v1',
            'grader': grader, 'result': result, 'rationale': reason}


def voice_grade(label, grader):
    result, reason = {
        'active': (3, 'The subject performs the action.'),
        'passive': (-3, 'The subject receives the action.'),
        'unclear': (None, 'Voice is ambiguous or inapplicable.'),
    }[label]
    return {'dimension': 'rubrics.md#active-voice-v1',
            'rubric': 'rubrics.md#voice-rubric-v1',
            'grader': grader, 'result': result, 'rationale': reason}


def grade_review(review):
    # The enclosing review identifies the source snapshot. Each span is its evidence.
    review.setdefault('intent', 'projects/writing-graders/INTENT.md')
    grader = review.get('provider', {}).get('jev_model') or 'unknown'
    for clause in review['clauses']:
        if 'original_grade' not in clause:
            clause['original_grade'] = voice_grade(clause['original'], grader)
        correction = clause['correction']
        clause['grade'] = (voice_grade(correction, 'reviewer') if correction
                           else clause['original_grade'])
    return review


def save(review):
    grade_review(review)
    DATA.mkdir(parents=True, exist_ok=True, mode=0o700)
    path = DATA / (review['id'] + '.json')
    tmp = DATA / (review['id'] + '.tmp')
    tmp.write_text(json.dumps(review, ensure_ascii=False, indent=2), encoding='utf-8')
    os.chmod(tmp, 0o600)
    os.replace(tmp, path)


def load(id):
    if not isinstance(id, str) or not __import__('re').fullmatch(r'[0-9a-f]{32}', id):
        raise ValueError('Invalid review ID')
    review = json.loads((DATA / (id + '.json')).read_text(encoding='utf-8'))
    if any('grade' not in clause for clause in review['clauses']):
        grade_review(review)
    return review


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        print(fmt % args, file=sys.stderr)
    def output(self, status, body, content='application/json'):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        self.send_header('Content-Type', content)
        self.send_header('Content-Length', str(len(data)))
        self.send_header('Cache-Control', 'no-store')
        self.end_headers()
        self.wfile.write(data)
    def do_GET(self):
        path = urlparse(self.path).path
        if path == '/':
            return self.output(200, (HERE / 'review.html').read_bytes(), 'text/html; charset=utf-8')
        if self.headers.get('X-Review-Token') != TOKEN:
            return self.output(403, {'error': 'Invalid session'})
        try:
            if path == '/api/session':
                self.output(200, {'root': str(ROOT), 'key_available': bool(os.environ.get('OPENROUTER_API_KEY'))})
            elif path == '/api/reviews':
                files = sorted(DATA.glob('*.json'), key=lambda f: f.stat().st_mtime, reverse=True) if DATA.exists() else []
                self.output(200, [{'id': r['id'], 'path': r['path'], 'created': r['created']} for r in (json.loads(f.read_text()) for f in files)])
            elif path.startswith('/api/reviews/'):
                self.output(200, load(path.rsplit('/', 1)[-1]))
            else:
                self.output(404, {'error': 'Not found'})
        except (ValueError, OSError, KeyError, json.JSONDecodeError) as e:
            self.output(400, {'error': str(e)})
    def do_POST(self):
        if self.headers.get('X-Review-Token') != TOKEN or self.headers.get('Origin') != 'http://' + self.headers.get('Host', ''):
            return self.output(403, {'error': 'Invalid session'})
        try:
            length = int(self.headers.get('Content-Length', '0'))
            if length > 1000000:
                raise ValueError('Request too large')
            body = json.loads(self.rfile.read(length))
            if self.path == '/api/assess':
                source = Path(body['path']).expanduser()
                source = (source if source.is_absolute() else ROOT / source).resolve()
                if not source.is_relative_to(ROOT) or not source.is_file():
                    raise ValueError('Choose a file inside the repository.')
                text = source.read_text(encoding='utf-8')
                if not text.strip() or len(text) > 30000:
                    raise ValueError('Choose a nonempty text file of at most 30,000 characters.')
                reuse_evaluator = body.get('reuse_evaluator', True)
                if type(reuse_evaluator) is not bool:
                    raise ValueError('reuse_evaluator must be a boolean.')
                clauses, provider = assess(
                    text, os.environ.get('OPENROUTER_API_KEY'), reuse_evaluator=reuse_evaluator,
                )
                from datetime import datetime, timezone
                review = {'id': uuid.uuid4().hex, 'path': str(source.relative_to(ROOT)), 'source': text, 'source_sha256': hashlib.sha256(text.encode()).hexdigest(), 'created': datetime.now(timezone.utc).isoformat(), 'clauses': clauses, 'provider': provider}
                save(review)
                self.output(200, review)
            elif self.path.startswith('/api/reviews/'):
                review = load(self.path.rsplit('/', 1)[-1])
                index, correction = body['index'], body['correction']
                if type(index) is not int or not 0 <= index < len(review['clauses']) or correction not in (None, 'active', 'passive', 'unclear'):
                    raise ValueError('Invalid correction')
                review['clauses'][index]['correction'] = correction
                save(review)
                self.output(200, review)
            else:
                self.output(404, {'error': 'Not found'})
        except (ValueError, OSError, KeyError, UnicodeError, json.JSONDecodeError) as e:
            self.output(400, {'error': str(e)})


if __name__ == '__main__':
    server = ThreadingHTTPServer(('127.0.0.1', int(os.environ.get('VOICE_REVIEW_PORT', '8765'))), Handler)
    print(f'Open http://127.0.0.1:{server.server_port}/#{TOKEN}', flush=True)
    server.serve_forever()
