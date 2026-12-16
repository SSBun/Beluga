"""由 benchmark-prediction.py --palette 在临时 HOME 内调用。"""
import json
import os
import select
import socket
import time


def prepare(home, data):
    (data / 'history-options.json').write_text(json.dumps(dict(
        record=True, smart=True, predict=True, exclude='avoid', days=0, shortcut='R')))
    (home / 'A/package.json').write_text('{"scripts":{"demo-build":"echo demo"}}')
    (data / 'snippets.json').write_text(json.dumps([dict(
        id='fixture', name='Greeting', trigger='greet', enabled=True,
        template='echo ${1:hello} ${0}', project=None)]))
    child = dict(name='show', description='View options', commands=[], flags=[])
    parent = dict(name='config', description='Configure', commands=[child], flags=[])
    (data / 'cli-help.json').write_text(json.dumps({
        'demo-cli': dict(path='/tmp/demo-cli', commands=[parent], flags=[])}))
    with (home / '.zshrc').open('a') as rc:
        rc.write('function observe() { print -r -- "$BUFFER|$CURSOR|$KEYMAP" > "$HOME/result" }\nzle -N observe\nbindkey "^Xv" observe\n')


def measure(db, data, sid, fd, sizes, prompt, stats):
    marker = data / 'sessions' / sid / 'history-active'
    result = data.parents[2] / 'result'

    def wait_for(token):
        end = time.monotonic() + 4
        raw = b''
        while token not in raw:
            if time.monotonic() >= end:
                raise TimeoutError(repr(raw[-500:]))
            if select.select([fd], [], [], .1)[0]:
                raw += os.read(fd, 16384)
        return raw

    def inspect(expected):
        result.unlink(missing_ok=True)
        time.sleep(.15)
        os.write(fd, b'\x18v')
        for _ in range(100):
            if result.exists() and result.stat().st_size:
                break
            time.sleep(.02)
        value = result.read_text().rstrip('\n')
        if value != expected:
            raise RuntimeError((expected, value))
        return value

    def open_panel():
        os.write(fd, b'\x07')
        return wait_for(b'Esc Cancel')

    def query(text):
        start = time.perf_counter()
        with socket.socket(socket.AF_UNIX) as client:
            client.settimeout(3)
            client.connect(str(data / 'broker.sock'))
            msg = dict(kind='historySearch', sessionId=sid, nonce=marker.read_text(),
                       palette=True, action='search', language='en', query=text, scope=0)
            client.sendall(json.dumps(msg).encode() + b'\n')
            items = json.loads(client.makefile('rb').readline())['items']
        return (time.perf_counter() - start) * 1000, items

    prompt(fd, 'cd ~/A')
    for size in sizes:
        db.execute('DELETE FROM history')
        db.execute('''WITH RECURSIVE rows(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM rows WHERE i<?)
            INSERT INTO history(command,session_id,start_time,exit_code,favorite)
            SELECT 'echo record-'||i,'fixture',unixepoch(),0,i=1 FROM rows''', (size,))
        db.execute("INSERT INTO history(command,session_id,start_time,exit_code) VALUES('echo avoid','fixture',unixepoch(),0)")
        db.commit()
        for cmd in ['echo alpha', 'echo bravo'] * 4 + ['echo alpha']:
            prompt(fd, cmd)
        os.write(fd, b'draft\x02')
        time.sleep(.1)
        open_panel()
        sources = sorted({item['source'] for item in query('')[1]})
        if sources != list(range(1, 7)):
            raise RuntimeError((sources, db.execute('SELECT cwd FROM history ORDER BY rowid DESC LIMIT 2').fetchall(), query('')[1][:3]))
        if query('avoid')[1]:
            raise RuntimeError('排除规则失效')
        favorite = query('record-1')[1][0]
        if favorite['source'] != 2 or favorite['command'] != 'echo record-1':
            raise RuntimeError(favorite)
        timings = {}
        for text in ['', 'ercd', 'zzzzzz']:
            samples = []
            for i in range(55):
                ms, items = query(text)
                if bool(items) != (text != 'zzzzzz'):
                    raise RuntimeError((text, items))
                if i >= 5:
                    samples.append(ms)
            timings[text or 'empty'] = stats(samples)
        os.write(fd, b'\x1b')
        wait_for(b'\x1b[?1049l')
        print(json.dumps(dict(rows=size, sources=sources, broker_ms=timings,
                              cancel=inspect('draft|4|main'))), flush=True)
        os.write(fd, b'\x05\x15')
        time.sleep(.1)
    open_panel()
    os.write(fd, b'\x1bOQ')
    wait_for(b'F2  Prediction')
    os.write(fd, b'\r')
    wait_for(b'\x1b[?1049l')
    print(json.dumps(dict(prediction=inspect('echo bravo|10|main'))), flush=True)
    os.write(fd, b'\x15')
    time.sleep(.1)
    for text, expected in [('dmobld', 'npm run demo-build|18|main'),
                           ('cfgsh', 'demo-cli config show|20|main'),
                           ('greet', 'echo hello |5|beluga-fields')]:
        open_panel()
        os.write(fd, text.encode() + b'\r')
        wait_for(b'\x1b[?1049l')
        time.sleep(.1)
        print(json.dumps(dict(query=text, insertion=inspect(expected))), flush=True)
        if text == 'greet':
            os.write(fd, b'world\t')
            print(json.dumps(dict(tab=inspect('echo world |11|main'))), flush=True)
        os.write(fd, b'\x05\x15')
        time.sleep(.1)
    os.write(fd, b'\x12')
    wait_for(b'BELUGA   /   History')
    os.write(fd, b'\x1b')
    wait_for(b'\x1b[?1049l')
    print(json.dumps(dict(history_cancel=inspect('|0|main'))), flush=True)
