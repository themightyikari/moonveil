"""Prepare the explicit Cove installer payload on Windows. Python 3.10+."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from urllib.request import urlopen
import zipfile

DXC_URL = ("https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.dxc/1.9.2602.17/"
           "microsoft.direct3d.dxc.1.9.2602.17.nupkg")
DXC_SIZE = 48_843_230
DXC_SHA256 = "95703ca504f1c42b8fc3f0d1c4a7fed56bae16299cf253d432bc90c24a86ae9a"
DXC_FILES = {
    "build/native/bin/x64/dxcompiler.dll": "b86a738ece4c05dbe2d9bbb29668a2ccb28a0740773c9b027cdc61e8d07b4d75",
    "build/native/bin/x64/dxil.dll": "058f2f52a680c38b223a5615b7df969def21f77e577562e5099d971dede992de",
    "LICENSE-LLVM.txt": "729615317e28dd03907e46f0fc3b5e88f7853cee61d1a1471d2749335516b46f",
    "LICENSE-MS.txt": "734f72f239fe7b07b4c7203f294c1a7ce27095687278bab7e56d630d7c672963",
}


def stage_compiler(archive: Path | None, dest: Path) -> None:
    # Verify the package before parsing it. Never unpack arbitrary archive paths.
    try:
        with archive.open("rb") if archive else urlopen(DXC_URL, timeout=120) as source:
            package = source.read(DXC_SIZE + 1)
    except OSError as error:
        sys.exit(f"Cannot read the DXC package. Use --dxc-archive with {DXC_URL}. {error}")
    if len(package) != DXC_SIZE or hashlib.sha256(package).hexdigest() != DXC_SHA256:
        sys.exit("Unexpected Microsoft.Direct3D.DXC package. Check version and SHA-256.")
    with zipfile.ZipFile(io.BytesIO(package)) as z:
        files = {}
        for member, digest in DXC_FILES.items():
            data = z.read(member)
            if hashlib.sha256(data).hexdigest() != digest:
                sys.exit("Unexpected DXC file in " + member)
            files[Path(member).name] = data
    dest.mkdir(parents=True, exist_ok=True)
    for name, data in files.items():
        (dest / name).write_bytes(data)


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("license_source", type=Path)
parser.add_argument("stage", type=Path)
parser.add_argument("--dxc-archive", type=Path, help="Local Microsoft.Direct3D.DXC 1.9.2602.17 .nupkg")
parser.add_argument("--offline", action="store_true", help="Require a local DXC package")
args = parser.parse_args()
if args.offline and not args.dxc_archive:
    parser.error("--offline requires --dxc-archive")
root = Path(__file__).resolve().parents[2]
src = root / "cove"
binary, sdk, stage = args.binary.resolve(), args.license_source.resolve(), args.stage.resolve()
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

stage_compiler(args.dxc_archive, stage / "compiler")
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
