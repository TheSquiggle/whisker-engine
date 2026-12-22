"""Builds the player and puts it into player/built.
   python player/make.py [--offline]            for this computer
   python player/make.py --linux [--offline]    for Linux, from any computer. Needs Zig, which links it, and once: rustup target add x86_64-unknown-linux-gnu
The program needs no extra DLLs, and the folders of this computer are not written into it."""
import os, shutil, subprocess, sys
from pathlib import Path
here = Path(__file__).parent.resolve()
home = Path(os.environ.get('CARGO_HOME') or Path.home() / '.cargo').resolve()
target = os.environ.get('CARGO_TARGET_DIR') or str(here / 'target')
LINUX, GLIBC = 'x86_64-unknown-linux-gnu', 'x86_64-linux-gnu.2.28'  # every Linux since 2018 has this glibc


def link(args):
    """Zig as the linker of Rust. Takes out what Zig brings itself."""
    l = []
    for a in args:
        if a.startswith('@'): l += [x.replace('\\\\', '\\').strip('"') for x in Path(a[1:]).read_text(encoding='utf8').splitlines()]
        else: l.append(a)
    l = ['-lunwind' if a == '-lgcc_s' else a for a in l if a not in ('-lgcc', '-lgcc_eh', '-no-pie', '-m64') and not a.startswith('--target=')]
    f = Path(target) / 'zig' / f'link-{os.getpid()}.txt'
    f.write_text('\n'.join('"' + a.replace('\\', '/') + '"' for a in l), encoding='utf8')
    r = subprocess.run(['zig', 'cc', '-target', GLIBC, f'@{f}']).returncode
    f.unlink()
    sys.exit(r)


def linux_tools():
    """A stand-in for the sound library of Linux with the names of the functions we call. The real one is on every Linux PC."""
    d = Path(target).resolve() / 'zig'; d.mkdir(parents=True, exist_ok=True)
    names = {}
    for x in (here / 'res/asound.txt').read_text().split('\n'):
        if x: v, n = x.split(); names.setdefault(v, []).append(n)
    (d / 'asound.c').write_text(''.join(f'void {n}(void) {{}}\n' for l in names.values() for n in l))
    (d / 'asound.map').write_text(''.join(f'{v} {{ global: {" ".join(n + ";" for n in l)} }};\n' for v, l in sorted(names.items())))
    subprocess.run(['zig', 'cc', '-target', GLIBC, '-shared', '-nostdlib', '-Wl,-soname,libasound.so.2', f'-Wl,--version-script={d / "asound.map"}', '-o', str(d / 'libasound.so'), str(d / 'asound.c')], check=True)
    if os.name == 'nt':
        w = d / 'zig-gcc.cmd'  # Rust sees by the name "gcc" how to talk to it
        w.write_text(f'@"{sys.executable}" "{here / "make.py"}" --link %*\n')
    else:
        w = d / 'zig-gcc'; w.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{here / "make.py"}" --link "$@"\n'); w.chmod(0o755)
    q = lambda p: "'" + str(p).replace('\\', '/') + "'"
    # the settings replace the build script of alsa-sys, which would look for the library on this computer
    return ['--target', LINUX, '--config', f'target.{LINUX}.linker={q(w)}', '--config', f'target.{LINUX}.alsa.rustc-link-lib=["asound"]', '--config', f'target.{LINUX}.alsa.rustc-link-search=[{q(d)}]']


if sys.argv[1:2] == ['--link']: link(sys.argv[2:])
linux = '--linux' in sys.argv; more = [a for a in sys.argv[1:] if a != '--linux']; cross = linux and sys.platform != 'linux'
flags = [f'--remap-path-prefix={here}=player', f'--remap-path-prefix={home}=cargo', f'--remap-path-prefix={target}=target', f'--remap-path-prefix={Path(target).resolve()}=target']
if sys.platform == 'win32' and not linux:
    flags += ['-Ctarget-feature=+crt-static', '-Clink-arg=/PDBALTPATH:player.pdb']
if cross: more += linux_tools()
env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS='\x1f'.join(flags), CARGO_TARGET_DIR=target)
subprocess.run(['cargo', 'build', '--release', *more], cwd=here, env=env, check=True)
out = Path(target) / (LINUX if cross else '') / 'release'
(here / 'built').mkdir(exist_ok=True)
windows = sys.platform == 'win32' and not linux
name = 'player.exe' if windows else 'player-linux'
shutil.copyfile(out / ('player.exe' if windows else 'player'), here / 'built' / name)
print('built/' + name, (here / 'built' / name).stat().st_size, 'bytes')
