"""Fetch the Linux system libraries the Linux build links against, for building it on Windows
(scripts/build_linux.py; docs/LINUX.md).

    python scripts/linux_sysroot.py

Downloads Ubuntu 20.04's (focal) C library, the GCC runtime pieces the linker needs, ALSA
(sound), libudev (controllers) and the Wayland client (windows) from an Ubuntu mirror, checks each package against the
archive's SHA-256 list, and unpacks them into private/linux-sysroot/root. Nothing of the game
is involved. Ubuntu 20.04's glibc (2.31) is used on purpose: a program linked against it runs
on any Linux with glibc 2.31 or newer (Ubuntu 20.04+, Debian 11+, Fedora 32+, SteamOS 3);
one linked against 2.34 or newer would not start on an older one.

Run it once; it does nothing when the packages are already unpacked (delete the folder to
fetch them again). Packages added to the list since are fetched on the next run.
"""
import hashlib, io, lzma, os, sys, tarfile, urllib.request

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
OUT = os.path.join(ROOT, 'private', 'linux-sysroot')
DEBS = os.path.join(OUT, 'debs')
SYSROOT = os.path.join(OUT, 'root')
MIRROR = 'https://mirrors.edge.kernel.org/ubuntu'
# The updates pocket first (its newer versions win), then the release.
INDEXES = ['dists/focal-updates/main/binary-amd64/Packages.xz', 'dists/focal/main/binary-amd64/Packages.xz']
PACKAGES = [
    'libc6', 'libc6-dev',             # the C library, its start files (Scrt1.o, crti.o, crtn.o) and link scripts
    'libgcc-s1', 'libgcc-9-dev',      # libgcc_s (unwinding), crtbeginS.o / crtendS.o, libgcc.a
    'libasound2', 'libasound2-dev',   # ALSA: sound (cpal)
    'libudev1', 'libudev-dev',        # udev: controllers (gilrs)
    'libwayland-client0', 'libwayland-dev',  # Wayland: the window on a Wayland desktop (winit links it)
]
AGENT = {'User-Agent': 'linux-sysroot-fetch'}


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=120) as r:
        return r.read()


def index():
    """Package name -> (pool path, SHA-256), the first index naming it winning."""
    found = {}
    for rel in INDEXES:
        text = lzma.decompress(get(f'{MIRROR}/{rel}')).decode('utf-8', 'replace')
        for block in text.split('\n\n'):
            fields = {}
            for line in block.splitlines():
                if line and not line[0].isspace() and ':' in line:
                    k, v = line.split(':', 1)
                    fields[k] = v.strip()
            name = fields.get('Package')
            if name in PACKAGES and name not in found and 'Filename' in fields:
                found[name] = (fields['Filename'], fields['SHA256'])
    return found


def ar_members(data):
    """The members of a .deb (an ar archive): name -> bytes."""
    if data[:8] != b'!<arch>\n':
        raise ValueError('not an ar archive')
    out, at = {}, 8
    while at + 60 <= len(data):
        head = data[at:at + 60]
        name = head[:16].decode().strip().rstrip('/')
        size = int(head[48:58].decode().strip())
        out[name] = data[at + 60:at + 60 + size]
        at += 60 + size + (size & 1)
    return out


def unpack(deb, links):
    """Unpack a .deb's files; its symbolic links are kept in `links` (where, target) for
    `make_links`, since Windows makes none without extra rights."""
    members = ar_members(deb)
    name = next(n for n in members if n.startswith('data.tar'))
    with tarfile.open(fileobj=io.BytesIO(members[name]), mode='r:*') as t:
        files = []
        for m in t.getmembers():
            if m.issym():
                links.append((m.name, m.linkname))
            elif not m.islnk():
                files.append(m)
        t.extractall(SYSROOT, members=files, filter='tar')


def make_links(links):
    """Each link becomes a copy of what it points at (relative to its folder, or absolute
    within the sysroot), in as many passes as chains of links need."""
    left = list(links)
    while left:
        undone = []
        for where, target in left:
            at = os.path.join(SYSROOT, where.lstrip('./'))
            base = SYSROOT if target.startswith('/') else os.path.dirname(at)
            src = os.path.normpath(os.path.join(base, target.lstrip('/')))
            if os.path.isfile(src):
                os.makedirs(os.path.dirname(at), exist_ok=True)
                with open(src, 'rb') as a, open(at, 'wb') as b:
                    b.write(a.read())
            elif os.path.isdir(src) or not any(src == os.path.normpath(os.path.join(SYSROOT, w.lstrip('./'))) for w, _ in left):
                continue
            else:
                undone.append((where, target))
        if len(undone) == len(left):
            break
        left = undone


def main():
    marker = os.path.join(OUT, 'done.txt')
    if os.path.exists(marker):
        done = {line.split()[0] for line in open(marker) if line.strip()}
        if set(PACKAGES) <= done:
            print(f'Already unpacked in {SYSROOT}')
            return 0
    os.makedirs(DEBS, exist_ok=True)
    os.makedirs(SYSROOT, exist_ok=True)
    found = index()
    missing = [p for p in PACKAGES if p not in found]
    if missing:
        print('Not in the index:', ', '.join(missing))
        return 1
    links = []
    for p in PACKAGES:
        path, sha = found[p]
        local = os.path.join(DEBS, os.path.basename(path))
        data = open(local, 'rb').read() if os.path.exists(local) else get(f'{MIRROR}/{path}')
        if hashlib.sha256(data).hexdigest() != sha:
            print(f'{p}: the download does not match the archive\'s SHA-256; stopped')
            return 1
        with open(local, 'wb') as f:
            f.write(data)
        unpack(data, links)
        print(f'{p}: {os.path.basename(path)} ({len(data) // 1024} KB)')
    make_links(links)
    with open(marker, 'w') as f:
        f.write('\n'.join(f'{p} {found[p][0]}' for p in PACKAGES) + '\n')
    print(f'Unpacked into {SYSROOT}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
