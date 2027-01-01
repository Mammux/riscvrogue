// Browser frontend for rvemu-web.wasm.
//
// The terminal and fit addon are xterm.js, the same stack used by rvemu.app.
// The game's UART output is UTF-8, so bytes go straight to xterm.write().
(function () {
    "use strict";

    var DISK_SIZE = 256 * 1024;
    var DISK_KEY = "riscvrogue-rvemu-disk-v1";
    var STEP_INSTRUCTIONS = 100000;
    var TERM_FONT = '"SFMono-Regular", Menlo, Consolas, "DejaVu Sans Mono", monospace';

    var terminalHost = document.getElementById("terminal");
    var statusEl = document.getElementById("status");
    var term = new Terminal({
        cols: 80,
        rows: 40,
        cursorBlink: true,
        convertEol: false,
        fontFamily: TERM_FONT,
        fontSize: 16,
        scrollback: 0,
        theme: {
            background: "#141418",
            foreground: "#e8e8e8",
            cursor: "#c8d0dd",
            selection: "#3d4a5c",
            black: "#000000",
            red: "#cc4444",
            green: "#55bb55",
            yellow: "#cc9955",
            blue: "#5588dd",
            magenta: "#bb66cc",
            cyan: "#44bbbb",
            white: "#dddddd",
            brightBlack: "#666666",
            brightRed: "#ff6666",
            brightGreen: "#66ff66",
            brightYellow: "#ffff66",
            brightBlue: "#6699ff",
            brightMagenta: "#dd88ff",
            brightCyan: "#66ffff",
            brightWhite: "#ffffff"
        }
    });
    var fitAddon = new FitAddon.FitAddon();
    term.loadAddon(fitAddon);
    term.open(terminalHost);

    var inputQueue = [];
    var pendingOutput = [];
    var renderPending = false;
    var lastDisk = new Uint8Array(DISK_SIZE);
    var wasm = null;
    var encoder = typeof TextEncoder !== "undefined" ? new TextEncoder() : null;

    function setStatus(text, isError) {
        statusEl.textContent = text;
        statusEl.className = isError ? "status error" : "status";
    }

    function fitTerminal() {
        var availWidth = Math.max(160, terminalHost.clientWidth - 16);
        var availHeight = Math.max(120, terminalHost.clientHeight - 16);
        var probe = document.createElement("canvas").getContext("2d");
        probe.font = "100px " + TERM_FONT;
        var charRatio = probe.measureText("M").width / 100;
        if (!(charRatio > 0)) charRatio = 0.6;
        var fontSize = Math.floor(Math.min(
            availWidth / (80 * charRatio),
            availHeight / (40 * 1.2)
        ));
        fontSize = Math.max(4, fontSize);

        // Fit the xterm.js grid to the viewport, shrinking the font a little
        // if rounding leaves fewer than the game's 80x40 cells visible.
        for (var attempt = 0; attempt < 8; attempt++) {
            term.setOption("fontSize", fontSize);
            fitAddon.fit();
            if (term.cols >= 80 && term.rows >= 40) break;
            fontSize -= 1;
            if (fontSize < 4) break;
        }
        if (term.cols < 80 || term.rows < 40) {
            term.resize(80, 40);
        }
    }

    function flushOutput() {
        if (pendingOutput.length === 0) return;
        term.write(new Uint8Array(pendingOutput));
        pendingOutput.length = 0;
    }

    function scheduleFlush() {
        if (renderPending) return;
        renderPending = true;
        window.requestAnimationFrame(function () {
            renderPending = false;
            flushOutput();
        });
    }

    function encodeInput(data) {
        if (encoder) {
            var encoded = encoder.encode(data);
            for (var i = 0; i < encoded.length; i++) {
                inputQueue.push(encoded[i]);
            }
        } else {
            for (var j = 0; j < data.length; j++) {
                var code = data.charCodeAt(j);
                if (code < 0x80) inputQueue.push(code);
            }
        }
    }

    // xterm.js sends printable keys and ANSI sequences (including arrows and
    // Shift+Arrow); the game's input layer decodes them.
    term.onData(encodeInput);

    // Shift+Numpad produces a plain digit (or nothing with NumLock off) in
    // xterm.js, so translate it to the game's autorun control bytes first.
    var NUMPAD_RUN_BYTES = {
        Numpad7: 0x15,
        Numpad8: 0x13,
        Numpad9: 0x16,
        Numpad4: 0x11,
        Numpad6: 0x12,
        Numpad1: 0x17,
        Numpad2: 0x14,
        Numpad3: 0x18
    };
    term.attachCustomKeyEventHandler(function (event) {
        if (!event.shiftKey || event.ctrlKey || event.altKey || event.metaKey) {
            return true;
        }
        var byte = NUMPAD_RUN_BYTES[event.code];
        if (!byte) {
            return true;
        }
        if (event.type === "keydown") {
            inputQueue.push(byte);
        }
        return false;
    });

    function bytesToBase64(bytes) {
        var chunks = [];
        var chunkSize = 0x8000;
        for (var i = 0; i < bytes.length; i += chunkSize) {
            chunks.push(String.fromCharCode.apply(null, bytes.subarray(i, i + chunkSize)));
        }
        return window.btoa(chunks.join(""));
    }

    function base64ToBytes(text) {
        var binary = window.atob(text);
        var bytes = new Uint8Array(binary.length);
        for (var i = 0; i < binary.length; i++) {
            bytes[i] = binary.charCodeAt(i);
        }
        return bytes;
    }

    function loadDisk() {
        try {
            var stored = window.localStorage.getItem(DISK_KEY);
            if (stored) {
                var bytes = base64ToBytes(stored);
                if (bytes.length === DISK_SIZE) {
                    return bytes;
                }
            }
        } catch (err) {
            // Storage can be disabled (private mode, file:// restrictions).
        }
        return new Uint8Array(DISK_SIZE);
    }

    function currentDisk() {
        if (!wasm) return null;
        var ptr = wasm.rvemu_disk_ptr();
        var len = wasm.rvemu_disk_len();
        if (!ptr || !len) return null;
        return new Uint8Array(wasm.memory.buffer, ptr, len);
    }

    function persistDisk() {
        var disk = currentDisk();
        if (!disk) return;
        var changed = false;
        if (disk.length !== lastDisk.length) {
            changed = true;
        } else {
            for (var i = 0; i < disk.length; i++) {
                if (disk[i] !== lastDisk[i]) {
                    changed = true;
                    break;
                }
            }
        }
        if (!changed) return;
        lastDisk = new Uint8Array(disk);
        try {
            window.localStorage.setItem(DISK_KEY, bytesToBase64(disk));
        } catch (err) {
            // Ignore quota / disabled storage.
        }
    }

    function runLoop() {
        if (!wasm) return;
        var alive = 1;
        try {
            alive = wasm.rvemu_step(STEP_INSTRUCTIONS);
        } catch (err) {
            flushOutput();
            setStatus("emulator error: " + err.message, true);
            return;
        }
        flushOutput();
        if (!alive) {
            persistDisk();
            setStatus("emulator halted");
            return;
        }
        window.setTimeout(runLoop, 0);
    }

    function start(kernel, disk) {
        var kernelPtr = wasm.rvemu_alloc(kernel.length);
        var diskPtr = wasm.rvemu_alloc(disk.length);
        var memory = new Uint8Array(wasm.memory.buffer);
        memory.set(kernel, kernelPtr);
        memory.set(disk, diskPtr);
        wasm.rvemu_init(kernelPtr, kernel.length, diskPtr, disk.length);
        lastDisk = new Uint8Array(disk);

        setStatus("running");
        fitTerminal();
        term.focus();
        window.setInterval(persistDisk, 1000);
        window.addEventListener("pagehide", persistDisk);
        document.addEventListener("visibilitychange", function () {
            if (document.visibilityState === "hidden") persistDisk();
        });
        runLoop();
    }

    function init() {
        var imports = {
            env: {
                rvemu_uart_write: function (byte) {
                    pendingOutput.push(byte & 0xff);
                    scheduleFlush();
                },
                rvemu_uart_read: function () {
                    return inputQueue.length ? inputQueue.shift() : -1;
                }
            }
        };

        Promise.all([
            fetch("rvemu-web.wasm").then(function (response) {
                if (!response.ok) throw new Error("could not load rvemu-web.wasm");
                return response.arrayBuffer();
            }),
            fetch("riscvrogue.bin").then(function (response) {
                if (!response.ok) throw new Error("could not load riscvrogue.bin");
                return response.arrayBuffer();
            })
        ]).then(function (results) {
            var module = new WebAssembly.Module(new Uint8Array(results[0]));
            wasm = new WebAssembly.Instance(module, imports).exports;
            if (!wasm.memory) {
                throw new Error("wasm module did not export memory");
            }
            var disk = loadDisk();
            start(new Uint8Array(results[1]), disk);
        }).catch(function (err) {
            setStatus("error: " + err.message, true);
            term.writeln("Failed to start: " + err.message);
        });
    }

    var resizeTimer = 0;
    window.addEventListener("resize", function () {
        window.clearTimeout(resizeTimer);
        resizeTimer = window.setTimeout(function () {
            fitTerminal();
            term.focus();
        }, 100);
    });
    terminalHost.addEventListener("click", function () {
        term.focus();
    });
    document.getElementById("restart").addEventListener("click", function () {
        window.location.reload();
    });
    document.getElementById("reset").addEventListener("click", function () {
        try {
            window.localStorage.removeItem(DISK_KEY);
        } catch (err) {
            // Ignore.
        }
        window.location.reload();
    });

    init();
})();
