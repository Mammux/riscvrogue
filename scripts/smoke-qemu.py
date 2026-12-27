#!/usr/bin/env python3
"""Headless QEMU smoke test using virtio keyboard events via the monitor."""
import os
import socket
import subprocess
import tempfile
import time

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
kernel = os.path.join(root, "target/riscv64gc-unknown-none-elf/debug/kernel")
tmp = tempfile.mkdtemp(prefix="riscvrogue-smoke-")
monitor_path = os.path.join(tmp, "monitor.sock")
log_path = os.path.join(tmp, "serial.log")
use_unix_monitor = hasattr(socket, "AF_UNIX")
if use_unix_monitor:
    monitor_arg = f"unix:{monitor_path},server=on,wait=off"
else:
    # Windows Python builds may not expose Unix sockets; fall back to a
    # loopback TCP monitor so the smoke test runs there too.
    probe = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    probe.bind(("127.0.0.1", 0))
    monitor_port = probe.getsockname()[1]
    probe.close()
    monitor_arg = f"tcp:127.0.0.1:{monitor_port},server=on,wait=off"

qemu = subprocess.Popen(
    [
        "qemu-system-riscv64",
        "-machine", "virt",
        "-cpu", "rv64",
        "-smp", "1",
        "-m", "128M",
        "-bios", "default",
        "-display", "none",
        "-device", "virtio-gpu-device",
        "-device", "virtio-keyboard-device",
        "-monitor", monitor_arg,
        "-serial", f"file:{log_path}",
        "-kernel", kernel,
    ],
    stdin=subprocess.DEVNULL,
    stdout=subprocess.DEVNULL,
    stderr=subprocess.DEVNULL,
)


def log_text():
    try:
        with open(log_path, "rb") as handle:
            return handle.read()
    except OSError:
        return b""


def wait_for_log(needle, timeout=10.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        if needle in log_text():
            return True
        if qemu.poll() is not None:
            return False
        time.sleep(0.1)
    return False


def fail(message):
    print(f"smoke test failed: {message}", flush=True)
    print(log_text()[-1200:].decode("latin1"), flush=True)
    qemu.kill()
    raise SystemExit(1)


if not wait_for_log(b"starting game"):
    fail("game did not start")

if use_unix_monitor:
    monitor = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    monitor_address = monitor_path
else:
    monitor = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    monitor_address = ("127.0.0.1", monitor_port)
for _ in range(100):
    try:
        monitor.connect(monitor_address)
        break
    except OSError:
        if qemu.poll() is not None:
            fail("QEMU exited before the monitor socket was ready")
        time.sleep(0.05)
else:
    fail("could not connect to the QEMU monitor")


def key(name, delay=0.25):
    monitor.sendall(f"sendkey {name}\n".encode())
    time.sleep(delay)


# Let the class-selection screen render, choose Warrior, then quit through
# the extended command (shift-3 is '#').
time.sleep(0.5)
key("w")
time.sleep(0.4)
for name in ("shift-3", "q", "u", "i", "t", "ret"):
    key(name)
time.sleep(0.4)
for name in ("y",):
    key(name)
monitor.close()

deadline = time.time() + 10
while qemu.poll() is None and time.time() < deadline:
    time.sleep(0.1)
if qemu.poll() is None:
    # Retry confirmation once in case the class animation was still running.
    fail("QEMU did not shut down after quit")

log = log_text()
for needle in (b"Sv39 online", b"device tree parsed", b"UART console online", b"game exited"):
    if needle not in log:
        fail(f"missing expected boot log: {needle.decode()}")
print("QEMU smoke test passed")
