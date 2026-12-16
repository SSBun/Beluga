"""macOS 隔离基准。参数为包含 Beluga 和 beluga-term 的构建目录。"""
import argparse
import fcntl
import hashlib
import json
import math
import os
from pathlib import Path
import pty
import re
import select
import socket
import sqlite3
import struct
import subprocess
import tempfile
import termios
import time


def stats(samples):
    ordered = sorted(samples)
    return {f'p{p}': round(ordered[math.ceil(p * len(samples) / 100) - 1], 3)
            for p in (50, 95, 99, 100)}


def prompt(fd, command=None):
    if command:
        os.write(fd, command.encode())
        time.sleep(.06)  # 让 PTY 在按回车前记录完整输入
    start = time.perf_counter()
    if command:
        os.write(fd, b'\r')
    raw = b''
    while b'\x1b[?2004h' not in raw:
        if not select.select([fd], [], [], 4)[0] or time.perf_counter() - start > 6:
            raise TimeoutError(repr(raw[-200:]))
        raw += os.read(fd, 16384)
    return (time.perf_counter() - start) * 1000, raw


def request(data, session, started):
    start = time.perf_counter()
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(3)
        client.connect(str(data / 'broker.sock'))
        client.sendall(json.dumps(dict(kind='prediction', sessionId=session, started=started)).encode() + b'\n')
        reply = json.loads(client.makefile('rb').readline())
    return (time.perf_counter() - start) * 1000, reply['command']


def quality(db, data, session, started, home):
    # 每组使用不同的命令名，留出目标没有后继行。反例故意与主趋势相反。
    feedback = any(r[1] == 'prediction_feedback' for r in db.execute('pragma table_info(history)'))
    results = {}
    db.execute('DELETE FROM history')
    for case in ['stable', 'project', 'exit', 'two', 'three', 'age', 'feedback', 'balanced_feedback', 'ambiguous', 'cold', 'counter']:
        hits = shown = 0
        for trial in range(10):
            key = f'{case}-{trial}'
            expected = 'echo left' if trial % 2 else 'echo right'
            other = 'echo right' if trial % 2 else 'echo left'
            for i in range(2 if case == 'cold' else 20):
                alternate = i % 2 == 0
                if case == 'feedback': alternate = i % 5 < 2
                if case == 'counter': alternate = True
                if case == 'stable': alternate = False
                past = f'{key}-{i}'
                cwd = str(home / ('B' if case == 'project' and alternate else 'A'))
                code = int(case == 'exit' and alternate)
                age = 120 if case == 'age' and alternate else 0
                commands = ['other' if case == 'three' and alternate else 'init',
                            'switch' if case == 'two' and alternate else 'prepare', key,
                            other if alternate else expected]
                for n, cmd in enumerate(commands):
                    db.execute('INSERT INTO history(command,session_id,cwd,start_time,exit_code,execution_start,prediction_prev) VALUES(?,?,?,unixepoch()-?, ?,?,?)',
                               (cmd, past, cwd, age*86400, code, str(n), str(n-1)))
                if feedback and case in ('feedback', 'balanced_feedback') and not alternate:
                    db.execute('UPDATE history SET prediction_feedback=1 WHERE rowid=last_insert_rowid()')
            for n, cmd in enumerate(['init','prepare']):
                db.execute('INSERT INTO history(command,session_id,cwd,start_time,exit_code,execution_start,prediction_prev) VALUES(?,?,?,unixepoch(),0,?,?)',(cmd,session,str(home/'A'),f'p{n}',f'p{n-1}'))
            db.execute('INSERT INTO history(command,session_id,cwd,start_time,exit_code,execution_start,prediction_prev) VALUES(?,?,?,unixepoch(),0,?,?)',(key,session,str(home/'A'),started,'p1'))
            db.commit()
            _, answer = request(data, session, started)
            shown += answer is not None
            hits += answer == expected
            db.execute('DELETE FROM history WHERE session_id=?',(session,))
        results[case] = [hits, shown, 10]
    return results


def run(bin_dir, home, sizes, palette=False):
    data = home / 'Library/Application Support/Beluga'
    data.mkdir(parents=True)
    for project in ['A','B']:
        (home / project / '.git').mkdir(parents=True)
    (home / '.zshrc').write_text("bindkey -e\nPS1='> '\n")
    if palette:
        from palette_benchmark import prepare, measure
        prepare(home, data)
    env = dict(HOME=str(home), TERM='xterm-256color', LANG='en_US.UTF-8', PATH='/bin:/usr/bin')
    app = subprocess.Popen([bin_dir/'Beluga'], env=env, stdout=subprocess.DEVNULL)
    try:
        for _ in range(100):
            if app.poll() is not None or (data/'broker.sock').exists(): break
            time.sleep(.1)
        if app.poll() is not None or not (data/'broker.sock').exists():
            raise RuntimeError('隔离 broker 未启动')
        db = sqlite3.connect(data/'history.sqlite')
        pid, fd = pty.fork()
        if not pid:
            os.chdir(home/'A')
            fcntl.ioctl(0,termios.TIOCSWINSZ,struct.pack('HHHH',26,100,0,0))
            os.execve(bin_dir/'beluga-term',['beluga-term'],env)
        try:
            _, raw = prompt(fd)
            sid = re.search(rb'NewCmd=([a-f0-9-]+)',raw)[1].decode()
            if palette:
                return measure(db, data, sid, fd, sizes, prompt, stats)
            def latest(): return (data/'sessions'/sid/'history-start').read_text()
            for size in sizes:
                db.execute('DELETE FROM history')
                db.execute('''WITH RECURSIVE rows(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM rows WHERE i<?)
                    INSERT INTO history(command,session_id,cwd,start_time,exit_code,execution_start,prediction_prev)
                    SELECT CASE i%10 WHEN 1 THEN 'echo alpha' WHEN 2 THEN 'echo bravo' ELSE 'echo noise '||(i%503) END,
                    'seed',?,unixepoch()-i%604800,0,CAST(i AS TEXT),CAST(i-1 AS TEXT) FROM rows''',(size,str(home/'A')))
                db.commit()
                prompts = []
                for i in range(34):
                    elapsed, raw = prompt(fd,'echo alpha')
                    if i >= 4: prompts.append(elapsed)
                    if i != 33: prompt(fd,'echo bravo')
                start = latest()
                samples = [request(data,sid,start) for _ in range(210)]
                if any(cmd != 'echo bravo' for _, cmd in samples): raise RuntimeError('缺少预期预测')
                # 大量相同的会话末尾命令，没有任何有效后继。
                db.execute("UPDATE history SET prediction_prev=NULL WHERE command='echo bravo'")
                db.commit()
                misses = [request(data,sid,start) for _ in range(21)]
                if any(cmd is not None for _, cmd in misses): raise RuntimeError('断开的序列仍然生成预测')
                print(json.dumps(dict(rows=size,broker_ms=stats([v for v,_ in samples[10:]]),prompt_ms=stats(prompts),missing_ms=stats([v for v,_ in misses[1:]]))),flush=True)
            print(json.dumps(quality(db,data,sid,latest(),home)),flush=True)
        finally:
            os.close(fd)
            db.close()
    finally:
        app.terminate()
        app.wait(timeout=6)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('bin_dir', type=Path)
    parser.add_argument('--sizes', type=int, nargs='+', default=[10000,100000,1000000])
    parser.add_argument('--palette', action='store_true')
    args = parser.parse_args()
    print(json.dumps({p:hashlib.sha256((args.bin_dir/p).read_bytes()).hexdigest() for p in ('Beluga','beluga-term')}),flush=True)
    with tempfile.TemporaryDirectory(dir='/tmp') as folder:
        run(args.bin_dir.resolve(),Path(folder),args.sizes,args.palette)
