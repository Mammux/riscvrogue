#!/usr/bin/env python3
"""Headless rvemu smoke test.

Boots the rvemu image on the serial console, saves a game, quits, and then
boots again to load the save. rvemu has no shutdown call, so a normal quit
ends with a fatal trap and the rvemu CLI writing the disk image back out.
"""
import os
import shutil
import subprocess
import tempfile
import threading
import time

RVEMU = os.environ["RISCVROGUE_RVEMU_CLI"]
IMAGE = os.environ["RISCVROGUE_RVEMU_IMAGE"]
SLOT_OFFSET = 16 * 512
SLOT_MAGIC = b"RSVSLOT1"

tmp = tempfile.mkdtemp(prefix="riscvrogue-rvemu-")
disk_path = os.path.join(tmp, "disk.img")
with open(disk_path, "wb") as disk:
    disk.truncate(8 * 1024 * 1024)


class Machine:
    def __init__(self):
        self.output = bytearray()
        self.process = subprocess.Popen(
            [RVEMU, "-k", IMAGE, "-f", disk_path],
            cwd=tmp,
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
        print(f"rvemu smoke test failed: {message}", flush=True)
        print(self.output[-2000:].decode("latin1"), flush=True)
        self.process.kill()
        raise SystemExit(1)

    def wait_until(self, condition, message, timeout=30.0):
        deadline = time.time() + timeout
        while not condition():
            if time.time() > deadline or self.process.poll() is not None:
                time.sleep(0.1)
                if condition():
                    return
                self.fail(message)
            time.sleep(0.05)

    def expect(self, text, start=0):
        self.wait_until(lambda: text in self.output[start:], f"missing output: {text.decode()}")

    def send(self, data):
        self.process.stdin.write(data)
        self.process.stdin.flush()

    def expect_exit(self):
        self.wait_until(lambda: self.process.poll() is not None, "rvemu did not exit")
        if self.process.returncode != 0:
            self.fail(f"rvemu exited with status {self.process.returncode}")

    def wait_for_game_start(self):
        self.expect(b"starting game")
        self.wait_until(
            lambda: (
                b"Choose a character class" in self.output
                or b"Reload the saved game?" in self.output
            ),
            "neither class selection nor reload prompt appeared",
        )


def test_save_and_load():
    machine = Machine()
    machine.wait_for_game_start()
    machine.expect(b"block storage online")
    start = len(machine.output)
    machine.send(b"w")
    machine.expect(b"You begin as a Warrior", start)
    # CP437 wall corners must arrive as UTF-8, not Latin-1 mojibake.
    machine.expect("┌".encode("utf-8"), start)
    machine.send(b"S")
    machine.expect(b"Game saved.", start)
    machine.send(b"#quit\n")
    machine.expect(b"Really quit?", start)
    machine.send(b"y")
    machine.expect(b"game exited", start)
    machine.expect_exit()

    with open(disk_path, "rb") as disk:
        disk.seek(SLOT_OFFSET)
        if disk.read(len(SLOT_MAGIC)) != SLOT_MAGIC:
            machine.fail("the save was not written to the disk image")

    machine = Machine()
    machine.wait_for_game_start()
    start = len(machine.output)
    if b"Reload the saved game?" in machine.output[start:]:
        machine.send(b"y")
    else:
        machine.send(b"w")
        machine.expect(b"You begin as a Warrior", start)
        machine.send(b"L")
    machine.expect(b"Game loaded.", start)
    machine.send(b"#quit\n")
    machine.expect(b"Really quit?", start)
    machine.send(b"y")
    machine.expect(b"game exited", start)
    machine.expect_exit()


try:
    test_save_and_load()
finally:
    shutil.rmtree(tmp, ignore_errors=True)
print("rvemu smoke test passed")
