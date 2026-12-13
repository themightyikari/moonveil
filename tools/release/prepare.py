"""Prepare public Windows setup inputs from a release build. Python 3.10+."""
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import zipfile

root = Path(__file__).resolve().parents[2]
binary, sdk, out = [Path(p).resolve() for p in sys.argv[1:]]
out.mkdir(parents=True, exist_ok=True)
image = binary.read_bytes()
assert image[:2] == b'MZ' and image[struct.unpack_from('<I', image, 60)[0]:][:6] == b'PE\0\0\x64\x86'
for folder in (root, Path.home()):
    for pattern in (str(folder), folder.as_posix(), str(folder).replace('\\', '\\\\')):
        for encoding in ('utf8', 'utf-16-le'):
            if pattern.lower().encode(encoding) in image.lower():
                sys.exit("Rebuild with remapped compiler paths.")
(out / 'Moonveil.exe').write_bytes(image)

# Use the app's own icon renderer. The ICO directory points to original PNGs.
icons = []
for size in [64, 128, 256]:
    png = out / 'icon.png'
    subprocess.run([binary, '--size', f'{size}x{size}', '--icon', png], check=True, cwd=out)
    icons.append(png.read_bytes())
    assert struct.unpack_from('>II', icons[-1], 16) == (size, size)
offset = 6 + 16 * len(icons)
with (out / 'Moonveil.ico').open('wb') as f:
    f.write(struct.pack('<HHH', 0, 1, len(icons)))
    for data in icons:
        n = data[19]
        f.write(struct.pack('<BBBBHHII', n, n, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    f.write(b''.join(icons))

# Only license texts are compiled into the optional helper.
digest = '32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b'
with sdk.open('rb') as stream:
    sha = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024*1024), b''):
        sha.update(chunk)
    if sha.hexdigest() != digest:
        sys.exit("Incorrect official Streamline v2.14.16 archive.")
    with zipfile.ZipFile(stream) as z:
        (out / 'rtx.txt').write_bytes(z.read('bin/x64/nvngx_dlss.license.txt'))
        (out / 'streamline.txt').write_bytes(z.read('license.txt'))

compiler = Path(os.environ['WINDIR']) / 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
subprocess.run([compiler, '/nologo', '/target:winexe', '/platform:x64', '/optimize+', '/codepage:65001',
                '/win32icon:Moonveil.ico', '/r:System.IO.Compression.dll',
                '/r:System.IO.Compression.FileSystem.dll', '/resource:rtx.txt,rtx',
                '/resource:streamline.txt,streamline', '/out:Moonveil-DLSS-Setup.exe',
                root / 'tools/release/DlssSetup.cs'], cwd=out, check=True)
metadata = json.loads(subprocess.check_output(['cargo','metadata','--locked','--offline',
    '--format-version','1','--filter-platform','x86_64-pc-windows-msvc'],cwd=root))
with (out / 'Dependencies.txt').open('w', encoding='utf8') as notices:
    for package in metadata['packages']:
        path = Path(package['manifest_path']).parent
        if path == root:
            continue
        print('\n' + '='*70, package['name'], package['version'], package['license'],
              package['repository'] or '', sep='\n', file=notices)
        for doc in sorted(path.iterdir()):
            if doc.is_file() and doc.name.lower().startswith(('license','licence','notice','copying','unlicense')):
                print(doc.name, doc.read_text(encoding='utf8', errors='replace'), sep='\n', file=notices)
