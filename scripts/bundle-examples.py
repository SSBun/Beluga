"""离线校验 TLDR 示例。更新时传入固定版本的 GitHub 源码归档。"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import tarfile
import zlib

REV = '2535a2c6cf1e2fffd19cd03baaa86bc5dbd4db5e'
SHA = '9cd6c323552df2126b2a36b343d0cb59c3da500d47be94560756ed30ffe6875b'
ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'src-tauri' / 'examples-data'
LICENSE = ROOT / 'public/licenses/tldr.md'
PAIR = re.compile(r'^- (.+?)\n\n`([^\n]+)`$', re.M)
CHOICE = re.compile(r'\{\{\[(-[\w-]+=?)(?:\|(-[\w-]+=?))+\]\}\}')
FLAG = re.compile(r'(?<!\S)--?[\w-]+(?==|\s|$|\{\{)')


def encode(value):
    return json.dumps(value, ensure_ascii=False, separators=(',', ':')).encode()


def extract(text):
    for description, command in PAIR.findall(text):
        if any(ord(c) < 32 for c in command):
            continue
        flags = set(FLAG.findall(command))

        def select(match):
            choices = match[0][3:-3].split('|')
            flags.update(s.rstrip('=') for s in choices)
            return choices[0]

        command = CHOICE.sub(select, command)
        yield [description.removesuffix(':'), command, sorted(flags)]


def bundle(archive):
    if hashlib.sha256(archive.read_bytes()).hexdigest() != SHA:
        raise ValueError('归档摘要不匹配')
    prefix = f'tldr-{REV}/'
    pages = {}
    with tarfile.open(archive, 'r:gz') as tar:
        license_text = tar.extractfile(prefix + 'LICENSE.md').read()
        members = tar.getmembers()
        for platform in ('common', 'osx'):
            folder = prefix + f'pages/{platform}/'
            for entry in members:
                if not entry.isfile() or not entry.name.startswith(folder) or not entry.name.endswith('.md'):
                    continue
                rows = list(extract(tar.extractfile(entry).read().decode()))
                if rows:
                    pages[Path(entry.name).stem] = rows
    data = bytearray()
    index = {}
    for name, rows in sorted(pages.items()):
        block = zlib.compress(encode(rows), 9)
        index[name] = [len(data), len(block)]
        data.extend(block)
    BASE.mkdir(exist_ok=True)
    LICENSE.write_bytes(license_text)
    (BASE / 'pages.bin').write_bytes(data)
    (BASE / 'index.json').write_bytes(encode(index))
    (BASE / 'sha256').write_text(hashlib.sha256(data + encode(index) + license_text).hexdigest() + '\n')


def verify():
    data = (BASE / 'pages.bin').read_bytes()
    index = (BASE / 'index.json').read_bytes()
    if hashlib.sha256(data + index + LICENSE.read_bytes()).hexdigest() != (BASE / 'sha256').read_text().strip():
        raise ValueError('资源摘要不匹配')
    pages = json.loads(index)
    count = 0
    for offset, size in pages.values():
        raw = zlib.decompress(data[offset:offset + size])
        if len(raw) > 65536:
            raise ValueError('单页超出读取限制')
        for description, command, flags in json.loads(raw):
            if not description or not command or '\n' in command or not isinstance(flags, list):
                raise ValueError('示例格式无效')
            count += 1
    print(f'{len(pages)} 页，{count} 个示例，{len(data)} 字节')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--archive', type=Path)
    args = parser.parse_args()
    if args.archive:
        bundle(args.archive)
    verify()
