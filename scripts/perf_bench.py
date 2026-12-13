"""Frame time and press-to-screen benchmark (this build's tool; no spec).

    python scripts/perf_bench.py                        the user's views 24, 25, 27 and 29, saved display settings
    python scripts/perf_bench.py --label "wait first"   a name for this run in the history
    python scripts/perf_bench.py 27 --seconds 30        one view, longer
    python scripts/perf_bench.py --runs 2               each view twice (the medians are printed)
    python scripts/perf_bench.py --fps 3                the frame rate limit for this run (0 30, 1 60, 2 120, 3 uncapped, 4 144)
    python scripts/perf_bench.py --exe PATH             another build
    python scripts/perf_bench.py --env NAME=VALUE       a switch for the game (more than one may be given)
    python scripts/perf_bench.py --spans                also NEOPETS_PERF, and print its last line per view
    python scripts/perf_bench.py --walk                 the hero walks forward from the view's hero place with the
                                                        game's own camera behind (no saved camera), so things move

Each view opens a visible game window at the view's place (private/views.txt), with cutscenes off, and NEOPETS_PERF_LAG
writes every frame's times. The screen must be on: frame times mean nothing with it off. The first WARM seconds (loading,
shaders) are left out, then SECONDS are measured, then the window takes a picture (private/perf/bench/LABEL-VIEW.png, to
check the look) and closes. Per view it prints:
- frame: the mean time from one frame to the next, its 99th percentile, and the frames per second;
- work: the main world's work per frame (First to Last, before the frame limit's wait), and the rest of the frame
  (the wait, wherever it is, and Bevy's own steps between frames);
- focused: the share of frames with the window focused (the frame limit waits before the frame only then);
- extract: from the end of the main world's frame to the start of the render world's (Bevy's extract, and any wait
  for the render thread to finish the frame before);
- render: the render world's CPU time per frame, then how long the GPU takes to finish after the present;
- press to screen: for a press at a random moment, the time until the GPU has finished the first frame that shows it,
  the mean and the 95th percentile, for keys and mouse (read as the frame begins) and controllers (read in PreUpdate),
  and for two kinds of response: "camera" (the next frame: the camera, menus) and "hero" (the next frame that runs a game
  tick: the hero moves only on the game's 60 Hz ticks).
Left out: the controller library's own polling (see CONTROLLER_POLL_MS) and the monitor's scan-out.
Each view's results are added to private/perf/bench/history.csv with the label and the time.
"""
import bisect, csv, os, statistics, subprocess, sys, time

# gilrs reads the controllers on a thread of its own and then sleeps this long (gilrs-core's Windows backend), so a
# press waits on average about half of it before the game can see it. Printed as a note, not measured.
CONTROLLER_POLL_MS = 8


def repo_root():
    d = os.path.abspath(os.path.dirname(__file__))
    while True:
        if os.path.exists(os.path.join(d, 'private', 'iso-path.txt')):
            return d
        up = os.path.dirname(d)
        if up == d:
            sys.exit('No private/iso-path.txt above this script')
        d = up


def args_of(argv):
    a = {'views': [], 'seconds': 20.0, 'warm': 10.0, 'runs': 1, 'label': 'run', 'fps': None, 'exe': None, 'env': {}, 'spans': False, 'walk': False}
    i = 0
    while i < len(argv):
        x = argv[i]
        if x.isdigit():
            a['views'].append(x)
        elif x in ('--seconds', '--warm'):
            a[x[2:]] = float(argv[i + 1]); i += 1
        elif x == '--runs':
            a['runs'] = int(argv[i + 1]); i += 1
        elif x in ('--label', '--fps', '--exe'):
            a[x[2:]] = argv[i + 1]; i += 1
        elif x == '--env':
            k, v = argv[i + 1].split('=', 1); a['env'][k] = v; i += 1
        elif x == '--spans':
            a['spans'] = True
        elif x == '--walk':
            a['walk'] = True
        else:
            sys.exit(f'Unknown argument {x}\n{__doc__}')
        i += 1
    a['views'] = a['views'] or ['24', '25', '27', '29']
    return a


def read_lag(path):
    """Frames joined from the main, render and GPU lines: {frame: dict}."""
    frames = {}
    for row in csv.reader(open(path)):
        if not row:
            continue
        kind, n = row[0], int(row[1])
        f = frames.setdefault(n, {})
        if kind == 'm' and len(row) in (7, 8):
            f.update(first=int(row[2]), pre=int(row[3]), ticks=int(row[4]), work=int(row[5]), end=int(row[6]))
            f['focused'] = int(row[7]) if len(row) == 8 else -1
        elif kind == 'r' and len(row) == 4:
            f.update(rstart=int(row[2]), present=int(row[3]))
        elif kind == 'g' and len(row) == 3:
            f.update(done=int(row[2]))
    return frames


def pct(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p / 100 * len(xs)))] if xs else float('nan')


def press(frames, poll, need_tick):
    """Press-to-screen times (ms) for presses every 0.1 ms across the run."""
    ok = [f for f in frames if 'done' in f and (not need_tick or f['ticks'] > 0)]
    polls = [f[poll] for f in ok]
    out = []
    if len(ok) < 2:
        return out
    t, end = polls[0], polls[-1]
    while t < end:
        i = bisect.bisect_left(polls, t)
        out.append((ok[i]['done'] - t) / 1000)
        t += 100
    return out


def measure(frames, warm, seconds):
    fs = [frames[k] for k in sorted(frames) if 'end' in frames[k]]
    if not fs:
        return None
    t0 = fs[0]['first'] + warm * 1e6
    fs = [f for f in fs if t0 <= f['first'] <= t0 + seconds * 1e6]
    if len(fs) < 10:
        return None
    gaps = [(b['first'] - a['first']) / 1000 for a, b in zip(fs, fs[1:])]
    work = [(f['work'] - f['first']) / 1000 for f in fs]
    rcpu = [(f['present'] - f['rstart']) / 1000 for f in fs if 'present' in f]
    extract = [(f['rstart'] - f['end']) / 1000 for f in fs if 'rstart' in f]
    gpu = [(f['done'] - f['present']) / 1000 for f in fs if 'done' in f and 'present' in f]
    r = {
        'frame': statistics.mean(gaps), 'frame99': pct(gaps, 99), 'fps': 1000 / statistics.mean(gaps),
        'slow': 100 * sum(g > 1.5 * statistics.median(gaps) for g in gaps) / len(gaps),
        'work': statistics.mean(work), 'wait': statistics.mean(gaps) - statistics.mean(work),
        'focused': 100 * sum(f.get('focused') == 1 for f in fs) / len(fs) if fs[0].get('focused', -1) >= 0 else float('nan'),
        'render': statistics.mean(rcpu) if rcpu else float('nan'), 'extract': statistics.mean(extract) if extract else float('nan'), 'gpu': statistics.mean(gpu) if gpu else float('nan'),
    }
    for name, poll in (('keys', 'first'), ('pad', 'pre')):
        for resp, tick in (('camera', False), ('hero', True)):
            p = press(fs, poll, tick)
            r[f'{resp}_{name}'] = statistics.mean(p) if p else float('nan')
            r[f'{resp}_{name}95'] = pct(p, 95)
    return r


def main():
    a = args_of(sys.argv[1:])
    root = repo_root()
    exe = os.path.abspath(a['exe']) if a['exe'] else os.path.join(root, 'target', 'release', 'neopets-app.exe')
    os.chdir(root)
    out_dir = os.path.join('private', 'perf', 'bench')
    os.makedirs(out_dir, exist_ok=True)
    views = {}
    for line in open(os.path.join('private', 'views.txt')):
        p = line.split()
        if len(p) > 5 and p[0] == 'view' and p[2] == 'pack':
            views[p[1].rstrip(':')] = (p[3], p[5])
    keys = ['frame', 'frame99', 'fps', 'slow', 'work', 'wait', 'extract', 'render', 'gpu', 'focused',
            'camera_keys', 'hero_keys', 'camera_pad', 'hero_pad', 'camera_pad95', 'hero_pad95']
    hist = os.path.join(out_dir, 'history.csv')
    new = not os.path.exists(hist)
    all_rows = []
    for v in a['views']:
        if v not in views:
            print(f'view {v}: not in private/views.txt'); continue
        pack, hero = views[v]
        runs = []
        for k in range(a['runs']):
            lag = os.path.abspath(os.path.join(out_dir, f'lag-{v}.csv'))
            shot = os.path.join(out_dir, f"{a['label'].replace(' ', '_')}-{v}.png")
            env = {k2: x for k2, x in os.environ.items() if not k2.startswith('NEOPETS_')}
            env.update(NEOPETS_MOVIES='0', NEOPETS_PERF_LAG=lag)
            if not a['walk']:
                env['NEOPETS_VIEW'] = v
            if a['fps'] is not None:
                env['NEOPETS_FPS'] = a['fps']
            if a['spans']:
                env['NEOPETS_PERF'] = '1'
            env.update(a['env'])
            cmd = [exe, '--play', '--pack', pack, '--start', hero, '--screenshot', shot, '--screenshot-at', str(a['warm'] + a['seconds'] + 1)] + (['--autowalk'] if a['walk'] else [])
            try:
                p = subprocess.run(cmd, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors='replace', timeout=a['warm'] + a['seconds'] + 120)
                log = p.stdout + p.stderr
            except subprocess.TimeoutExpired:
                log = ''
            r = measure(read_lag(lag), a['warm'], a['seconds']) if os.path.exists(lag) else None
            if r is None:
                print(f'view {v}: no frames measured'); continue
            runs.append(r)
            if a['spans']:
                last = [l for l in log.splitlines() if 'perf: frame' in l]
                if last:
                    print('   ', last[-1][last[-1].find('perf: frame'):])
        if not runs:
            continue
        r = {k: statistics.median(x[k] for x in runs) for k in keys}
        all_rows.append(r)
        print(f"view {v} ({pack}): frame {r['frame']:.2f} ms (99% {r['frame99']:.2f}, {r['fps']:.0f} fps, {r['slow']:.1f}% slow), "
              f"work {r['work']:.2f} + rest {r['wait']:.2f}, extract {r['extract']:.2f}, render {r['render']:.2f} + GPU {r['gpu']:.2f}"
              + (f", focused {r['focused']:.0f}%" if r['focused'] == r['focused'] else ''))
        print(f"    press to screen: keys camera {r['camera_keys']:.1f} hero {r['hero_keys']:.1f}; "
              f"controller camera {r['camera_pad']:.1f} (95% {r['camera_pad95']:.1f}) hero {r['hero_pad']:.1f} (95% {r['hero_pad95']:.1f}) ms")
        with open(hist, 'a', newline='') as h:
            w = csv.writer(h)
            if new:
                w.writerow(['time', 'label', 'view', 'fps_setting', 'env'] + keys); new = False
            w.writerow([time.strftime('%Y-%m-%d %H:%M'), a['label'], v, a['fps'] or 'saved', ' '.join(f'{k}={x}' for k, x in a['env'].items())] + [f'{r[k]:.3f}' for k in keys])
    if len(all_rows) > 1:
        m = {k: statistics.mean(x[k] for x in all_rows) for k in keys}
        print(f"mean: frame {m['frame']:.2f} ms ({m['fps']:.0f} fps), work {m['work']:.2f}, render {m['render']:.2f} + GPU {m['gpu']:.2f}; "
              f"press to screen: keys camera {m['camera_keys']:.1f} hero {m['hero_keys']:.1f}, controller camera {m['camera_pad']:.1f} hero {m['hero_pad']:.1f} ms")


if __name__ == '__main__':
    main()
