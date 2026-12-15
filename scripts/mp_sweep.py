"""Multiplayer sweep (docs/MULTIPLAYER.md; the user, 2026-12-15: find what is broken in multiplayer before they do).

The same real key presses (the window's own keyboard events, NEOPETS_CHAT_KEYS timed from the start of play with
NEOPETS_KEYS_FROM_PLAY) are played three ways and compared:

  alone  one window; the keys drive player 1.
  join   a host standing still and a joiner whose window gets the keys: the joiner's own player as it draws it.
  host   the host's copy of that joiner (player 2), run by the same code as a split-screen player 2.

Each window prints NEOPETS_TRACE_SELF lines every 5 ticks (each player's place, state, facing, camera, health,
magic, swing and lock; the world, Neopoints, items, flags and whether a talk box is up) and NEOPETS_TRACE_PAGES.
For each stretch between two key presses the script compares alone with join: how far the player moved, the states
it went through, its swings, locks, camera turn, health and magic, and the pages and talk box. Then join with host:
how far the joiner's drawn player was from the host's copy, and the world, Neopoints, items and flags at the end.

    python -I scripts/mp_sweep.py [--exe PATH] [--list] [case ...]

Logs: private/sweep/<case>_alone.log, _host.log, _join.log. Opens hidden game windows; only those it starts are
ended. Not a pass or fail check: it prints what differs, for a person to look into.
"""
import argparse
import math
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'private', 'sweep')
ANSI = re.compile(r'\x1b\[[0-9;]*m')
LOCKON_LEVELS = os.path.join(ROOT, 'private', 'scen_levels', 'lockon')
# An empty flat world (909 sends the game to world 91000 with nothing in it), so walking finds no exit or enemy.
FLAT_LEVELS = os.path.join(ROOT, 'private', 'scen_levels', 'sweepflat')
FLAT = {'NEOPETS_LEVELS_DIR': FLAT_LEVELS}

# name: (pack, extra env for every window, key script "seconds:keys;...", seconds to run after play starts, what it covers
# [, extra env for the window alone]). A joiner starts 2.35 to the left of the host's player: where enemies stand in
# front, the window alone puts its player there too (NEOPETS_NET_AT="tick:x,z,y"), so both walk the same line.
CASES = {
    'move': ('909', FLAT, '1:W+;4:W-;5:A+;6.5:A-;7.5:D+;9:D-;10:S+;11.5:S-;12.5:Shift+,W+;15:W-,Shift-;16:Space;18:W+;18.5:Space;20:W-', 24,
             'walking each way, running, a standing jump and a running jump'),
    'camera': ('909', FLAT, '1:J+;2:J-;3:W+;5:W-;6:L+;7.5:L-;8:R;9:W+;11:W-;12:I+;13:I-;14:K+;15:K-', 18,
               'the camera keys (J, L, I, K), the recentre (R) and walking the camera\'s way'),
    'fight': ('909', {'NEOPETS_LEVELS_DIR': LOCKON_LEVELS, 'NEOPETS_TRACE_GOD': '1'},
              '1:W+;2.5:W-;3:F;3.4:F;3.8:F;5:F+;6.5:F-;7.5:Q+;9.5:Q-;10:Z+;10.2:A+;12:A-;12.2:D+;14:D-;14.2:Z-;15:F;15.4:F', 19,
              'walking up to three skeletons, a three-swing combo, a held attack, guard, strafing both ways, two more swings',
              {'NEOPETS_NET_AT': '30:-2.35,0,0'}),
    'lockon': ('909', {'NEOPETS_LEVELS_DIR': LOCKON_LEVELS, 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_LOCK_ON': '1'},
               '1:Z+;1.3:A+;4:A-;4.5:Z-;5:Z+;5.5:Z-;6:Z+;6.3:D+;8:D-;8.5:F;8.9:F;9.5:Z-', 12,
               'the Strafe lock-on mod: lock, strafe round, next, swing at the lock', {'NEOPETS_NET_AT': '30:-2.35,0,0'}),
    'hurt': ('909', {'NEOPETS_LEVELS_DIR': LOCKON_LEVELS, 'NEOPETS_NET_AT': '30:0,-25,0'},
             '1:W+;3.5:W-;12:Up;13:Space;14:Up;15:Space;16.5:Down;17.5:Space', 20,
             "hits taken from three skeletons (the host's own player is 25 back with the joiner, which walks up), then the quick panel",
             {'NEOPETS_NET_AT': '30:-2.35,-25,0'}),
    'menus': ('909', FLAT, '1:Tab;2.5:Tab;3.5:Escape;5:T;6:Up;7:Up;8:Down;9.5:Down;10.5:Left;11.5:Right;12.5:X;14:W+;15:W-', 17,
              'the item screen (Tab), the pause page (Esc, closed by T), the D-pad keys (arrows), the HUD key (X), then walking'),
    'talk': ('909', {}, '2:E;3.5:E;5:E;6.5:E;8:E;9.5:E;11:E;12.5:E;14:W+;16:W-', 18,
             'the farm\'s first talk box moved on by Square (E), then walking'),
}

CONTROLLED = {'alone': 'P1', 'join': 'P2', 'host': 'P2'}

# The test worlds' files (written each run, as scenarios.py's TEST_LEVELS are).
LEVEL_FILES = {
    FLAT_LEVELS: {'909': 'event 1 enter once ever do go 91000 0', '91000': 'name "Flat"\nstart at 0 0 0'},
    LOCKON_LEVELS: {'909': 'event 1 enter once ever do go 91000 0',
                    '91000': 'name "Lock"\nstart at 0 0 0\nadd 1 character 754 0 at -5 0 12\nadd 2 character 754 0 at 0 0 15\n'
                             'add 3 character 754 0 at 6 0 12'},
}


def write_levels():
    for folder, files in LEVEL_FILES.items():
        os.makedirs(folder, exist_ok=True)
        for name, body in files.items():
            with open(os.path.join(folder, f'{name}.txt'), 'w', encoding='utf-8', newline='\n') as f:
                f.write('neo-rs level 1\n' + body + '\n')


def parse(path):
    keys, rows, heads, pages = [], {}, {}, []
    if not os.path.exists(path):
        return keys, rows, heads, pages
    for line in open(path, encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line).rstrip()
        m = re.match(r'^KEY tick (\d+) (\S+) (\w+)', line)
        if m:
            keys.append((int(m.group(1)), m.group(2), m.group(3)))
            continue
        m = re.match(r'^SELF \w+ tick (\d+) world (\d+) np (-?\d+) items (\d+) flags (\d+) box (\d)', line)
        if m:
            heads[int(m.group(1))] = tuple(int(x) for x in m.groups()[1:])
            continue
        m = re.match(r'^SELF \w+ tick (\d+) (P\d) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) state (\d+) face ([-\d.]+) cam ([-\d.]+) '
                     r'hp (-?\d+)/(\d+) mp (-?\d+)/(\d+) swing (.*?) lock (.*?) hero (\d+) target (.*?) panels (\d)(\d)', line)
        if m:
            g = m.groups()
            rows.setdefault(g[1], []).append(dict(t=int(g[0]), at=(float(g[2]), float(g[3]), float(g[4])), state=int(g[5]),
                                                  face=float(g[6]), cam=float(g[7]), hp=int(g[8]), mp=int(g[10]),
                                                  swing=g[12] != 'None', lock=g[13] != 'None', hero=int(g[14]),
                                                  target=g[15] != 'None', quick=g[16] == '1', motes=g[17] == '1'))
            continue
        m = re.match(r'^PAGES tick (\d+) page (\d+) -> (\d+)', line)
        if m:
            pages.append((int(m.group(1)), int(m.group(2)), int(m.group(3))))
    return keys, rows, heads, pages


def turn(a, b):
    d = (b - a + math.pi) % (2 * math.pi) - math.pi
    return d


def entries(script):
    """The key script's entries: (label, how many KEY lines each gives: a plain key is a press and a release)."""
    out = []
    for e in script.split(';'):
        ks = [k.strip() for k in e.split(':', 1)[1].split(',') if k.strip()]
        out.append((','.join(ks), sum(1 if k[-1] in '+-' and len(k) > 1 else 2 for k in ks)))
    return out


def stretches(script, keys, rows, heads, pages, end):
    """Per entry of the key script, from its first key to the next entry's: the label, distance moved, states,
    swings, locks, camera turn, health and magic change, pages, talk box, panels. While a game is paused its ticks
    stop, so a stretch can have no samples."""
    marks, labels, i = [], [], 0
    for label, n in entries(script):
        if i >= len(keys):
            break
        marks.append(keys[i][0])
        labels.append(label)
        i += n
    out = []
    for i, t0 in enumerate(marks):
        t1 = marks[i + 1] if i + 1 < len(marks) else end
        label = labels[i]
        rs = [r for r in rows if t0 <= r['t'] < t1 + 5]
        if not rs:
            out.append(dict(label=label, n=0))
            continue
        a, b = rs[0], rs[-1]
        dist = math.dist(a['at'][::2], b['at'][::2])
        rise = max(r['at'][1] for r in rs) - a['at'][1]
        cam = sum(turn(x['cam'], y['cam']) for x, y in zip(rs, rs[1:]))
        hs = [heads[t] for t in sorted(heads) if t0 <= t < t1 + 5]
        out.append(dict(label=label, n=len(rs), dist=dist, rise=rise, states=sorted({r['state'] for r in rs}),
                        swing=any(r['swing'] for r in rs), lock=any(r['target'] for r in rs), cam=cam,
                        quick=any(r['quick'] for r in rs), motes=any(r['motes'] for r in rs),
                        hp=b['hp'] - a['hp'], mp=b['mp'] - a['mp'],
                        pages=[p for p in pages if t0 <= p[0] < t1], box=max((h[4] for h in hs), default=0)))
    return out


def differences(a, j):
    notes = []
    if a.get('n', 0) == 0 or j.get('n', 0) == 0:
        # A paused game has no samples; the joiner's own pages do not pause the host, so it goes on.
        return [f"samples {a.get('n', 0)} alone, {j.get('n', 0)} joined"] if (a.get('n', 0) == 0) != (j.get('n', 0) == 0) and not (a.get('pages') or j.get('pages')) else []
    if abs(a['dist'] - j['dist']) > max(1.0, 0.25 * max(a['dist'], j['dist'])):
        notes.append(f"moved {a['dist']:.1f} alone, {j['dist']:.1f} joined")
    if abs(a['rise'] - j['rise']) > max(0.5, 0.3 * max(a['rise'], j['rise'])):
        notes.append(f"rose {a['rise']:.1f} alone, {j['rise']:.1f} joined")
    if set(a['states']) ^ set(j['states']):
        notes.append(f"states {a['states']} alone, {j['states']} joined")
    for k in ('swing', 'lock', 'quick', 'motes'):
        if a[k] != j[k]:
            notes.append(f"{k} {a[k]} alone, {j[k]} joined")
    if abs(a['cam'] - j['cam']) > 0.3:
        notes.append(f"camera turned {a['cam']:.2f} alone, {j['cam']:.2f} joined")
    for k in ('hp', 'mp'):
        if a[k] != j[k]:
            notes.append(f"{k} {a[k]:+d} alone, {j[k]:+d} joined")
    pa, pj = [p[1:] for p in a['pages']], [p[1:] for p in j['pages']]
    if pa != pj:
        notes.append(f"pages {pa} alone, {pj} joined")
    if a['box'] != j['box']:
        notes.append(f"talk box {a['box']} alone, {j['box']} joined")
    return notes


def run(exe, case, which):
    pack, extra, keys, secs = CASES[case][:4]
    if which == 'alone' and len(CASES[case]) > 5:
        extra = dict(extra, **CASES[case][5])
    os.makedirs(OUT, exist_ok=True)
    common = dict(os.environ, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_BACKGROUND_INPUT='1',
                  NEOPETS_TRACE_SELF='5', NEOPETS_TRACE_PAGES='1', **extra)
    common = {k: v for k, v in common.items() if not (k.startswith('NEOPETS_') and k not in extra and k not in (
        'NEOPETS_HIDDEN_WINDOW', 'NEOPETS_NO_MOVIES', 'NEOPETS_BACKGROUND_INPUT', 'NEOPETS_TRACE_SELF', 'NEOPETS_TRACE_PAGES'))}
    # From tick 240: a joiner's own moves are drawn from the host's states for its first 150 ticks (play.rs PREDICT_SETTLE).
    keyed = dict(NEOPETS_CHAT_KEYS=keys, NEOPETS_KEYS_FROM_PLAY='240')
    procs = []
    try:
        if which == 'alone':
            log = os.path.join(OUT, f'{case}_alone.log')
            with open(log, 'w') as f:
                procs.append(subprocess.Popen([exe, '--play', '--pack', pack], stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                              env=dict(common, **keyed)))
            wait_for(log, procs[0], r'^KEY tick', 240)
            time.sleep(secs)
        else:
            port = str(47900 + sorted(CASES).index(case))
            logs = [os.path.join(OUT, f'{case}_host.log'), os.path.join(OUT, f'{case}_join.log')]
            net = dict(NEOPETS_NET_PORT=port)
            with open(logs[0], 'w') as f:
                procs.append(subprocess.Popen([exe, '--play', '--pack', pack], stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                              env=dict(common, NEOPETS_NET_HOST='1', **net)))
            wait_for(logs[0], procs[0], r'net: hosting', 240)
            with open(logs[1], 'w') as f:
                procs.append(subprocess.Popen([exe, '--play', '--title'], stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                              env=dict(common, NEOPETS_NET_JOIN='127.0.0.1:' + port, **net, **keyed)))
            wait_for(logs[1], procs[1], r'^KEY tick', 240)
            time.sleep(secs)
    finally:
        for p in procs[::-1]:
            if p.poll() is None:
                p.kill()


def wait_for(log, proc, pattern, limit):
    end = time.time() + limit
    while time.time() < end and proc.poll() is None:
        if re.search(pattern, ANSI.sub('', open(log, encoding='utf-8', errors='replace').read()), re.M):
            return True
        time.sleep(0.5)
    return False


def report(case):
    pack, extra, keys, secs, about = CASES[case][:5]
    print(f'== {case}: {about} (world {pack})')
    logs = {w: parse(os.path.join(OUT, f'{case}_{w}.log')) for w in ('alone', 'join', 'host')}
    for w, (k, rows, heads, pages) in logs.items():
        text = open(os.path.join(OUT, f'{case}_{w}.log'), encoding='utf-8', errors='replace').read() if os.path.exists(os.path.join(OUT, f'{case}_{w}.log')) else ''
        if 'panicked' in text:
            print(f'   PANIC in {w}: ' + next(l for l in text.splitlines() if 'panicked' in l)[:200])
    ka, ra, ha, pa = logs['alone']
    kj, rj, hj, pj = logs['join']
    kh, rh, hh, ph = logs['host']
    if not ka or not kj:
        print(f'   keys pressed: alone {len(ka)}, joined {len(kj)}; nothing to compare')
        return
    end_a = max(ha) if ha else 0
    end_j = max(hj) if hj else 0
    sa = stretches(keys, ka, ra.get(CONTROLLED['alone'], []), ha, pa, end_a)
    sj = stretches(keys, kj, rj.get(CONTROLLED['join'], []), hj, pj, end_j)
    found = 0
    for a, j in zip(sa, sj):
        notes = differences(a, j)
        if notes:
            found += 1
            print(f"   after {a['label']}: " + '; '.join(notes))
    if len(sa) != len(sj):
        print(f'   key stretches: {len(sa)} alone, {len(sj)} joined')
    # The joiner's drawn player against the host's copy of it: the nearest host place to each drawn place.
    drawn, truth = rj.get('P2', []), rh.get('P2', [])
    if drawn and truth:
        gaps = [min(math.dist(d['at'], t['at']) for t in truth) for d in drawn]
        gaps.sort()
        print(f'   joiner drawn vs host copy: middle gap {gaps[len(gaps) // 2]:.2f}, worst {gaps[-1]:.2f} over {len(gaps)} samples')
        sd, st = {d['state'] for d in drawn}, {t['state'] for t in truth}
        if sd ^ st:
            print(f'   states only drawn on the joiner {sorted(sd - st)}, only on the host {sorted(st - sd)}')
        hero = ({d['hero'] for d in drawn}, {t['hero'] for t in truth})
        if hero[0] != hero[1]:
            print(f'   hero drawn {hero[0]}, host {hero[1]}')
    else:
        print(f'   no joiner samples ({len(drawn)} drawn, {len(truth)} on the host)')
    # The host's own player must not move while the joiner plays.
    hp1 = rh.get('P1', [])
    if hp1 and math.dist(hp1[0]['at'], hp1[-1]['at']) > 0.5:
        print(f"   the host's own player moved {math.dist(hp1[0]['at'], hp1[-1]['at']):.1f} (it had no keys)")
    if hj and hh:
        last_j, last_h = hj[max(hj)], hh[max(hh)]
        if last_j[:4] != last_h[:4]:
            print(f'   world, Neopoints, items, flags at the end: joiner {last_j[:4]}, host {last_h[:4]}')
    if found == 0:
        print('   alone and joined matched in every stretch')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--exe', default=os.path.join(ROOT, 'target', 'release', 'neopets-app.exe'))
    ap.add_argument('--list', action='store_true')
    ap.add_argument('--report', action='store_true', help='only compare the logs already there')
    ap.add_argument('cases', nargs='*')
    a = ap.parse_args()
    if a.list:
        for k, v in CASES.items():
            print(f'{k}: {v[4]}')
        return
    cases = a.cases or list(CASES)
    write_levels()
    for c in cases:
        if not a.report:
            run(a.exe, c, 'alone')
            run(a.exe, c, 'pair')
        report(c)
        sys.stdout.flush()


if __name__ == '__main__':
    main()
