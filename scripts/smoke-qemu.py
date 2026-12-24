#!/usr/bin/env python3
"""Headless QEMU smoke test using raw serial pipes."""
import os
import select
import subprocess
import tempfile
import time

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
kernel = os.path.join(root, "target/riscv64gc-unknown-none-elf/debug/kernel")
tmp = tempfile.mkdtemp(prefix="riscvrogue-smoke-")
base = os.path.join(tmp, "serial")
in_path = base + ".in"
out_path = base + ".out"
os.mkfifo(in_path)
os.mkfifo(out_path)

qemu = subprocess.Popen(
    [
        "qemu-system-riscv64",
        "-machine", "virt",
        "-cpu", "rv64",
        "-smp", "1",
        "-m", "128M",
        "-bios", "default",
        "-display", "none",
        "-monitor", "none",
        "-serial", f"pipe:{base}",
        "-kernel", kernel,
    ],
    stdin=subprocess.DEVNULL,
    stdout=subprocess.DEVNULL,
    stderr=subprocess.DEVNULL,
)

# QEMU's pipe chardev uses .in for host->guest and .out for guest->host.
# Open the output side first (nonblocking) and the input side read/write so
# neither end blocks while QEMU starts up.
in_fd = os.open(in_path, os.O_RDWR | os.O_NONBLOCK)
out_fd = os.open(out_path, os.O_RDONLY | os.O_NONBLOCK)
output = bytearray()


def pump(timeout):
    ready, _, _ = select.select([out_fd], [], [], timeout)
    if ready:
        try:
            chunk = os.read(out_fd, 65536)
        except BlockingIOError:
            chunk = b""
        if chunk:
            output.extend(chunk)
    return bool(ready)


def wait_for(needle, timeout=10.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        if needle in output:
            return True
        if not pump(0.1) and qemu.poll() is not None:
            break
    return needle in output


def send(data):
    os.write(in_fd, data)


def fail(message):
    print(f"smoke test failed: {message}", flush=True)
    print(bytes(output[-1200:]).decode("latin1"), flush=True)
    qemu.kill()
    raise SystemExit(1)


def send_until(data, needle, timeout=8.0, interval=1.0):
    deadline = time.time() + timeout
    next_send = time.time()
    while time.time() < deadline:
        if needle in output:
            return True
        if time.time() >= next_send:
            send(data)
            next_send = time.time() + interval
        pump(0.1)
    return needle in output


if not wait_for(b"Press W, R, or P to begin"):
    fail("class selection screen did not appear")
time.sleep(0.4)
if not send_until(b"W\n", b"HP "):
    fail("game map did not appear after selecting a class")
if not send_until(b"#quit\n", b"Really quit? [yn]"):
    fail("quit confirmation did not appear")
time.sleep(1.0)
deadline = time.time() + 10
next_y = time.time()
while qemu.poll() is None and time.time() < deadline:
    if time.time() >= next_y:
        send(b"y\n")
        next_y = time.time() + 1.0
    pump(0.1)
if qemu.poll() is None:
    fail("QEMU did not shut down after quit")

for needle in (b"Sv39 online", b"device tree parsed", b"UART console online", b"game exited"):
    if needle not in output:
        fail(f"missing expected boot log: {needle.decode()}")
print("QEMU smoke test passed")
