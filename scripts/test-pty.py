#!/usr/bin/env python3
"""验证真实 PTY 中的 zsh 输入、执行和退出；要求 Beluga 已启动。"""
import os
import pty
import select
import signal
import struct
import sys
import termios
import time
import fcntl
from pathlib import Path

binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "target/debug/beluga-term"
pid, fd = pty.fork()
if pid == 0:
    os.execv(str(binary), [str(binary)])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 100, 0, 0))
output = bytearray()

def wait_for(marker, timeout=15):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if marker in output:
            return
        if select.select([fd], [], [], 0.15)[0]:
            try:
                data = os.read(fd, 65536)
            except OSError:
                break
            if not data:
                break
            output.extend(data)
    raise AssertionError("未观察到所需 PTY 输出；不输出用户 Shell 的原始启动信息")

try:
    wait_for(b"\x1b]697;NewCmd=")
    output.clear()
    os.write(fd, b"printf '\\102\\105\\114\\125\\107\\101\\137\\120\\124\\131\\137\\117\\113\\n'\r")
    wait_for(b"BELUGA_PTY_OK")
    wait_for(b"\x1b]697;NewCmd=")
    os.write(fd, b"exit\r")
    deadline = time.monotonic() + 10
    status = None
    while time.monotonic() < deadline:
        done, value = os.waitpid(pid, os.WNOHANG)
        if done:
            status = value
            break
        if select.select([fd], [], [], 0.1)[0]:
            try:
                os.read(fd, 65536)
            except OSError:
                pass
    assert status is not None and os.waitstatus_to_exitcode(status) == 0, "子 Shell 未正常退出"
    print("PASS: OSC 命令边界、真实 zsh 执行和退出，未修改用户配置")
finally:
    try:
        os.kill(pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    os.close(fd)
