"""Run a command in a terminal of its own and talk to it: what `claude mcp login --no-browser` needs.

Claude Code signs in to an MCP server only in an interactive terminal: it prints the authorization
URL and waits for the person to paste back the address their browser was sent to (the SSH flow
of its docs). A test has no person and no terminal, so it gives the command one: a POSIX
pseudo-terminal (`os.openpty`), or on Windows a pseudo console (ConPTY, `CreatePseudoConsole`,
Windows 10 1809 and later) through ctypes. Nothing is opened in a browser and no window is shown.

    with Terminal([claude, "mcp", "login", name, "--no-browser"], env) as term:
        url = term.wait_for(regex)      # the authorization URL it printed
        term.send(redirect + "\\r")     # the address the browser was sent to
        term.wait(60)                   # its exit status

`text()` is everything printed so far with terminal escapes removed.
"""

import os
import re
import subprocess
import sys
import threading
import time

ESCAPES = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[()][0-9A-Za-z]|\x1b[=>78]")


class Terminal:
    def __init__(self, argv: list, env: dict, cwd: str | None = None, columns: int = 2000, rows: int = 60):
        self.raw = bytearray()
        self.lock = threading.Lock()
        if sys.platform == "win32":
            self.impl = _ConPty(argv, env, cwd, columns, rows, self._got)
        else:
            self.impl = _Pty(argv, env, cwd, columns, rows, self._got)

    def _got(self, chunk: bytes) -> None:
        with self.lock:
            self.raw.extend(chunk)

    def text(self) -> str:
        with self.lock:
            raw = bytes(self.raw)
        # A terminal moves its cursor rather than printing a newline; keep the words apart.
        plain = ESCAPES.sub(" ", raw.decode("utf-8", errors="replace"))
        return plain.replace("\r", "")

    def wait_for(self, pattern: re.Pattern, seconds: float = 60):
        """The first match of `pattern` in what it printed, once more output follows it (so it is
        whole, not still arriving). Lines are never joined: a program ends the line after a URL,
        and joining it to the next takes that line's first word on (`...%2FWaiting`, which a POSIX
        terminal shows and a Windows pseudo console does not). The terminal is wide enough that
        nothing it is asked for wraps."""
        deadline = time.time() + seconds
        while time.time() < deadline:
            text = self.text()
            found = pattern.search(text)
            if found and found.end() < len(text):
                return found
            if self.impl.poll() is not None:
                break
            time.sleep(0.1)
        return None

    def send(self, text: str) -> None:
        self.impl.write(text.encode())

    def poll(self):
        return self.impl.poll()

    def wait(self, seconds: float):
        deadline = time.time() + seconds
        while time.time() < deadline:
            code = self.impl.poll()
            if code is not None:
                time.sleep(0.2)  # let the last output arrive
                return code
            time.sleep(0.1)
        return None

    def close(self) -> None:
        self.impl.close()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()


class _Pty:
    """POSIX: the command's stdin, stdout and stderr are one pseudo-terminal."""

    def __init__(self, argv, env, cwd, columns, rows, sink):
        import fcntl
        import struct
        import termios
        master, slave = os.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", rows, columns, 0, 0))
        self.master = master
        self.process = subprocess.Popen(argv, stdin=slave, stdout=slave, stderr=slave, env=env, cwd=cwd,
                                        start_new_session=True, close_fds=True)
        os.close(slave)
        threading.Thread(target=self._read, args=(sink,), daemon=True).start()

    def _read(self, sink):
        while True:
            try:
                chunk = os.read(self.master, 65536)
            except OSError:
                return
            if not chunk:
                return
            sink(chunk)

    def write(self, data: bytes) -> None:
        os.write(self.master, data)

    def poll(self):
        return self.process.poll()

    def close(self) -> None:
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait(timeout=10)
        try:
            os.close(self.master)
        except OSError:
            pass


class _ConPty:
    """Windows: a pseudo console (ConPTY) the command is attached to, with pipes on our side."""

    def __init__(self, argv, env, cwd, columns, rows, sink):
        import ctypes
        from ctypes import wintypes as w

        k = ctypes.WinDLL("kernel32", use_last_error=True)
        self.k, self.ctypes, self.w = k, ctypes, w

        class COORD(ctypes.Structure):
            _fields_ = [("X", w.SHORT), ("Y", w.SHORT)]

        class STARTUPINFOW(ctypes.Structure):
            _fields_ = [("cb", w.DWORD), ("lpReserved", w.LPWSTR), ("lpDesktop", w.LPWSTR),
                        ("lpTitle", w.LPWSTR), ("dwX", w.DWORD), ("dwY", w.DWORD),
                        ("dwXSize", w.DWORD), ("dwYSize", w.DWORD), ("dwXCountChars", w.DWORD),
                        ("dwYCountChars", w.DWORD), ("dwFillAttribute", w.DWORD), ("dwFlags", w.DWORD),
                        ("wShowWindow", w.WORD), ("cbReserved2", w.WORD), ("lpReserved2", ctypes.c_void_p),
                        ("hStdInput", w.HANDLE), ("hStdOutput", w.HANDLE), ("hStdError", w.HANDLE)]

        class STARTUPINFOEXW(ctypes.Structure):
            _fields_ = [("StartupInfo", STARTUPINFOW), ("lpAttributeList", ctypes.c_void_p)]

        class PROCESS_INFORMATION(ctypes.Structure):
            _fields_ = [("hProcess", w.HANDLE), ("hThread", w.HANDLE), ("dwProcessId", w.DWORD),
                        ("dwThreadId", w.DWORD)]

        def check(ok, what):
            if not ok:
                raise OSError(ctypes.get_last_error(), what)

        k.CreatePipe.argtypes = [ctypes.POINTER(w.HANDLE), ctypes.POINTER(w.HANDLE), ctypes.c_void_p, w.DWORD]
        k.CreatePseudoConsole.argtypes = [COORD, w.HANDLE, w.HANDLE, w.DWORD, ctypes.POINTER(w.HANDLE)]
        k.CreatePseudoConsole.restype = ctypes.c_long
        k.ClosePseudoConsole.argtypes = [w.HANDLE]
        k.InitializeProcThreadAttributeList.argtypes = [ctypes.c_void_p, w.DWORD, w.DWORD,
                                                        ctypes.POINTER(ctypes.c_size_t)]
        k.UpdateProcThreadAttribute.argtypes = [ctypes.c_void_p, w.DWORD, ctypes.c_size_t, ctypes.c_void_p,
                                                ctypes.c_size_t, ctypes.c_void_p, ctypes.c_void_p]
        k.CreateProcessW.argtypes = [w.LPCWSTR, w.LPWSTR, ctypes.c_void_p, ctypes.c_void_p, w.BOOL, w.DWORD,
                                     ctypes.c_void_p, w.LPCWSTR, ctypes.c_void_p,
                                     ctypes.POINTER(PROCESS_INFORMATION)]
        k.ReadFile.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD, ctypes.POINTER(w.DWORD), ctypes.c_void_p]
        k.WriteFile.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD, ctypes.POINTER(w.DWORD), ctypes.c_void_p]
        k.GetExitCodeProcess.argtypes = [w.HANDLE, ctypes.POINTER(w.DWORD)]
        k.TerminateProcess.argtypes = [w.HANDLE, w.UINT]
        k.CloseHandle.argtypes = [w.HANDLE]

        pty_in, self.to_child = w.HANDLE(), w.HANDLE()
        self.from_child, pty_out = w.HANDLE(), w.HANDLE()
        check(k.CreatePipe(ctypes.byref(pty_in), ctypes.byref(self.to_child), None, 0), "CreatePipe in")
        check(k.CreatePipe(ctypes.byref(self.from_child), ctypes.byref(pty_out), None, 0), "CreatePipe out")
        self.hpc = w.HANDLE()
        result = k.CreatePseudoConsole(COORD(columns, rows), pty_in, pty_out, 0, ctypes.byref(self.hpc))
        if result != 0:
            raise OSError(result, "CreatePseudoConsole")
        size = ctypes.c_size_t(0)
        k.InitializeProcThreadAttributeList(None, 1, 0, ctypes.byref(size))
        self.attributes = ctypes.create_string_buffer(size.value)
        check(k.InitializeProcThreadAttributeList(self.attributes, 1, 0, ctypes.byref(size)), "attribute list")
        proc_thread_attribute_pseudoconsole = 0x00020016
        check(k.UpdateProcThreadAttribute(self.attributes, 0, proc_thread_attribute_pseudoconsole, self.hpc,
                                          ctypes.sizeof(w.HANDLE), None, None), "pseudoconsole attribute")
        info = STARTUPINFOEXW()
        info.StartupInfo.cb = ctypes.sizeof(STARTUPINFOEXW)
        # Our own standard handles are pipes; with none named, the child uses the pseudo console.
        info.StartupInfo.dwFlags = 0x00000100  # STARTF_USESTDHANDLES
        info.lpAttributeList = ctypes.cast(self.attributes, ctypes.c_void_p)
        block = "".join(f"{key}={value}\0" for key, value in env.items()) + "\0"
        environment = ctypes.create_unicode_buffer(block, len(block))
        self.pi = PROCESS_INFORMATION()
        command = ctypes.create_unicode_buffer(subprocess.list2cmdline(argv))
        extended_startupinfo_present, create_unicode_environment = 0x00080000, 0x00000400
        check(k.CreateProcessW(None, command, None, None, False,
                               extended_startupinfo_present | create_unicode_environment,
                               environment, cwd, ctypes.byref(info), ctypes.byref(self.pi)), "CreateProcessW")
        # The pseudo console holds its own copies of its ends of the pipes.
        k.CloseHandle(pty_in)
        k.CloseHandle(pty_out)
        self.closed = False
        threading.Thread(target=self._read, args=(sink,), daemon=True).start()

    def _read(self, sink):
        ctypes, w = self.ctypes, self.w
        buffer = ctypes.create_string_buffer(65536)
        read = w.DWORD()
        while True:
            if not self.k.ReadFile(self.from_child, buffer, 65536, ctypes.byref(read), None) or not read.value:
                return
            sink(buffer.raw[:read.value])

    def write(self, data: bytes) -> None:
        written = self.w.DWORD()
        self.k.WriteFile(self.to_child, data, len(data), self.ctypes.byref(written), None)

    def poll(self):
        code = self.w.DWORD()
        self.k.GetExitCodeProcess(self.pi.hProcess, self.ctypes.byref(code))
        return None if code.value == 259 else code.value  # STILL_ACTIVE

    def close(self) -> None:
        if self.closed:
            return
        self.closed = True
        if self.poll() is None:
            self.k.TerminateProcess(self.pi.hProcess, 1)
        # Closing the pseudo console ends the reader; then our ends of the pipes.
        self.k.ClosePseudoConsole(self.hpc)
        for handle in (self.to_child, self.from_child, self.pi.hProcess, self.pi.hThread):
            self.k.CloseHandle(handle)
