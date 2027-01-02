"""Authorization, accounting and stale-writer checks at the private CWR store."""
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
        return [r.result(timeout=45) for r in results]


class TitleBudget(unittest.TestCase):
    def test_shared_holds_and_recovery(self):
        with TemporaryDirectory() as path:
            db = Path(path) / "launch.sqlite"
            with store_session(db, ROLE) as a:
                parent = a("create", "dan", "desktop", "Desktop", 1, 0)[1]
                left = a("create", "dan", "left", "Notifications", parent, 0)[1]
                right = a("create", "dan", "right", "Navigation", parent, 0)[1]
                outside = a("create", "dan", "outside", "Other", 1, 0)[1]
                policy = ["randall", "decision-1", 10, 200, parent, 1,
                          [[1, 100000], [parent, 70000], [left, 50000], [right, 40000],
                           [outside, 30000]], BUILD]
                self.assertEqual(a("title-configure", policy)[1:], ["ready"])
                x, y, z = [queued(a, scope, name) for scope, name in
                           [(left, "first"), (right, "second"), (outside, "third")]]
                before = a("log-position")
                self.assertEqual(request(a, z)[0], 403)  # spend permission alone
                self.assertEqual(request(a, x, now=9)[0], 403)
                self.assertEqual(request(a, x, now=200)[0], 403)
                self.assertEqual(request(a, x, actor="dan")[0], 403)
                self.assertEqual(request(a, (right, x[1], x[2]))[0], 403)
                self.assertEqual(request(a, (left, x[1], 1))[0], 409)
                self.assertEqual(request(a, x, maximum=0)[0], 400)
                self.assertEqual(request(a, x, key="space key")[0], 400)
                self.assertEqual(a("log-position"), before)

                with store_session(db, ROLE) as b:
                    b("title-configure", policy)
                    results = race(lambda: request(a, x), lambda: request(b, x))
                    launch, = [r for r in results if r[0] == "launch-title"]
                    pending, = [dict(r[1]) for r in results if r[0] == 200]
                    self.assertEqual(pending["state"], "pending")
                    self.assertEqual(launch[2:], [50000, "Notifications", BUILD])
                    self.assertEqual(a("log-position")[1], before[1] + 1)
                    self.assertEqual(request(a, x, maximum=49999)[0], 409)
                    denied = request(b, y, maximum=30000)
                    self.assertEqual(dict(denied[1]), {
                        "request_id": "read", "state": "denied", "spendable": 20000,
                    })
                    # Stop after recording the reading, without explicitly settling.
                    a("title-reading", launch[1], x[1], ["settled", 49344, "Notifications", BUILD])
                    saved = a("log-position")[1]

            with store_session(db, ROLE) as c:
                c("title-configure", policy)
                self.assertEqual(c("log-position")[1], saved + 1)
                receipt = request(c, x)
                self.assertEqual(dict(receipt[1]), {
                    "state": "settled", "title": "Notifications", "request_id": "read",
                    "spent": 656, "released": 49344, "spendable": 49344,
                })
                self.assertEqual(request(c, y, maximum=30000), denied)
                self.assertEqual(c("log-position")[1], saved + 1)
                new = request(c, y, key="fresh", maximum=30000)
                self.assertEqual(new[0], "launch-title")
                c("stop", dict(member="dan", conversation=right, message=y[1], receipt="stop"))
                c("title-reading", new[1], y[1], ["settled", 29344, "Navigation", BUILD])
                c("title-settle", new[1])
                self.assertEqual(request(c, y, key="fresh", maximum=30000)[0], 403)
                orphan = request(c, x, "orphan", maximum=20000)
                self.assertEqual(orphan[0], "launch-title")
                final = c("log-position")

            with store_session(db, ROLE) as d:
                d("title-configure", policy)
                self.assertEqual(request(d, x), receipt)
                self.assertEqual(dict(request(d, x, "orphan", maximum=20000)[1]),
                                 {"state": "pending", "request_id": "orphan", "spendable": 29344})
                self.assertEqual(d("log-position"), final)

            # With the opt-in removed the graph can still be read and written,
            # but even an existing request cannot be used to retrieve a title.
            with store_session(db, "coordinate-assistant") as ordinary:
                self.assertEqual(request(ordinary, x)[0], 403)
                self.assertEqual(ordinary("log-position"), final)
                self.assertEqual(ordinary("send", "dan", "unrelated", "hello", left, 2)[0], "send")

    def test_program_permission_alone(self):
        with TemporaryDirectory() as path, store_session(Path(path)/"room.sqlite", ROLE) as c:
            child = c("create", "dan", "branch", "Allowed", 1, 0)[1]
            c("title-configure", ["randall", "decision-2", 1, 200, 1, child,
                                  [[1, 100000], [child, 70000]], BUILD])
            unknown = c("create", "dan", "new", "Unbudgeted", child, 0)[1]
            unbudgeted = queued(c, unknown, "new-job")
            turn = queued(c, 1, "root")
            before = c("log-position")
            self.assertEqual(request(c, turn)[0], 403)
            self.assertEqual(request(c, unbudgeted)[0], 403)
            self.assertEqual(before, c("log-position"))


if __name__ == "__main__":
    unittest.main()
