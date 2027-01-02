#!/usr/bin/env python3
"""Cross-platform Cargo runner for `cargo run -p kernel`.

Creates an 8 MiB raw disk image on first use, picks a QEMU display backend,
asks VirtIO GPU for a scanout matching the host display when possible, and
launches QEMU. Environment variables:
  RISCVROGUE_SCREEN=WIDTHxHEIGHT  resolution override
  RISCVROGUE_DISPLAY=NAME         display backend (e.g. gtk/sdl/cocoa) or
                                  "none" to run in the serial terminal
"""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IMAGE = ROOT / "target" / "riscvrogue-disk.img"
DISPLAY_BACKENDS = ("cocoa", "gtk", "sdl")


def detect_screen_resolution():
    override = os.environ.get("RISCVROGUE_SCREEN")
    if override:
        match = re.match(r"^\s*(\d+)[xX](\d+)\s*$", override)
        if match:
            return int(match.group(1)), int(match.group(2))
    if sys.platform == "darwin":
        try:
            output = subprocess.run(
                ["system_profiler", "SPDisplaysDataType"],
                capture_output=True,
                text=True,
                check=False,
            ).stdout
            match = re.search(r"Resolution:\s*(\d+)\s*x\s*(\d+)", output)
            if match:
                return int(match.group(1)), int(match.group(2))
        except OSError:
            pass
    elif sys.platform == "win32":
        try:
            import ctypes

            # Ask Windows for physical pixels instead of DPI-scaled logical
            # pixels; otherwise a 150-200% scaled laptop display reports a
            # much smaller resolution and the QEMU window starts tiny.
            try:
                ctypes.windll.shcore.SetProcessDpiAwareness(2)
            except Exception:
                try:
                    ctypes.windll.user32.SetProcessDPIAware()
                except Exception:
                    pass
            width = ctypes.windll.user32.GetSystemMetrics(0)
            height = ctypes.windll.user32.GetSystemMetrics(1)
            if width > 0 and height > 0:
                return width, height
        except Exception:
            pass
    elif shutil.which("xrandr"):
        try:
            output = subprocess.run(
                ["xrandr", "--current"],
                capture_output=True,
                text=True,
                check=False,
            ).stdout
            match = re.search(r" connected primary (\d+)x(\d+)\+", output)
            if not match:
                match = re.search(r" connected (\d+)x(\d+)\+", output)
            if match:
                return int(match.group(1)), int(match.group(2))
        except OSError:
            pass
    return None


def choose_display():
    override = os.environ.get("RISCVROGUE_DISPLAY")
    if override:
        if override == "none":
            return None
        return override
    if sys.platform.startswith("linux") and not (
        os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY")
    ):
        return None
    try:
        output = subprocess.run(
            ["qemu-system-riscv64", "-display", "help"],
            capture_output=True,
            text=True,
            check=False,
        )
        available = set()
        for line in (output.stdout + "\n" + output.stderr).splitlines():
            token = line.strip()
            if token in DISPLAY_BACKENDS or token == "none":
                available.add(token)
    except OSError:
        return None
    for backend in DISPLAY_BACKENDS:
        if backend in available:
            if backend == "cocoa":
                return "cocoa,left-command-key=on"
            return backend
    return None


def enable_utf8_console():
    """Make the guest's UTF-8 terminal output render correctly in cmd.exe.

    Returns the previous (output, input) code pages for restore, or None.
    """
    if sys.platform != "win32":
        return None
    try:
        import ctypes

        kernel32 = ctypes.windll.kernel32
        old_output = kernel32.GetConsoleOutputCP()
        old_input = kernel32.GetConsoleCP()
        if old_output:
            kernel32.SetConsoleOutputCP(65001)
        if old_input:
            kernel32.SetConsoleCP(65001)
        return old_output, old_input
    except Exception:
        return None


def restore_console_codepages(saved):
    if sys.platform != "win32" or saved is None:
        return
    try:
        import ctypes

        kernel32 = ctypes.windll.kernel32
        old_output, old_input = saved
        if old_output:
            kernel32.SetConsoleOutputCP(old_output)
        if old_input:
            kernel32.SetConsoleCP(old_input)
    except Exception:
        pass


def main():
    if len(sys.argv) < 2:
        print("usage: run-qemu.py <kernel> [extra cargo args...]", file=sys.stderr)
        return 2
    kernel = sys.argv[1]
    extra = sys.argv[2:]

    if not IMAGE.exists():
        IMAGE.parent.mkdir(parents=True, exist_ok=True)
        with open(IMAGE, "wb") as handle:
            handle.truncate(8 * 1024 * 1024)

    display = choose_display()
    device_args = []
    if display:
        width, height = 1280, 800
        detected = detect_screen_resolution()
        if detected and detected[0] >= 640 and detected[1] >= 400:
            width, height = detected
        device_args = [
            "-display",
            display,
            "-device",
            f"virtio-gpu-device,xres={width},yres={height}",
            "-device",
            "virtio-keyboard-device",
        ]
    else:
        print(
            "No window: playing in the terminal (Ctrl-A X stops QEMU).",
            file=sys.stderr,
        )
        device_args = ["-display", "none"]

    command = [
        "qemu-system-riscv64",
        "-machine",
        "virt",
        "-cpu",
        "rv64",
        "-smp",
        "1",
        "-m",
        "128M",
        "-bios",
        "default",
        "-drive",
        f"if=none,id=drv0,format=raw,file={IMAGE}",
        "-device",
        "virtio-blk-device,drive=drv0",
        "-chardev",
        "stdio,id=char0,mux=on,signal=off",
        "-serial",
        "chardev:char0",
        "-mon",
        "chardev=char0,mode=readline",
        "-kernel",
        kernel,
        *device_args,
        *extra,
    ]
    saved_codepages = enable_utf8_console() if display is None else None
    try:
        return subprocess.call(command)
    except FileNotFoundError:
        print(
            "qemu-system-riscv64 was not found on PATH; install QEMU first.",
            file=sys.stderr,
        )
        return 127
    finally:
        restore_console_codepages(saved_codepages)


if __name__ == "__main__":
    raise SystemExit(main())
