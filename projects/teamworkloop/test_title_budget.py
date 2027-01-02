"""Conversation budgets and metered usage through two independent CWR writers."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Barrier
import unittest

from test_coworkers import store_session


ROLE = "title-coordinate-assistant"
ADDRESS = "@assistant--read--budgeted_title"
BUILD = "b" * 64


def queued(call, scope, label):
    sent = call("ask", "dan", label, "@assistant test " + label, scope, 1)
    msg = sent[2][0][1]
    return scope, msg[3][2], msg[-1]


def request(call, turn, key="read", maximum=50000, now=100, actor="assistant"):
    scope, source, version = turn
    fields = {"request_id": key, "max_steps": maximum}
    return call("worker-action", actor, source,
                [source, version, ADDRESS, fields], scope, False, now)[1:]


def race(left, right):
    barrier = Barrier(2)

    def task(run):
        barrier.wait(timeout=10)
        return run()

    with ThreadPoolExecutor(max_workers=2) as pool:
        results = [pool.submit(task, fn) for fn in (left, right)]
        return [r.result(timeout=100) for r in results]


def budget(call, turn, fields=None, verb="read", actor="assistant"):
    scope, source, version = turn
    args = [source, version, f"@assistant--{verb}--budget", fields if fields is not None else {}]
    result = call("worker-action", actor, source, args, scope, False, 100)[1:]
    if result[0] == 200:
        return dict(result[1])
    return result[0]


def create(call, turn, amount):
    return budget(call, turn, {"amount": amount}, "create")


def totals(used, amount=None):
    result = {"unit": "rbel_wasm_dispatch", "used": used}
    if amount is not None:
        result.update(amount=amount, remaining=amount-used)
    return result


class ConversationBudget(unittest.TestCase):
    def test_no_meter_and_concurrent_creation(self):
        with TemporaryDirectory() as path:
            db = Path(path) / "launch.sqlite"
            with store_session(db) as a:
                x = queued(a, 1, "set")
                child = a("create", "dan", "one", "Desktop", 1, 0)[1]
                y = queued(a, child, "set-child")
                before = a("log-position")
                self.assertEqual(budget(a, x), totals(0))
                self.assertEqual(budget(a, x, actor="dan"), 403)
                self.assertEqual(create(a, (child, x[1], x[2]), 10), 403)
                self.assertEqual(create(a, (1, x[1], x[2]+1), 10), 409)
                self.assertEqual(budget(a, x, {"amount": 1}), 400)
                for bad in ({}, {"amount": -1}, {"amount": "5"}, {"amount": True},
                            {"amount": 1, "scope": child}, {"amount": 1, "used": 0}):
                    self.assertEqual(budget(a, x, bad, "create"), 400)
                self.assertEqual(request(a, x)[0], 403)
                self.assertEqual(a("log-position"), before)

                # Both worker sessions must have the pending turns in their
                # active responder list before competing for the first write.
                with store_session(db) as b:
                    results = race(lambda: create(a, x, 100), lambda: create(b, x, 100))
                    self.assertEqual(results, [totals(0, 100)] * 2)
                    self.assertEqual(a("log-position")[1], before[1]+1)
                    results = race(lambda: create(a, y, 1), lambda: create(b, y, 2))
                    self.assertEqual(results.count(409), 1)
                    winner, = [v for v in results if v != 409]
                    self.assertIn(winner, (totals(0, 1), totals(0, 2)))
                    after = b("log-position")
                    self.assertEqual(after[1], before[1]+2)
            with store_session(db) as c:
                self.assertEqual(create(c, x, 100), totals(0, 100))
                self.assertEqual(create(c, x, 0), 409)
                self.assertEqual(budget(c, y), winner)
                self.assertEqual(c("log-position"), after)
                self.assertEqual(c("send", "dan", "normal", "hello", child, 2)[0], "send")

    def test_rollup_retry_and_recovery(self):
        with TemporaryDirectory() as path:
            db = Path(path) / "launch.sqlite"
            with store_session(db, ROLE) as a:
                parent = a("create", "dan", "desktop", "Desktop", 1, 0)[1]
                left = a("create", "dan", "left", "Notifications", parent, 0)[1]
                right = a("create", "dan", "right", "Navigation", parent, 0)[1]
                outside = a("create", "dan", "outside", "Other", 1, 0)[1]
                policy = ["randall", "decision-1", 10, 200, parent, BUILD]
                self.assertEqual(a("title-configure", policy)[1:], ["ready"])
                root, p, x, y, z = [queued(a, scope, str(scope)) for scope in
                                   (1, parent, left, right, outside)]
                before = a("log-position")
                self.assertEqual(request(a, z)[0], 403)
                self.assertEqual(request(a, x, now=9)[0], 403)
                self.assertEqual(request(a, x, now=200)[0], 403)
                self.assertEqual(request(a, x, maximum=0)[0], 400)
                self.assertEqual(request(a, x, key="space key")[0], 400)
                self.assertEqual(a("log-position"), before)

                with store_session(db, ROLE) as b:
                    b("title-configure", policy)
                    results = race(lambda: request(a, x), lambda: request(b, x))
                    launch, = [r for r in results if r[0] == "launch-title"]
                    pending, = [dict(r[1]) for r in results if r[0] == 200]
                    self.assertEqual(pending, {"request_id": "read", "state": "pending"})
                    self.assertEqual(launch[2:], [50000, "Notifications", BUILD])
                    self.assertEqual(request(a, x, maximum=49999)[0], 409)
                    self.assertEqual(budget(a, x), totals(0))
                    self.assertEqual(create(a, p, 100), totals(0, 100))
                    self.assertEqual(create(a, x, 0), totals(0, 0))

                    # Two writers receive the same terminal reading. Only one
                    # commits usage, even before delivery has finished.
                    def measure(writer):
                        return writer("title-reading", launch[1], x[1],
                                      ["settled", 49344, "Notifications", BUILD])
                    before = a("log-position")[1]
                    race(lambda: measure(a), lambda: measure(b))
                    saved = a("log-position")[1]
                    self.assertEqual(saved, before+1)
                    self.assertEqual(budget(b, p), totals(656, 100))
                    self.assertEqual(budget(a, x), totals(656, 0))
                    self.assertEqual(budget(b, y), totals(0))

            with store_session(db, ROLE) as c:
                c("title-configure", policy)
                self.assertEqual(c("log-position")[1], saved+1)
                self.assertEqual(dict(request(c, x)[1]), {
                    "state": "settled", "title": "Notifications",
                    "request_id": "read", "spent": 656,
                })
                self.assertEqual(budget(c, root), totals(656))
                self.assertEqual(create(c, root, 500), totals(656, 500))
                self.assertEqual(budget(c, z), totals(0))
                # All ancestors over target, no budget on this sibling.
                other = request(c, y, maximum=11)
                self.assertEqual(other[0], "launch-title")
                c("stop", dict(member="dan", conversation=right, message=y[1], receipt="stop"))
                c("title-reading", other[1], y[1], ["exhausted", 0, None, BUILD])
                c("title-settle", other[1])
                self.assertEqual(request(c, y, maximum=11)[0], 403)
                self.assertEqual(budget(c, p), totals(667, 100))
                self.assertEqual(budget(c, x), totals(656, 0))
                self.assertEqual(request(c, x, "unknown")[0], "launch-title")
                self.assertEqual(budget(c, root), totals(667, 500))
                saved = c("log-position")

            with store_session(db, ROLE) as d:
                d("title-configure", policy)
                self.assertEqual(dict(request(d, x, "unknown")[1]),
                                 {"state": "pending", "request_id": "unknown"})
                self.assertEqual(budget(d, p), totals(667, 100))
                self.assertEqual(d("log-position"), saved)

            # Turning off the sandbox leaves budget reads available.
            with store_session(db, "coordinate-assistant") as ordinary:
                self.assertEqual(request(ordinary, x)[0], 403)
                self.assertEqual(budget(ordinary, root), totals(667, 500))
                self.assertEqual(budget(ordinary, z), totals(0))
                self.assertEqual(ordinary("log-position"), saved)


if __name__ == "__main__":
    unittest.main()
