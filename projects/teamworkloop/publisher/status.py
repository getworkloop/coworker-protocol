"""Compare the public site with main without requesting a deployment."""
import re
import sys
import subprocess

repo = "https://github.com/getworkloop/coworker-protocol.git"
site = "https://coworkerprotocol.org/revision.txt"


def revision(*args):
    value = subprocess.check_output(args, text=True, timeout=15).strip().split("\t")[0]
    if not re.fullmatch("[a-f0-9]{40}", value):
        raise ValueError(f"Unexpected revision from {args[0]}")
    return value


if __name__ == "__main__":
    try:
        main = revision("git", "ls-remote", repo, "refs/heads/main")
        live = revision("curl", "-q", "-fsS", "-H", "Cache-Control: no-cache", site)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"Could not verify the release. {error}", file=sys.stderr)
        sys.exit(2)
    if live != main:
        print(f"Revisions differ. Live {live}, main {main}.")
        sys.exit(1)
    print(f"coworkerprotocol.org matches main at {live}.")
