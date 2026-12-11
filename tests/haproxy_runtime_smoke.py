#!/usr/bin/env python3
"""Exercise a real HAProxy TCP listener with TLS terminated only at the backend.

This is a local CI smoke test. It does not prove the production network path,
hybrid key exchange, mTLS identity lifecycle, or production gateway hardening.
"""
from __future__ import annotations

import os
import shutil
import socket
import socketserver
import ssl
import subprocess
import tempfile
import threading
import time
from pathlib import Path


class TLSEchoHandler(socketserver.BaseRequestHandler):
    def handle(self) -> None:
        context = self.server.ssl_context  # type: ignore[attr-defined]
        try:
            with context.wrap_socket(self.request, server_side=True) as tls:
                while True:
                    data = tls.recv(65536)
                    if not data:
                        break
                    tls.sendall(data)
        except (ssl.SSLError, OSError):
            # Expected for a client-side negative handshake or teardown.
            return


class TLSEchoServer(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True

    def __init__(self, address: tuple[str, int], context: ssl.SSLContext):
        self.ssl_context = context
        super().__init__(address, TLSEchoHandler)


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def wait_for_listener(process: subprocess.Popen[bytes], port: int) -> None:
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"HAProxy exited early with status {process.returncode}")
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.25):
                return
        except OSError:
            time.sleep(0.1)
    raise TimeoutError("HAProxy listener did not become ready")


def main() -> int:
    haproxy = shutil.which("haproxy")
    openssl = shutil.which("openssl")
    if not haproxy or not openssl:
        raise RuntimeError("haproxy and openssl must be installed")

    with tempfile.TemporaryDirectory(prefix="aegis-haproxy-runtime-") as tmp:
        root = Path(tmp)
        cert = root / "server.crt"
        key = root / "server.key"
        subprocess.run(
            [
                openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                "-keyout", str(key), "-out", str(cert), "-days", "1",
                "-subj", "/CN=localhost",
                "-addext", "subjectAltName=DNS:localhost",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )

        backend_port = free_port()
        frontend_port = free_port()
        server_context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        server_context.load_cert_chain(certfile=str(cert), keyfile=str(key))
        backend = TLSEchoServer(("127.0.0.1", backend_port), server_context)
        backend_thread = threading.Thread(target=backend.serve_forever, daemon=True)
        backend_thread.start()

        config = root / "haproxy.cfg"
        config.write_text(
            "global\n"
            "    maxconn 128\n"
            "defaults\n"
            "    mode tcp\n"
            "    timeout connect 2s\n"
            "    timeout client 10s\n"
            "    timeout server 10s\n"
            "frontend test_tls_passthrough\n"
            f"    bind 127.0.0.1:{frontend_port}\n"
            "    mode tcp\n"
            "    default_backend test_tls_destination\n"
            "backend test_tls_destination\n"
            "    mode tcp\n"
            f"    server destination 127.0.0.1:{backend_port}\n",
            encoding="utf-8",
        )

        subprocess.run([haproxy, "-c", "-f", str(config)], check=True)
        process = subprocess.Popen(
            [haproxy, "-db", "-f", str(config)],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        try:
            wait_for_listener(process, frontend_port)
            client_context = ssl.create_default_context(cafile=str(cert))
            client_context.minimum_version = ssl.TLSVersion.TLSv1_2
            payload = b"AEGIS-PQ opaque TLS forwarding smoke test\x00\xff"
            with socket.create_connection(("127.0.0.1", frontend_port), timeout=5) as raw:
                with client_context.wrap_socket(raw, server_hostname="localhost") as tls:
                    tls.settimeout(5)
                    tls.sendall(payload)
                    received = bytearray()
                    while len(received) < len(payload):
                        chunk = tls.recv(len(payload) - len(received))
                        if not chunk:
                            break
                        received.extend(chunk)
            if bytes(received) != payload:
                raise AssertionError(
                    f"TLS echo mismatch: expected {payload!r}, received {bytes(received)!r}"
                )
        finally:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
            backend.shutdown()
            backend.server_close()
            backend_thread.join(timeout=2)

    print("PASS: TLS client-to-backend echo succeeded through HAProxy TCP mode")
    print("LIMIT: local smoke evidence only; not production topology or PQ/mTLS proof")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
