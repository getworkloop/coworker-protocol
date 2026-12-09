#!/usr/bin/env python3
"""Terminal regression; run RBEL_TEST_BINARY=/path/to/rbel python3 test_repl_resize.py."""
import os
import shutil
import subprocess
import tempfile
import time
import unittest


@unittest.skipUnless(shutil.which("tmux") and os.environ.get("RBEL_TEST_BINARY"),
                     "requires tmux and RBEL_TEST_BINARY")
class ResizeRedraw(unittest.TestCase):
    def test_edit_after_narrowing_does_not_fill_scrollback(self):
        with tempfile.TemporaryDirectory(prefix="rbel-resize-") as directory:
            socket = os.path.join(directory, "tmux.sock")

            def tmux(*args):
                return subprocess.check_output(["tmux", "-S", socket, *args], text=True)

            def wait_for(text):
                deadline = time.monotonic() + 10
                while time.monotonic() < deadline:
                    screen = tmux("capture-pane", "-p", "-J", "-t", "0")
                    if text in screen:
                        return screen
                    time.sleep(0.05)
                self.fail(f"timed out waiting for {text!r} in {screen!r}")

            try:
                tmux("new-session", "-d", "-x", "40", "-y", "12", os.environ["RBEL_TEST_BINARY"])
                wait_for("rbel example>")
                source = "'abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
                tmux("send-keys", "-t", "0", "-l", source)
                wait_for("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
                tmux("resize-window", "-t", "0", "-x", "18", "-y", "12")
                tmux("send-keys", "-t", "0", "-l", "x")
                wait_for("VWXYZx")
                history_before = int(tmux("display-message", "-p", "-t", "0", "#{history_size}"))
                for letter in "yz":
                    tmux("send-keys", "-t", "0", "-l", letter)
                    wait_for("VWXYZx" + ("y" if letter == "y" else "yz"))
                history_after = int(tmux("display-message", "-p", "-t", "0", "#{history_size}"))
                self.assertEqual(history_after, history_before, "editing copied redraws to scrollback")
                history = tmux("capture-pane", "-p", "-J", "-S", "-100", "-t", "0")
                self.assertNotIn("VWXYZx\n", history)
                self.assertNotIn("VWXYZxy\n", history)
                tmux("send-keys", "-t", "0", "Enter")
                wait_for("=> abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZxyz")
            finally:
                subprocess.run(["tmux", "-S", socket, "kill-server"],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)


if __name__ == "__main__":
    unittest.main()
