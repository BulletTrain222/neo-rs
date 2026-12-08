"""Build the Linux version of the game on Windows (docs/LINUX.md).

    python scripts/build_linux.py              the release build: target/linux/x86_64-unknown-linux-gnu/release/neopets-app
    python scripts/build_linux.py check        cargo check of the workspace for Linux
    python scripts/build_linux.py <cargo args> any other cargo command, for the Linux target

Needs, once: `rustup target add x86_64-unknown-linux-gnu` and `python scripts/linux_sysroot.py`
(Ubuntu 20.04's system libraries in private/linux-sysroot/root). The program is linked by Rust's
own lld against those libraries, so no Linux machine or C compiler is needed; it runs on any
x86-64 Linux with glibc 2.31 or newer. It cannot be run or tested here.

After the release build the program is checked (`--check-elf [path]` checks one): a 64-bit
x86-64 Linux program, the libraries it needs, and no symbol needing a glibc newer than 2.31.

`--pkg-config ...` is this script standing in for pkg-config (scripts/linux-pkg-config.cmd): the
sound and controller crates' build scripts ask it where ALSA and libudev are; it answers from the
sysroot's .pc files.
"""
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = 'x86_64-unknown-linux-gnu'
SYSROOT = (ROOT / 'private' / 'linux-sysroot' / 'root').as_posix()
GCC = f'{SYSROOT}/usr/lib/gcc/x86_64-linux-gnu/9'
LIB = f'{SYSROOT}/usr/lib/x86_64-linux-gnu'
PC_DIRS = [f'{LIB}/pkgconfig', f'{SYSROOT}/usr/share/pkgconfig', f'{SYSROOT}/usr/lib/pkgconfig']


def pkg_config(args):
    """Answer a pkg-config call from the sysroot's .pc files: --libs, --cflags, --modversion,
    --exists; paths in the answer point into the sysroot."""
    names = [a for a in args if not a.startswith('-')]
    want_libs, want_cflags = '--libs' in args, '--cflags' in args
    out = []
    for name in names:
        name = re.split(r'[<>=]', name)[0].strip()
        pc = next((Path(d) / f'{name}.pc' for d in PC_DIRS if (Path(d) / f'{name}.pc').is_file()), None)
        if pc is None:
            print(f"Package '{name}' not found in the Linux sysroot ({SYSROOT})", file=sys.stderr)
            return 1
        var, field = {}, {}
        for line in pc.read_text(encoding='utf-8', errors='replace').splitlines():
            line = line.strip()
            sub = lambda s: re.sub(r'\$\{(\w+)\}', lambda m: var.get(m.group(1), ''), s)
            m = re.match(r'^(\w[\w.]*)\s*=\s*(.*)$', line)
            if m:
                var[m.group(1)] = sub(m.group(2))
                continue
            m = re.match(r'^([\w.]+)\s*:\s*(.*)$', line)
            if m:
                field[m.group(1)] = sub(m.group(2))
        if '--modversion' in args:
            out.append(field.get('Version', '0'))
        for key, flag in (('Cflags', want_cflags), ('Libs', want_libs)):
            if not flag:
                continue
            for tok in field.get(key, '').split():
                if tok[:2] in ('-L', '-I') and tok[2:].startswith('/'):
                    tok = tok[:2] + SYSROOT + tok[2:]
                out.append(tok)
    if out:
        print(' '.join(out))
    return 0


PROGRAM = ROOT / 'target' / 'linux' / TARGET / 'release' / 'neopets-app'
# The newest glibc the program may need: Ubuntu 20.04's (linux_sysroot.py).
GLIBC_MAX = (2, 31)


def check_elf(path):
    """The Linux program at `path`: its kind, interpreter, needed libraries and the versions of
    glibc (and others) its symbols need. 0 when it is a 64-bit x86-64 program needing glibc
    GLIBC_MAX at most."""
    import struct
    b = Path(path).read_bytes()
    if b[:4] != b'\x7fELF' or b[4] != 2 or b[5] != 1:
        print(f'{path}: not a 64-bit little-endian ELF file')
        return 1
    e_type, machine = struct.unpack_from('<HH', b, 16)
    phoff, shoff = struct.unpack_from('<QQ', b, 0x20)
    phentsize, phnum, shentsize, shnum, shstrndx = struct.unpack_from('<HHHHH', b, 0x36)
    sections = [struct.unpack_from('<IIQQQQIIQQ', b, shoff + i * shentsize) for i in range(shnum)]
    def text(section, at):
        start = sections[section][4] + at
        return b[start:b.index(b'\0', start)].decode()
    interp = ''
    for i in range(phnum):
        p_type, _, p_offset, _, _, p_filesz = struct.unpack_from('<IIQQQQ', b, phoff + i * phentsize)
        if p_type == 3:
            interp = b[p_offset:p_offset + p_filesz].rstrip(b'\0').decode()
    needed, versions = [], {}
    for sh in sections:
        sh_type, offset, size, link, info = sh[1], sh[4], sh[5], sh[6], sh[7]
        if sh_type == 6:  # .dynamic
            for k in range(0, size, 16):
                tag, val = struct.unpack_from('<qQ', b, offset + k)
                if tag == 1:
                    needed.append(text(link, val))
        elif sh_type == 0x6FFFFFFE:  # .gnu.version_r
            at = offset
            for _ in range(info):
                _, cnt, file, aux, nxt = struct.unpack_from('<HHIII', b, at)
                lib, a = text(link, file), at + aux
                for _ in range(cnt):
                    _, _, _, name, anext = struct.unpack_from('<IHHII', b, a)
                    versions.setdefault(lib, []).append(text(link, name))
                    a += anext
                at += nxt
    kind = {2: 'program', 3: 'position-independent program'}.get(e_type, f'type {e_type}')
    print(f'{path}: {len(b) / 1e6:.1f} MB, x86-64 {kind}' if machine == 0x3E else f'{path}: machine {machine:#x}, not x86-64')
    print(f'  interpreter {interp or "(none)"}')
    print(f'  needs {", ".join(needed)}')
    worst = (0, 0)
    for lib, names in sorted(versions.items()):
        print(f'  {lib}: {", ".join(sorted(set(names), key=lambda n: [int(x) if x.isdigit() else 0 for x in re.split(r"[_.]", n)]))}')
        for n in names:
            m = re.fullmatch(r'GLIBC_(\d+)\.(\d+)(?:\.\d+)?', n)
            if m:
                worst = max(worst, (int(m.group(1)), int(m.group(2))))
    ok = machine == 0x3E and worst <= GLIBC_MAX and interp == '/lib64/ld-linux-x86-64.so.2'
    print(f'  newest glibc needed: {worst[0]}.{worst[1]} (at most {GLIBC_MAX[0]}.{GLIBC_MAX[1]} allowed): {"OK" if ok else "NOT OK"}')
    return 0 if ok else 1


def rust_lld():
    sysroot = subprocess.run(['rustc', '--print', 'sysroot'], capture_output=True, text=True, check=True).stdout.strip()
    return str(Path(sysroot) / 'lib' / 'rustlib' / 'x86_64-pc-windows-msvc' / 'bin' / 'rust-lld.exe')


def env():
    """The environment for a Linux cargo run: lld as the linker with the sysroot's start files
    and libraries, and the pkg-config stand-in."""
    flags = [
        '-C', 'linker-flavor=ld.lld',
        '-C', f'link-arg=--sysroot={SYSROOT}',
        '-C', f'link-arg=-L{LIB}',
        '-C', f'link-arg=-L{SYSROOT}/lib/x86_64-linux-gnu',
        '-C', f'link-arg=-L{GCC}',
        '-C', 'link-arg=--dynamic-linker=/lib64/ld-linux-x86-64.so.2',
        # The C start files (as gcc would put them): Scrt1, crti and crtbeginS, then crtendS and crtn.
        '-C', f'link-arg={LIB}/Scrt1.o',
        '-C', f'link-arg={LIB}/crti.o',
        '-C', f'link-arg={GCC}/crtbeginS.o',
        '-C', f'link-arg={GCC}/crtendS.o',
        '-C', f'link-arg={LIB}/crtn.o',
    ]
    e = dict(os.environ)
    e['CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER'] = rust_lld()
    # With --target, these reach only the Linux program, not the build scripts run here.
    e['CARGO_ENCODED_RUSTFLAGS'] = '\x1f'.join(flags)
    e['PKG_CONFIG_x86_64_unknown_linux_gnu'] = str(ROOT / 'scripts' / 'linux-pkg-config.cmd')
    e['PKG_CONFIG_ALLOW_CROSS'] = '1'
    return e


def main(argv):
    if argv[:1] == ['--pkg-config']:
        return pkg_config(argv[1:])
    if argv[:1] == ['--check-elf']:
        return check_elf(argv[1] if len(argv) > 1 else PROGRAM)
    if not Path(SYSROOT, 'usr').is_dir():
        print('No Linux sysroot: run python scripts/linux_sysroot.py first.')
        return 1
    release = not argv
    if release:
        argv = ['build', '--release', '--locked', '-p', 'neopets-app', '--features', 'gui']
    elif argv == ['check']:
        argv = ['check', '--locked', '--workspace', '--all-targets']
    cmd = ['cmd', '/c', str(ROOT / 'scripts' / 'cargo.cmd'), *argv, '--target', TARGET, '--target-dir', 'target/linux']
    code = subprocess.run(cmd, cwd=ROOT, env=env()).returncode
    if code == 0 and release:
        code = check_elf(PROGRAM)
    return code


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
