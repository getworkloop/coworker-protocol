#!/usr/bin/env python3
"""Read one snapshot from an opted-in RBel process."""
import argparse
import socket
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("directory", type=Path, help="private RBEL_OBSERVE_DIR used by the target")
parser.add_argument("pid", type=int, help="PID of the running RBel process")
args = parser.parse_args()
try:
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(2)
        client.connect(str(args.directory / f"rbel-{args.pid}.sock"))
        while data := client.recv(4096):
            print(data.decode("utf-8"), end="")
except OSError as error:
    parser.exit(1, f"observer unavailable: {error}\n")
