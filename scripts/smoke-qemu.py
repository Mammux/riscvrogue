#!/usr/bin/env python3
"""Headless QEMU smoke test.

The first boot uses the graphical console: it starts a game with virtio
keyboard events, saves it to a disk and quits. The second boot has no display,
so the game runs on the serial port, where its text can be read: it loads the
saved game and quits.
"""
import os
import shutil
import socket
import subprocess
import tempfile
import threading
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KERNEL = os.path.join(ROOT, "target/riscv64gc-unknown-none-elf/debug/kernel")
SLOT_OFFSET = 16 * 512
SLOT_MAGIC = b"RSVSLOT1"
CTRL_L = b"\x0c"

tmp = tempfile.mkdtemp(prefix="riscvrogue-smoke-")
disk_path = os.path.join(tmp, "disk.img")
with open(disk_path, "wb") as disk:
    disk.truncate(8 * 1024 * 1024)


class Machine:
    """A running QEMU. Everything it prints on the serial port is kept."""

    def __init__(self, *arguments):
        self.output = bytearray()
        self.process = subprocess.Popen(
            [
                "qemu-system-riscv64",
                "-machine", "virt",
                "-cpu", "rv64",
                "-smp", "1",
                "-m", "128M",
                "-bios", "default",
                "-display", "none",
                "-serial", "stdio",
                "-drive", f"if=none,id=drv0,format=raw,file={disk_path}",
                "-device", "virtio-blk-device,drive=drv0",
                "-kernel", KERNEL,
                *arguments,
            ],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            bufsize=0,
        )
        threading.Thread(target=self.read_output, daemon=True).start()

    def read_output(self):
        while chunk := self.process.stdout.read(4096):
            self.output.extend(chunk)

    def fail(self, message):
        print(f"smoke test failed: {message}", flush=True)
        print(self.output[-1200:].decode("latin1"), flush=True)
        self.process.kill()
        raise SystemExit(1)

    def wait_until(self, condition, message, timeout=15.0):
        deadline = time.time() + timeout
        while not condition():
            if time.time() > deadline or self.process.poll() is not None:
                # Output may arrive just before QEMU exits.
                time.sleep(0.2)
                if condition():
                    return
                self.fail(message)
            time.sleep(0.05)

    def expect(self, text, start=0):
        self.wait_until(lambda: text in self.output[start:], f"missing output: {text.decode()}")

    def expect_exit(self):
        self.expect(b"game exited")
        self.wait_until(lambda: self.process.poll() is not None, "QEMU did not shut down")


def connect_monitor(machine, family, address):
    monitor = socket.socket(family, socket.SOCK_STREAM)
    for _ in range(100):
        try:
            monitor.connect(address)
            return monitor
        except OSError:
            if machine.process.poll() is not None:
                break
            time.sleep(0.05)
    machine.fail("could not connect to the QEMU monitor")


def test_graphical_console_and_saving():
    if hasattr(socket, "AF_UNIX"):
        family = socket.AF_UNIX
        address = os.path.join(tmp, "monitor.sock")
        monitor_arg = f"unix:{address},server=on,wait=off"
    else:
        # Windows Python builds may not expose Unix sockets; fall back to a
        # loopback TCP monitor so the smoke test runs there too.
        family = socket.AF_INET
        with socket.socket(family, socket.SOCK_STREAM) as probe:
            probe.bind(("127.0.0.1", 0))
            address = probe.getsockname()
        monitor_arg = f"tcp:127.0.0.1:{address[1]},server=on,wait=off"

    machine = Machine(
        "-device", "virtio-gpu-device",
        "-device", "virtio-keyboard-device",
        "-monitor", monitor_arg,
    )
    machine.expect(b"starting game")
    for text in (
        b"Sv39 online",
        b"device tree parsed",
        b"UART console online",
        b"block storage online",
        b"framebuffer console online",
    ):
        machine.expect(text)
    monitor = connect_monitor(machine, family, address)

    def keys(*names):
        for name in names:
            monitor.sendall(f"sendkey {name}\n".encode())
            time.sleep(0.25)

    def slot_written():
        with open(disk_path, "rb") as disk:
            disk.seek(SLOT_OFFSET)
            return disk.read(len(SLOT_MAGIC)) == SLOT_MAGIC

    # Let the class selection appear, choose Warrior, and save. Saving now
    # asks for SPACE to quit, which also ends the run for the reload test.
    time.sleep(0.5)
    keys("w", "shift-s")
    machine.wait_until(slot_written, "the game was not saved to disk")
    keys("spc")
    machine.expect_exit()
    monitor.close()


def test_serial_console_and_loading():
    machine = Machine("-monitor", "none")
    machine.expect(b"falling back to UART serial console")
    machine.expect(b"Reload the saved game?")

    def type_and_expect(typed, *texts):
        # Only changes are sent, so ask for the whole screen.
        start = len(machine.output)
        machine.process.stdin.write(typed + CTRL_L)
        for text in texts:
            machine.expect(text, start)

    type_and_expect(b"y", b"Game loaded.", b"Warrior")
    for byte in b"#quit\ny":
        machine.process.stdin.write(bytes([byte]))
        machine.process.stdin.flush()
        time.sleep(0.05)
    machine.expect_exit()


try:
    test_graphical_console_and_saving()
    test_serial_console_and_loading()
finally:
    shutil.rmtree(tmp, ignore_errors=True)
print("QEMU smoke test passed")
