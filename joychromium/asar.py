"""Minimal Electron asar reader/writer (no dependencies).

  python asar.py list    <app.asar>
  python asar.py extract <app.asar> <out_dir>
  python asar.py pack    <src_dir> <app.asar> [--unpacked-from <original.asar>]

Format: UInt32 4 | UInt32 header_size+4 | UInt32 header_size | UInt32 json_len | json | pad,
then file contents concatenated in header order (offsets as strings, relative to data start).
Files marked "unpacked" live in app.asar.unpacked and are kept as entries without data.
"""
import hashlib
import json
import os
import struct
import sys


def read_header(path):
    with open(path, 'rb') as f:
        _, header_size = struct.unpack('<II', f.read(8))
        _, json_len = struct.unpack('<II', f.read(8))
        header = json.loads(f.read(json_len).decode('utf-8'))
    return header, 8 + header_size


def walk(node, prefix=''):
    for name, child in node.get('files', {}).items():
        path = f'{prefix}/{name}' if prefix else name
        if 'files' in child:
            yield path, child, True
            yield from walk(child, path)
        else:
            yield path, child, False


def extract(asar, out):
    header, base = read_header(asar)
    with open(asar, 'rb') as f:
        for path, node, is_dir in walk(header):
            target = os.path.join(out, *path.split('/'))
            if is_dir:
                os.makedirs(target, exist_ok=True)
                continue
            if node.get('unpacked') or 'link' in node:
                continue
            os.makedirs(os.path.dirname(target), exist_ok=True)
            f.seek(base + int(node['offset']))
            with open(target, 'wb') as o:
                o.write(f.read(node['size']))


def pack(src, asar, original=None):
    unpacked = set()
    if original:
        header, _ = read_header(original)
        unpacked = {p for p, n, d in walk(header) if not d and n.get('unpacked')}
    blobs = []
    offset = 0

    def build(directory, rel):
        nonlocal offset
        node = {'files': {}}
        for name in sorted(os.listdir(directory), key=lambda s: s):
            if not rel and name == '.git':
                continue
            full = os.path.join(directory, name)
            path = f'{rel}/{name}' if rel else name
            if os.path.isdir(full):
                node['files'][name] = build(full, path)
                continue
            data = open(full, 'rb').read()
            entry = {'size': len(data)}
            if path in unpacked:
                entry['unpacked'] = True
            else:
                entry['offset'] = str(offset)
                offset += len(data)
                blobs.append(data)
            block = 4 * 1024 * 1024
            entry['integrity'] = {
                'algorithm': 'SHA256',
                'hash': hashlib.sha256(data).hexdigest(),
                'blockSize': block,
                'blocks': [hashlib.sha256(data[i:i + block]).hexdigest() for i in range(0, max(len(data), 1), block)],
            }
            node['files'][name] = entry
        return node

    header = build(src, '')
    js = json.dumps(header, separators=(',', ':'), ensure_ascii=False).encode('utf-8')
    pad = (4 - len(js) % 4) % 4
    pickle = struct.pack('<I', len(js)) + js + b'\0' * pad
    header_pickle = struct.pack('<I', len(pickle)) + pickle
    with open(asar, 'wb') as f:
        f.write(struct.pack('<II', 4, len(header_pickle)))
        f.write(header_pickle)
        for b in blobs:
            f.write(b)
    # what Electron's integrity check hashes: the header JSON string
    print('header sha256', hashlib.sha256(js).hexdigest())


if __name__ == '__main__':
    cmd = sys.argv[1]
    if cmd == 'list':
        h, _ = read_header(sys.argv[2])
        for p, n, d in walk(h):
            if not d:
                print(n.get('size'), p, 'UNPACKED' if n.get('unpacked') else '')
    elif cmd == 'extract':
        extract(sys.argv[2], sys.argv[3])
    elif cmd == 'pack':
        orig = sys.argv[sys.argv.index('--unpacked-from') + 1] if '--unpacked-from' in sys.argv else None
        pack(sys.argv[2], sys.argv[3], orig)
