#!/usr/bin/env python3
"""Refresh or verify the pinned Fig runtime resources. Never run package scripts."""
import argparse
import base64
import hashlib
import io
import json
from pathlib import Path
import re
import tarfile
from urllib.request import urlopen
import zlib

ROOT = Path(__file__).resolve().parents[1]
BUNDLE = ROOT / 'src-tauri' / 'specs'
ICONS = ROOT / 'public' / 'fig-icons'
LICENSE = ROOT / 'public' / 'licenses' / 'fig-autocomplete.txt'
PIN = BUNDLE / 'source.json'


def validate(index, names):
    versioned = set(index['diffVersionedCompletions'])
    commands = set(index['completions'])
    if not commands or not versioned <= commands:
        raise ValueError('Invalid completion index')
    expected = {name + ('/index.js' if name in versioned else '.js') for name in commands}
    if missing := expected - names:
        raise ValueError(f'Missing specs: {sorted(missing)}')
    for name in versioned:
        if not any(path.startswith(name + '/') and path != name + '/index.js' for path in names):
            raise ValueError(f'Missing versions: {name}')
    print(f'{len(commands)} entries, {len(versioned)} versioned, {len(names)} files')


def verify():
    manifest = json.loads((BUNDLE / 'manifest.json').read_text())
    bundle = (BUNDLE / 'specs.bin').read_bytes()
    cursor = 0
    for name, (offset, length, size, digest) in manifest.items():
        data = zlib.decompress(bundle[offset:offset + length])
        if offset != cursor or len(data) != size or hashlib.sha256(data).hexdigest() != digest:
            raise ValueError(f'Invalid entry: {name}')
        cursor += length
        if name == 'index.json':
            index = json.loads(data)
    if cursor != len(bundle):
        raise ValueError('Unexpected trailing data')
    validate(index, set(manifest))
    assets = json.loads((BUNDLE / 'assets.json').read_text())
    actual = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in [LICENSE, *ICONS.glob('*')]}
    if actual != assets:
        raise ValueError('License or icon mismatch')
    print(f'{len(actual)-1} icons, {len(bundle)} compressed bytes, all SHA-256 digests verified')


def refresh(archive):
    pin = json.loads(PIN.read_text())
    version = pin['version']
    url = f'https://registry.npmjs.org/@withfig/autocomplete/-/autocomplete-{version}.tgz'
    if archive:
        payload = archive.read_bytes()
    else:
        with urlopen(url, timeout=90) as response:
            payload = response.read()
    if 'sha512-' + base64.b64encode(hashlib.sha512(payload).digest()).decode() != pin['integrity']:
        raise ValueError('Archive integrity mismatch')
    manifest, assets = {}, {}
    bundle = bytearray()
    with tarfile.open(fileobj=io.BytesIO(payload), mode='r:gz') as package:
        meta = json.load(package.extractfile('package/package.json'))
        if (meta['name'], meta['version']) != ('@withfig/autocomplete', version):
            raise ValueError('Unexpected package')
        assets[LICENSE] = package.extractfile('package/LICENSE').read()
        for entry in sorted(package, key=lambda m: m.name):
            if not entry.isfile():
                continue
            if re.fullmatch(r'package/icons/[\w-]+\.(png|svg)', entry.name):
                assets[ICONS / Path(entry.name).name] = package.extractfile(entry).read()
                continue
            if not entry.name.startswith('package/build/') or not entry.name.endswith(('.js', '.json')):
                continue
            name = entry.name.removeprefix('package/build/')
            if name in manifest or entry.size > 8_000_000 or any(part in ('', '.', '..') for part in name.split('/')):
                raise ValueError(f'Unexpected entry: {name}')
            data = package.extractfile(entry).read()
            data.decode('utf-8')
            if name == 'index.json':
                index = json.loads(data)
            compressed = zlib.compress(data, 9)
            manifest[name] = [len(bundle), len(compressed), len(data), hashlib.sha256(data).hexdigest()]
            bundle.extend(compressed)
    validate(index, set(manifest))
    if len(assets) < 2 or not assets[LICENSE]:
        raise ValueError('Missing license or icons')
    ICONS.mkdir(parents=True, exist_ok=True)
    for stale in ICONS.glob('*'):
        if stale.is_file() and stale not in assets:
            stale.unlink()
    for path, data in assets.items():
        path.write_bytes(data)
    (BUNDLE / 'specs.bin').write_bytes(bundle)
    for name, values in [('manifest', manifest), ('assets', {p.name: hashlib.sha256(b).hexdigest() for p,b in assets.items()})]:
        lines = [f'  {json.dumps(k)}: {json.dumps(v)}' for k,v in values.items()]
        (BUNDLE / f'{name}.json').write_text('{\n' + ',\n'.join(lines) + '\n}\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--refresh', action='store_true')
    mode.add_argument('--archive', type=Path)
    args = parser.parse_args()
    if args.refresh or args.archive:
        refresh(args.archive)
    verify()
