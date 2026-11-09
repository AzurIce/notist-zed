#!/usr/bin/env python3
"""Smoke-test the Notist stdio command configured in a trusted project."""
import argparse
import json
import os
import selectors
import subprocess
import tempfile
import time
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path, help="Trusted project whose .zed command may be executed")
    args = parser.parse_args()
    root = args.project.resolve()
    settings_path = root / ".zed/settings.json"
    settings = json.loads(settings_path.read_text()) if settings_path.exists() else {}
    binary = settings.get("lsp", {}).get("notist", {}).get("binary", {})
    command = [binary.get("path", "notist"), *binary.get("arguments", ["lsp"])]
    with tempfile.TemporaryFile() as errors:
        process = subprocess.Popen(command, cwd=root, env={**os.environ, **binary.get("env", {})},
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors)
        pending = bytearray()
        selector = selectors.DefaultSelector()
        selector.register(process.stdout, selectors.EVENT_READ)

        def send(message):
            data = json.dumps(message).encode()
            process.stdin.write(f"Content-Length: {len(data)}\r\n\r\n".encode() + data)
            process.stdin.flush()

        def response(expected_id):
            deadline = time.monotonic() + 60
            while time.monotonic() < deadline:
                if b"\r\n\r\n" in pending:
                    header, body = pending.split(b"\r\n\r\n", 1)
                    length = int(next(line.split(b":", 1)[1] for line in header.split(b"\r\n")
                                      if line.lower().startswith(b"content-length:")))
                    if len(body) >= length:
                        message = json.loads(body[:length])
                        pending[:] = body[length:]
                        if message.get("id") == expected_id:
                            if "error" in message:
                                raise RuntimeError(message["error"])
                            return message
                        continue
                if selector.select(timeout=1):
                    chunk = os.read(process.stdout.fileno(), 65536)
                    if not chunk:
                        break
                    pending.extend(chunk)
            errors.seek(0)
            raise RuntimeError("LSP timeout or EOF: " + errors.read().decode())

        try:
            send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                  "params": {"processId": os.getpid(), "rootUri": root.as_uri(), "capabilities": {}}})
            capabilities = response(1)["result"]["capabilities"]
            for feature in ("hoverProvider", "definitionProvider", "documentSymbolProvider"):
                if not capabilities.get(feature):
                    raise RuntimeError(f"Notist did not advertise {feature}")
            send({"jsonrpc": "2.0", "method": "initialized", "params": {}})
            send({"jsonrpc": "2.0", "id": 2, "method": "shutdown"})
            response(2)
            send({"jsonrpc": "2.0", "method": "exit"})
            process.stdin.close()
            process.wait(timeout=5)
            if process.returncode:
                raise RuntimeError(f"LSP exited with code {process.returncode}")
            print("Notist stdio initialization, capabilities and shutdown passed.")
        finally:
            selector.close()
            if process.poll() is None:
                process.kill()
                process.wait()


if __name__ == "__main__":
    main()
