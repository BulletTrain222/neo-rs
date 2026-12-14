"""Online delay check (docs/MULTIPLAYER.md): how long a joiner's controls take to reach the host's
game and come back to the joiner's screen, and how far behind the host the joiner shows the host's
world, from a host and a joiner window on this computer over 127.0.0.1.

    python scripts/net_lag.py [--seconds 40] [--exe PATH] [--delay MS] [--jitter MS] [--drop PCT]
        [--hide host|join|both|none] [--fps I] [--host-env K=V ...] [--join-env K=V ...] [--host-args "--give 98"] [--label L]

The host plays on the autopilot, the joiner walks circles (NEOPETS_NET_WALK=circle). Both log
NETLAG lines (NEOPETS_TRACE_NETLAG: wall-clock microseconds, which two windows on one computer
share); this script pairs them by the joiner's input number and the host's tick and prints the
median, the 90th percentile and the most of each step:

    made -> sent     the joiner made a tick's controls; they left in a message
    sent -> got      the message reached the host (the network, and the host's frame)
    got -> played    the host's game played them (its queue of the joiner's controls)
    played -> shown  the host's state with them was shown on the joiner (the way back, the buffer)
    made -> shown    the whole loop: a press to the joiner seeing what the host's game did with it
                     (a hit, a door, a pick-up; the joiner's own walking shows at once)
    host -> shown    a host tick's state sent to the joiner showing it (the host's hero, the
                     enemies)

--delay and --jitter hold each received message that long (and a random 0 to that much more),
both sides, as a slow network would. --hide hides a window; --away runs a window as one without
the focus (NEOPETS_AS_UNFOCUSED: a hidden window still runs as a focused one). Logs go to
private/nettest/lag_host_LABEL.log and lag_join_LABEL.log.
"""
import argparse
import bisect
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'private', 'nettest')
ANSI = re.compile(r'\x1b\[[0-9;]*m')


def kill_all(exe='neopets-app.exe'):
    for name in {'neopets-app.exe', os.path.basename(exe)}:
        subprocess.run(['taskkill', '/IM', name, '/F'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def read(path):
    try:
        with open(path, encoding='utf-8', errors='replace') as f:
            return ANSI.sub('', f.read())
    except FileNotFoundError:
        return ''


def wait_for(path, text, limit):
    end = time.time() + limit
    while time.time() < end:
        if text in read(path):
            return True
        time.sleep(0.5)
    return False


def env_with(pairs, base):
    env = dict(os.environ)
    env.update(base)
    for p in pairs or []:
        k, _, v = p.partition('=')
        env[k] = v
    return env


def lines(text, kind):
    """The NETLAG lines of a kind, as lists of ints."""
    out = []
    for m in re.finditer(r'^NETLAG ' + kind + r' ([^\n]*)', text, re.M):
        try:
            out.append([int(x) for x in m.group(1).split() if x.lstrip('-').isdigit()])
        except ValueError:
            pass
    return out


class Reach:
    """The first time at or after `after` that a line's number (or any earlier line's) reached k."""

    def __init__(self, rows, num, at):
        rows = sorted(rows, key=lambda r: r[at])
        self.t, self.most = [], []
        best = -1
        for r in rows:
            best = max(best, r[num])
            self.t.append(r[at])
            self.most.append(best)

    def first(self, k, after=0):
        i = bisect.bisect_left(self.most, k)
        if i >= len(self.t):
            return None
        j = bisect.bisect_left(self.t, after)
        i = max(i, j)
        return self.t[i] if i < len(self.t) else None


def stats(xs):
    if not xs:
        return 'none'
    xs = sorted(xs)
    pick = lambda q: xs[min(len(xs) - 1, int(q * (len(xs) - 1) + 0.5))]
    return f'median {pick(0.5) / 1000:6.1f} ms   90% {pick(0.9) / 1000:6.1f}   most {xs[-1] / 1000:6.1f}   ({len(xs)})'


def frames(text, start, end):
    fr = [r for r in lines(text, 'frame') if start <= r[0] <= end]
    if len(fr) < 2:
        return 'no frames'
    secs = (fr[-1][0] - fr[0][0]) / 1e6
    gaps = sorted(b[0] - a[0] for a, b in zip(fr, fr[1:]))
    focused = 100 * sum(r[1] for r in fr) / len(fr)
    return f'{len(fr) / secs:5.1f} frames a second, longest gap {gaps[-1] / 1000:.1f} ms, focused {focused:.0f}%'


def analyse(h, j, warm):
    made = lines(j, 'made')
    if not made:
        return ['no NETLAG lines on the joiner']
    t0 = made[0][1] + warm * 1_000_000
    t1 = made[-1][1] - 2_000_000
    sent = Reach(lines(j, 'sent'), 0, 1)
    got = Reach(lines(h, 'got'), 0, 1)
    played = Reach(lines(h, 'play'), 0, 1)
    shown_rows = lines(j, 'shown')
    shown_in = Reach(shown_rows, 1, 2)
    shown_tick = Reach(shown_rows, 0, 2)
    seen = {}
    for seq, t in made:
        seen.setdefault(seq, t)
    steps = {k: [] for k in ('made -> sent', 'sent -> got', 'got -> played', 'played -> shown', 'made -> shown')}
    for seq, t in seen.items():
        if not t0 <= t <= t1:
            continue
        s = sent.first(seq, t)
        g = got.first(seq, s or t)
        p = played.first(seq, g or t)
        w = shown_in.first(seq, p or t)
        if s is not None:
            steps['made -> sent'].append(s - t)
        if s is not None and g is not None:
            steps['sent -> got'].append(g - s)
        if g is not None and p is not None:
            steps['got -> played'].append(p - g)
        if p is not None and w is not None:
            steps['played -> shown'].append(w - p)
        if w is not None:
            steps['made -> shown'].append(w - t)
    host = []
    for tick, _, t in lines(h, 'hsent'):
        if t0 <= t <= t1:
            w = shown_tick.first(tick, t)
            if w is not None:
                host.append(w - t)
    out = [f'{k:16} {stats(v)}' for k, v in steps.items()]
    out.append(f'{"host -> shown":16} {stats(host)}')
    plays = [r for r in lines(h, 'play') if t0 <= r[1] <= t1]
    if plays:
        cushions = {}
        for r in plays:
            cushions[r[2]] = cushions.get(r[2], 0) + 1
        dry = sum(1 for r in lines(h, 'dry') if t0 <= r[0] <= t1)
        out.append('host queue: cushion ' + ', '.join(f'{c}: {100 * n / len(plays):.0f}%' for c, n in sorted(cushions.items())) + f'; ran dry {dry} times')
    motion = re.findall(r'^MOTION tick \d+ own [\d.]+ host [\d.]+ predict (\d)', j, re.M)
    if motion:
        tail = motion[len(motion) // 4:]
        out.append(f'joiner moving its own player at once (prediction): {100 * sum(m == "1" for m in tail) / len(tail):.0f}% of ticks')
    out.append('host frames:   ' + frames(h, t0, t1))
    out.append('joiner frames: ' + frames(j, t0, t1))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--seconds', type=int, default=40)
    ap.add_argument('--warm', type=int, default=8, help='seconds after the joiner starts that are left out')
    ap.add_argument('--exe', default=os.path.join(ROOT, 'target', 'release', 'neopets-app.exe'))
    ap.add_argument('--delay', type=int, default=0)
    ap.add_argument('--jitter', type=int, default=0)
    ap.add_argument('--drop', type=int, default=0)
    ap.add_argument('--hide', default='none', choices=['host', 'join', 'both', 'none'])
    ap.add_argument('--away', default='none', choices=['host', 'join', 'both', 'none'], help='run that window as one without the focus (NEOPETS_AS_UNFOCUSED)')
    ap.add_argument('--fps', type=int, default=None, help='the frame rate row index for both windows (NEOPETS_FPS)')
    ap.add_argument('--host-env', nargs='*')
    ap.add_argument('--join-env', nargs='*')
    ap.add_argument('--label', default='')
    ap.add_argument('--host-args', default='', help='more arguments for the host, for example "--give 98" (a sword)')
    ap.add_argument('--logs', default='', help='analyse these two logs (host,join) instead of running')
    a = ap.parse_args()
    a.exe = os.path.abspath(a.exe)
    if a.logs:
        hp, jp = a.logs.split(',')
        for line in analyse(read(hp), read(jp), a.warm):
            print(line)
        return 0
    os.makedirs(OUT, exist_ok=True)
    tag = ('_' + a.label) if a.label else ''
    host_log, join_log = os.path.join(OUT, f'lag_host{tag}.log'), os.path.join(OUT, f'lag_join{tag}.log')
    common = {'NEOPETS_TRACE_NETLAG': '1', 'NEOPETS_NO_MOVIES': '1'}
    if a.delay:
        common['NEOPETS_NET_DELAY'] = str(a.delay)
    if a.jitter:
        common['NEOPETS_NET_JITTER'] = str(a.jitter)
    if a.drop:
        common['NEOPETS_NET_DROP'] = str(a.drop)
    if a.fps is not None:
        common['NEOPETS_FPS'] = str(a.fps)
    hide = lambda who: dict({'NEOPETS_HIDDEN_WINDOW': '1'} if a.hide in (who, 'both') else {}, **({'NEOPETS_AS_UNFOCUSED': '1'} if a.away in (who, 'both') else {}))
    kill_all(a.exe)
    time.sleep(1)
    with open(host_log, 'w') as hf:
        subprocess.Popen([a.exe, '--play', '--autoplay', *a.host_args.split()], cwd=ROOT, stdout=hf, stderr=subprocess.STDOUT, env=env_with(a.host_env, dict(common, NEOPETS_NET_HOST='1', **hide('host'))))
    ok = wait_for(host_log, 'net: hosting', 240)
    if ok:
        with open(join_log, 'w') as jf:
            subprocess.Popen([a.exe, '--play', '--title'], cwd=ROOT, stdout=jf, stderr=subprocess.STDOUT, env=env_with(a.join_env, dict(common, NEOPETS_NET_JOIN='127.0.0.1', NEOPETS_NET_WALK='circle', NEOPETS_TRACE_MOTION='1', **hide('join'))))
        ok = wait_for(join_log, 'net: welcome 1', 90)
        if ok:
            time.sleep(a.seconds + a.warm)
    kill_all(a.exe)
    time.sleep(1)
    if not ok:
        print('FAILED: the two windows never joined')
        return 1
    h, j = read(host_log), read(join_log)
    if 'panicked' in h or 'panicked' in j:
        print('FAILED: a window panicked')
        return 1
    print(f'{a.label or "run"}: delay {a.delay} ms, jitter {a.jitter} ms, drop {a.drop}%, hidden {a.hide}, without the focus {a.away}')
    for line in analyse(h, j, a.warm):
        print(line)
    return 0


if __name__ == '__main__':
    sys.exit(main())
