"""Team terminals sharing a single CWR launch conversation."""
import argparse
import asyncio
import fcntl
import json
import os
from pathlib import Path
import secrets
import ssl
import subprocess
import sys

PROJECT = Path(__file__).resolve().parent
HOST = PROJECT.parent / "rbel-log/target/debug/rbel-log"
PEOPLE = ("randall", "dan")
SERVER = "launch.local"
# Each revision adds one reader without rewriting earlier messages.
ROOMS = {
    "assistant": ("launch-v2", "launch.sqlite", PEOPLE),
    "team": ("launch-v3", "launch-v3.sqlite", (*PEOPLE, "justin")),
    "launch": ("launch-v4", "launch-v4.sqlite", (*PEOPLE, "justin", "jose")),
}


def initialize(folder):
    folder.mkdir(mode=0o700, parents=True)
    config = folder / "openssl.cnf"
    config.write_text(f"[req]\ndistinguished_name=dn\n[dn]\n[server]\nsubjectAltName=DNS:{SERVER}\n")
    subprocess.run([
        "openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "30",
        "-subj", f"/CN={SERVER}", "-config", config, "-extensions", "server",
        "-keyout", folder / "host.key", "-out", folder / "host.pem",
    ], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    for name in PEOPLE:
        invite = dict(cert=(folder / "host.pem").read_text(), token=secrets.token_hex(32))
        (folder / f"{name}.invite").write_text(json.dumps(invite))


def line(value):
    return (json.dumps(value, ensure_ascii=False) + "\n").encode()


def encode_message(row, desktop, receipt=None):
    author, text, quote, ref, source = row
    if desktop:
        return line(["message", ref, author, text, source or None, receipt])
    return line([author, text, quote] if source else [author, text])


class Launch:
    def __init__(self, process, folder, assistant, people):
        self.assistant = assistant
        self.wake = asyncio.Event()
        self.process = process
        self.members = {}
        for name in people:
            invite = json.loads((folder / f"{name}.invite").read_text())
            self.members[invite["token"]] = name
        self.clients = {}
        self.lock = asyncio.Lock()

    async def request(self, *args):
        self.process.stdin.write(line(args))
        await self.process.stdin.drain()
        return json.loads(await self.process.stdout.readline())

    def deliver(self, messages, sender=None, receipt=None):
        deliveries = dict(messages)
        for client, (person, desktop) in self.clients.items():
            if client.transport.get_write_buffer_size() > 65536:
                client.close()
            elif not client.is_closing():
                client.write(encode_message(deliveries[person], desktop,
                                            receipt if client is sender else None))

    async def work(self):
        from assistant import Conversation

        conversation = Conversation()
        try:
            await self.respond(conversation)
        finally:
            await conversation.close()

    async def respond(self, conversation):

        # Check durable work on startup, including after a crash. The event
        # only wakes an idle worker. CWR owns the queue and the reply link.
        while True:
            async with self.lock:
                self.wake.clear()
                pending = await self.request("next")
            if not pending:
                await self.wake.wait()
                continue
            key, question, author = pending
            print("Started", key, flush=True)
            try:
                reply = await conversation.respond(question, author)
            except (OSError, TimeoutError, RuntimeError, UnicodeError) as error:
                print("Codex failed", type(error).__name__, file=sys.stderr, flush=True)
                reply = "I couldn't finish this request. Please mention me again to retry."
            async with self.lock:
                self.deliver(await self.request("reply", key, reply))
            print("Completed", key, flush=True)

    async def connect(self, reader, writer):
        try:
            token = await asyncio.wait_for(reader.readline(), 10)
            desktop = token.startswith(b"desktop-v1 ")
            name = self.members.get(token.removeprefix(b"desktop-v1 ").decode().strip())
            if not name:
                return
            # No commit can slip between reading history and going live.
            async with self.lock:
                history = await self.request("history", name)
                if desktop:
                    writer.write(line(["desktop-v1", name, list(self.members.values()),
                                       self.assistant, len(history)]))
                else:
                    writer.write(line(["joined", name]))
                for message in history:
                    writer.write(encode_message(message, desktop))
                self.clients[writer] = (name, desktop)
            await writer.drain()
            while raw := await reader.readline():
                text = raw.decode().rstrip("\r\n")
                receipt = None
                if desktop:
                    frame = json.loads(text)
                    if not isinstance(frame, list) or len(frame) != 2:
                        return
                    receipt, text = frame
                    if not isinstance(receipt, str) or not receipt.isprintable() or len(receipt) > 64:
                        return
                    if not isinstance(text, str):
                        return
                if not text.strip() or len(text) > 1000 or not text.isprintable():
                    return
                ask = self.assistant and text.split(maxsplit=1)[0] == "@assistant"
                async with self.lock:
                    # CWR scopes send IDs to the authenticated actor.
                    key = "desktop:" + receipt if desktop else secrets.token_hex(16)
                    result = await self.request("ask" if ask else "send", name, key, text)
                    if result[0] == "replay":
                        writer.write(line(["replay", receipt, result[1]]))
                    elif result[0] == "conflict":
                        writer.write(line(["conflict", receipt]))
                    else:
                        self.deliver(result, writer, receipt)
                        if ask:
                            self.wake.set()
                await writer.drain()
        except (ConnectionError, TimeoutError, ValueError):
            return
        finally:
            self.clients.pop(writer, None)
            writer.close()


async def serve(args):
    folder = args.folder.resolve()
    if not folder.exists():
        initialize(folder)
    # Keep the lock for the lifetime of this host, even on a different port.
    lock = (folder / "host.lock").open("a")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        raise SystemExit("This conversation already has a host.")
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.load_cert_chain(folder / "host.pem", folder / "host.key")
    role = "assistant"
    for candidate, (_, filename, _) in ROOMS.items():
        if (folder / filename).exists():
            role = candidate
    if role != "assistant" and not args.assistant:
        raise SystemExit("This room requires --assistant")
    _, database, people = ROOMS[role]
    process = await asyncio.create_subprocess_exec(
        HOST, "--project", PROJECT, folder / database,
        *([role] if args.assistant else []),
        stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE,
        limit=16 * 1024 * 1024,
    )
    try:
        if await process.stdout.readline() != line(["ready"]):
            raise RuntimeError("Could not open launch conversation")
        launch = Launch(process, folder, args.assistant, people)
        server = await asyncio.start_server(launch.connect, args.bind, args.port,
                                            ssl=tls, limit=8192)
        async with server:
            print("Listening on", *server.sockets[0].getsockname()[:2], flush=True)
            async with asyncio.TaskGroup() as tasks:
                if args.assistant:
                    tasks.create_task(launch.work())
                await process.wait()
                raise RuntimeError("CWR host stopped")
    finally:
        if process.returncode is None:
            process.terminate()
            await process.wait()


async def join(args):
    invite = json.loads(args.invite.read_text())
    tls = ssl.create_default_context(cadata=invite["cert"])
    reader, writer = await asyncio.open_connection(args.host, args.port, ssl=tls,
                                                   server_hostname=SERVER)
    writer.write((invite["token"] + "\n").encode())
    await writer.drain()
    welcome = await reader.readline()
    if not welcome:
        raise SystemExit("Invitation declined")
    _, name = json.loads(welcome)
    print(f"Joined as {name}", flush=True)

    async def receive():
        while raw := await reader.readline():
            author, text, *source = json.loads(raw)
            if source:
                print(f"  ↳ {source[0]}")
            print(f"{author}> {text}", flush=True)
        print("Host disconnected. Rejoin to read saved messages.", file=sys.stderr)

    async def send():
        stdin = asyncio.StreamReader()
        await asyncio.get_running_loop().connect_read_pipe(
            lambda: asyncio.StreamReaderProtocol(stdin), sys.stdin)
        while raw := await stdin.readline():
            text = raw.decode().rstrip("\r\n")
            if not text.strip():
                continue
            if len(text) > 1000 or not text.isprintable():
                print("Use up to 1000 printable characters.", file=sys.stderr)
                continue
            writer.write((text + "\n").encode())
            await writer.drain()

    try:
        done, pending = await asyncio.wait(
            [asyncio.create_task(send()), asyncio.create_task(receive())],
            return_when=asyncio.FIRST_COMPLETED)
        for task in pending:
            task.cancel()
        for task in done:
            task.result()
    finally:
        writer.close()


def main():
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True)
    host = commands.add_parser("host")
    host.add_argument("folder", type=Path)
    host.add_argument("--bind", default="127.0.0.1")
    host.add_argument("--assistant", action="store_true", help="answer explicit @assistant mentions")
    host.set_defaults(run=serve)
    client = commands.add_parser("join")
    client.add_argument("host")
    client.add_argument("invite", type=Path)
    client.set_defaults(run=join)
    for command in (host, client):
        command.add_argument("--port", type=int, default=8142)
    args = parser.parse_args()
    try:
        asyncio.run(args.run(args))
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.stderr.decode()) from error
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
