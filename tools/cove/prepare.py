"""Prepare the explicit Cove installer payload on Windows. Python 3.10+."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import zipfile

root = Path(__file__).resolve().parents[2]
src = root / "cove"
binary, sdk, stage = (Path(value).resolve() for value in sys.argv[1:])
stage.mkdir(exist_ok=True, parents=True)
exe = binary.read_bytes()
if exe[:2] != b'MZ' or exe[struct.unpack_from('<I',exe,60)[0]:][:6] != b'PE\0\0\x64\x86':
    sys.exit("Supply the x64 Windows release executable.")
for folder in (Path.home(), root):
    for part in (str(folder), folder.as_posix(), str(folder).replace('\\','\\\\')):
        for fmt in ('utf8', 'utf-16-le'):
            if part.lower().encode(fmt) in exe.lower():
                sys.exit("Found an unremapped build path.")

# These two license texts are the only resources needed from the optional SDK.
# The individual digests also allow an offline rebuild using the source archive.
terms = {
    "rtx.txt": ("bin/x64/nvngx_dlss.license.txt", "3027f23ca5a46dd9cb8183fbd522983a86f64d7daac5982912bf9f214671f294"),
    "streamline.txt": ("license.txt", "7b6f23e7d6f3ad6292f9308d2b42cdc3d82ae4e9b2abb55f230279d83bedd43d")
}
resources = stage.parent / "terms"
resources.mkdir(exist_ok=True)
for name, (member, digest) in terms.items():
    if sdk.is_dir():
        data = (sdk/name).read_bytes()
    else:
        with zipfile.ZipFile(sdk) as z:
            data = z.read(member)
    if hashlib.sha256(data).hexdigest() != digest:
        sys.exit("Unexpected license text in " + name)
    (resources/name).write_bytes(data)

for origin, dest in [(binary, "Moonveil Cove.exe"), (root/"LICENSE", "LICENSE.txt"),
                     (root/"LICENSE-streamline.txt", "LICENSE-streamline.txt"),
                     (root/"THIRD-PARTY.md", "THIRD-PARTY.md"), (src/"Moonveil.ico", "Moonveil.ico"),
                     (src/"Read me.txt", "Read me.txt")]:
    shutil.copyfile(origin,stage/dest)

csc = Path(os.environ['WINDIR']) / 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
subprocess.run([csc, '/nologo', '/target:winexe', '/platform:x64', '/optimize+', '/codepage:65001',
                '/define:COVE', '/win32icon:Moonveil.ico', '/r:System.IO.Compression.dll',
                '/r:System.IO.Compression.FileSystem.dll', '/resource:' + str(resources/'rtx.txt') + ',rtx',
                '/resource:' + str(resources/'streamline.txt') + ',streamline', '/out:Moonveil-Cove-DLSS-Setup.exe',
                root/'tools/release/DlssSetup.cs'], cwd=stage, check=True)

metadata = json.loads(subprocess.check_output(['cargo','metadata','--locked','--offline',
    '--format-version','1','--filter-platform','x86_64-pc-windows-msvc'], cwd=src))
with (stage/'Dependencies.txt').open('w', encoding='utf-8-sig') as notices:
    for package in metadata['packages']:
        path = Path(package['manifest_path']).parent
        if path == src:
            continue
        print('\n' + '='*70, package['name'], package['version'], package['license'],
              package['repository'] or '', sep='\n', file=notices)
        for doc in sorted(path.iterdir()):
            if doc.is_file() and doc.name.lower().startswith(('license','licence','notice','copying','unlicense')):
                print(doc.name, doc.read_text(encoding='utf8', errors='replace'), sep='\n', file=notices)
print("Staged Cove with dependency notices. No NVIDIA binaries included.")
