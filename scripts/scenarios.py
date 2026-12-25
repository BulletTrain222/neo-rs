"""Scripted checks of behaviour against the specs, each a short headless run of the game against the user's disc.

    python scripts/scenarios.py          run them all
    python scripts/scenarios.py brendel  run those whose name holds the word

Each scenario gives the world, the switches and a test of the run's output. Add one for every bug fixed, so that it stays
fixed. They need the ISO, so they are not part of Check.cmd.
"""
import json, math, os, re, shutil, struct, subprocess, sys

repo = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
os.chdir(repo)
# NEOPETS_SCEN_EXE runs a copy instead, so the build can go on while the checks run.
exe = os.path.abspath(os.environ.get('NEOPETS_SCEN_EXE') or os.path.join('target', 'release', 'neopets-app.exe'))
env0 = {k: v for k, v in os.environ.items() if not k.startswith('NEOPETS_')}


def last_facing(out):
    rows = re.findall(r'FACING (\d+) (-?[\d.]+) (-?[\d.]+) (-?[\d.]+) clip (\d+)', out)
    return rows[-1] if rows else None


def one_return_to_1098(out):
    entered = len(set(re.findall(r'entered interior 1156 at entry record \d+ on tick (\d+)', out)))
    back = re.search(r'hero moved to locator 3 of 1098', out)
    if not back:
        return 'the hero never left 1156'
    return None if entered == 1 else f'entered 1156 {entered} times (the door at locator 3 sent him back)'


def sisters_follow(out):
    last = re.findall(r'SISTERS tick 1650: (.*)', out)
    if not last:
        return 'no sister line at tick 1650'
    zs = [float(z) for z in re.findall(r'\(-?\d+, -?\d+, (-?\d+)\)', last[0])]
    if len(zs) != 3:
        return f'not three sisters: {last[0]}'
    return None if all(z < 52 for z in zs) else f'a sister stayed in section 0: {last[0]}'


def brendel(out):
    r = last_facing(out)
    if not r:
        return 'no Brendel in the run'
    x, z = float(r[1]), float(r[2])
    ok = abs(x + 679.37) < 0.5 and abs(z - 671.60) < 0.5 and r[4] == '0'
    return None if ok else f'rests at {x}, {z}, clip {r[4]}'


def claw_after_claw(out):
    # The claw asked for on tick 740, while one runs: it starts two ticks after that one ends and lasts as long.
    began = [int(t) for t in re.findall(r'-> Claw \{ strike: \w+, hit: false \} \(hp 200\) on tick (\d+)', out)]
    ended = [int(t) for t in re.findall(r'Claw \{ strike: \w+, hit: true \} -> Idle \(hp 200\) on tick (\d+)', out)]
    runs = [(a, next((b for b in ended if b > a), None)) for a in began]
    for (a, b), (c, d) in zip(runs, runs[1:]):
        if b and d and a < 740 < b:
            return None if c == b + 2 and d - c == b - a else f'claws {a} to {b}, then {c} to {d}'
    return f'no claw ran on tick 740 with one behind it: {runs}'


def whip_after_whip(out):
    # The whip asked for on tick 650, while the one of tick 600 runs or right behind it: every whip runs whole.
    began = [int(t) for t in re.findall(r'Gnarfas .* -> Whip \{ hit: false \} .* on tick (\d+)', out)]
    ended = [int(t) for t in re.findall(r'Gnarfas Whip \{ hit: \w+ \} -> \w+ .* on tick (\d+)', out)]
    runs = [(a, next((b for b in ended if b > a), None)) for a in began if a >= 600]
    if len(runs) < 2 or runs[1][1] is None:
        return f'no two whips after tick 600: {runs}'
    (a, b), (c, d) = runs[:2]
    return None if a <= 650 < c <= b + 60 and d - c == b - a else f'whips {a} to {b}, then {c} to {d}'


def ixi_keep_moving(out):
    # Report 224: of the ticks on which a wall pushed an Ixi back while it moved, those with no
    # movement at all, and the stretches of 20 ticks or more in which one asked for steps and
    # hardly moved. One run says little, so the limits come from ten seeds each: the build before
    # the fix held still on 48 to 99 of 100 wall ticks and was stuck for up to 2294 ticks in all
    # (989 on seed 2, which this used); the builds since, on 0 to 24 and for up to 132. The enemy
    # audit of 2026-12-14 changed the order of the random draws, and seed 2's Ixi met a wall on 7
    # ticks only, so this used seed 6 (95 ticks); since the December 2026 specs, when enemies began
    # to walk round everybody, seed 6 met one on 14 and seed 13 on 178, and since the Chieftain's own
    # changes seed 13 on 11 and this used seed 19 (118, held on 5); since enemies push each other apart seed 19 on 2 and
    # this used seed 15 (113, held on 1); since ledges and jumps changed seed 15 on 6 and this uses seed 14 (509, held on
    # none). On twenty seeds of 2026-12-21, nineteen held
    # still on 0 to 27 of 100; seed 4 on 43, an Ixi on a ledge over the hero that kept losing
    # sight of him (outer 9 and 0 in turn), as one did in the build before the audit too. An archer
    # keeping its distance (outer 3 inner 5) steps straight back from the hero, so in a corner
    # it has nothing to slide along: those ticks are left out (on ten seeds they came to 0 to
    # 203 of a run in both the build before the 2026-12-06 spec review and the one after).
    rows = re.findall(r'^STUCK .* asked (\S+) made (\S+) anim \S+ outer (\d+) inner (\d+) .* timer 120\b', out, re.M)
    pushed = [(float(a), float(b)) for a, b, o, i in rows if float(a) > 0.03 and (o, i) != ('3', '5')]
    held = sum(b < 0.1 * a for a, b in pushed)
    if len(re.findall('^STUCK ', out, re.M)) < 5000 or len(pushed) < 40:
        return f'the Ixi barely fought or never met a wall ({len(pushed)} ticks at one)'
    if held * 10 > len(pushed) * 3:
        return f'held still on {held} of {len(pushed)} ticks at a wall'
    runs, stuck = {}, 0
    for t, who, a, b in re.findall(r'^STUCK (\d+) (\d+) .*? asked (\S+) made (\S+) ', out, re.M):
        t, a, b = int(t), float(a), float(b)
        if a > 0.03 and b < 0.25 * a:
            runs.setdefault(who, [t, t])[1] = t
        elif who in runs and (a > 0.03 or t - runs[who][1] > 10):
            first, last = runs.pop(who)
            stuck += (last - first) * (last - first >= 20)
    stuck += sum(l - f for f, l in runs.values() if l - f >= 20)
    return None if stuck <= 200 else f'stuck for {stuck} ticks in stretches of 20 or more'


def clear_of_pole(out):
    rows = re.findall(r'pos \(\s*(-?[\d.]+)\s+-?[\d.]+\s+(-?[\d.]+)\)', out)
    if not rows:
        return 'no positions in the run'
    nearest = min(((float(x) + 526.6) ** 2 + (float(z) - 623.0) ** 2) ** 0.5 for x, z in rows)
    return None if nearest >= 3.1 else f'hero came within {nearest:.2f} of the pole'


def players_apart(tick, least):
    def test(out):
        m = re.search(r'COOP %d p2 \(([-\d.]+), [-\d.]+, ([-\d.]+)\).*\| p1 \(([-\d.]+), [-\d.]+, ([-\d.]+)\)' % tick, out)
        if not m:
            return 'no COOP line on tick %d' % tick
        x2, z2, x1, z1 = map(float, m.groups())
        d = ((x2 - x1) ** 2 + (z2 - z1) ** 2) ** 0.5
        return None if d >= least else 'players %.2f apart, wanted %.2f or more' % (d, least)
    return test


def rose_runs(out):
    # Rose covers the ring (locators 23 to 35) at the run of movement type 2: 9 units or more in half a second.
    at = [tuple(map(float, m)) for m in re.findall(r'walk Rose of 842 .*?: at \((-?[\d.]+), (-?[\d.]+)\)', out)]
    far = sum(1 for a, b in zip(at, at[1:]) if math.hypot(b[0] - a[0], b[1] - a[1]) > 5.0)
    return None if len(at) > 20 and far > 0.8 * (len(at) - 1) else f'{far} of {len(at) - 1} half seconds were run'


def rose_laps(out):
    # Rose's legs from point to point of the ring, sampled every 10 ticks: with no detour the longest takes 90.
    at = [(int(t), p) for t, p in re.findall(r'walk Rose of 842 tick (\d+).*? to (\([^)]*\))', out)]
    turns = [b[0] for a, b in zip(at, at[1:]) if a[1] != b[1]]
    longest = max((b - a for a, b in zip(turns, turns[1:])), default=9999)
    return None if len(turns) >= 40 and longest <= 120 else f'{len(turns)} legs, the longest {longest} ticks'


def quiet_after_quit(out):
    # The Ixi marching cues (bank 373) play before Quit and none is left once the title scene runs.
    if 'Quit on tick 400' not in out:
        return 'no Quit'
    before, after = out.split('Quit on tick 400', 1)
    lines = re.findall(r'VOICES tick \d+ [^\n]*', after)
    if '"373:17 ' not in before:
        return 'no Ixi march before Quit'
    if len(lines) < 5:
        return f'{len(lines)} voice lines after Quit'
    bad = sum('"373:' in l for l in lines)
    return f'{bad} of {len(lines)} voice lines after Quit have an Ixi cue' if bad else None


def camera_back(out):
    # The follow camera's distance from the hero's focus on the first tick after the last scripted camera, and 100 ticks on.
    at = [(float(d), on == 'true') for d, on in re.findall(r'^EYE \d+ .*? polar \[([\d.]+), .* scene (true|false)$', out, re.M)]
    last = max((i for i, (_, on) in enumerate(at) if on), default=None)
    if last is None or last + 101 >= len(at):
        return 'no scripted camera, or the run ends too soon after it'
    near = min(at[last + 1][0], at[last + 101][0])
    return None if near > 8.0 else f'the camera is {near:.2f} from the hero after the scene'


def scene_starts(n):
    # How many times a scripted camera takes the view (NEOPETS_TRACE_EYE=1).
    def test(out):
        on = [int(t) for t, a, b in re.findall(r'^EYE (\d+) .* scene (true|false)\n(?=(?:(?!EYE ).*\n)*EYE \d+ .* scene (true|false)$)', out, re.M) if (a, b) == ('false', 'true')]
        return None if len(on) == n else f'{len(on)} scenes, not {n} (ticks {on})'
    return test


def looks_at(x, y, z, within=10.0):
    # The scripted camera's last view (SCENEVIEW) points at (x, y, z), within that many degrees.
    def test(out):
        seen = re.findall(r'^SCENEVIEW (\d+) eye ([-\d.]+),([-\d.]+),([-\d.]+) along ([-\d.]+),([-\d.]+),([-\d.]+)$', out, re.M)
        if not seen:
            return 'no scripted camera'
        v = [float(n) for n in seen[-1][1:]]
        to, f = [x - v[0], y - v[1], z - v[2]], v[3:]
        size = lambda a: sum(n * n for n in a) ** 0.5
        angle = math.degrees(math.acos(max(-1.0, min(1.0, sum(a * b for a, b in zip(to, f)) / (size(to) * size(f))))))
        return None if angle <= within else f'the camera looks {angle:.0f} degrees past it'
    return test


def knight_waits(out):
    # 1247's Death Knight: hidden in his coffin (clip 9) from tick 2 on.
    clips = {c for t, c in re.findall(r'^ *FACING (\d+) .* clip (-?\d+) world 1247', out, re.M) if int(t) > 1}
    return None if clips == {'9'} else f'his clips are {sorted(clips)}'


def knight_dodges(out):
    # 1247's Death Knight against a swing every 60 ticks: he defends at least five times, and every dodge (clips 138 to
    # 140) runs to its end (75 ticks or more) or until a later swing starts a new defence. That can come once the
    # defence hold (row 0xE0) has run out (SPEC-0038 Melee defence: only outer 10 and the barred sequencer states bar
    # the check, not the dodge); the dodge that ended on the tick it began (report 242) is what this catches.
    entries = [int(t) for t in re.findall(r'defence: Death Knight enters outer [57] \(swing class \S+\) on tick (\d+)', out)]
    runs, last = [], None
    for t, c in ((int(a), int(b)) for a, b in re.findall(r'^ *FACING (\d+) .* clip (-?\d+) world 1247', out, re.M)):
        if c in (138, 139, 140):
            runs = runs[:-1] + [(runs[-1][0], t)] if last == t - 1 else runs + [(t, t)]
            last = t
    cut = [(a, b) for a, b in runs if b - a + 1 < 75 and b + 1 not in entries]
    lengths = [b - a + 1 for a, b in runs]
    return None if len(entries) >= 5 and runs and not cut else f'{len(entries)} defences, dodges of {lengths} ticks, cut short {cut}'


def shut_out(out):
    # 1249's archers behind the closed gate (object 10): it stops their shots, and none reaches the hero after it has shut (tick 800).
    met = [int(t) for t in re.findall(r'hero took \d+ \(a shot\) on tick (\d+)', out) if int(t) > 800]
    stopped = len(re.findall(r'shot stopped at .* by object 10$', out, re.M))
    return None if stopped > 5 and not met else f'{stopped} shots stopped by the gate, hits on ticks {met}'


def shield_shows(out):
    # Report 247: Roberta's guard with shield 176 makes her shield effect (762), started on its 13th pass; it ends with the guard.
    seen = re.findall(r'\[fx\] tick (\d+): shield (Some\(\((\d+), \d+\)\)|None) passes (\d+) live (\w+)', out)
    on = [int(t) for t, _, i, n, live in seen if i == '762' and n == '13' and live == 'true']
    off = [int(t) for t, w, *_ in seen if w == 'None' and on and int(t) > on[0]]
    return None if on and off else f'shield lines {seen[:6]}'


def coop_difficulty(out):
    # This build's optional co-op difficulty (Auto, two players in local co-op): Gnarfas's full
    # health is the disc's +85%, his hits +10% (whole points, the fractions carried per player),
    # and the switch to Normal on tick 2000 keeps his share of health and ends the scaling.
    up = re.search(r'DIFFICULTY tick \d+: Gnarfas id \d+ 2 players: full (\d+) -> (\d+) \(disc (\d+)\)', out)
    if not up:
        return 'Gnarfas was not scaled for two players'
    new, disc = int(up[2]), int(up[3])
    if new != round(disc * 1.85):
        return f'full health {new} for disc health {disc}'
    hits = [(float(a), float(b)) for t, a, b in re.findall(r'DIFFICULTY hit tick (\d+): ([\d.]+) x 1\.1 -> ([\d.]+)', out) if int(t) < 2000]
    if len(hits) < 3:
        return f'{len(hits)} scaled hits'
    base, got = sum(a for a, _ in hits), sum(b for _, b in hits)
    if not all(a <= b <= a * 1.1 + 1 for a, b in hits) or abs(got - base * 1.1) > 2:
        return f'hits {hits}'
    down = re.search(r'DIFFICULTY tick 2000: Gnarfas id \d+ 1 players: full (\d+) -> (\d+) \(disc \d+\), hp (\d+) -> (\d+)', out)
    if not down:
        return 'no switch to Normal on tick 2000'
    f0, f1, h0, h1 = map(int, down.groups())
    if f1 != disc or abs(h1 / f1 - h0 / f0) > 0.01:
        return f'the switch made {h0}/{f0} {h1}/{f1}'
    late = [t for t in re.findall(r'DIFFICULTY hit tick (\d+)', out) if int(t) >= 2000]
    return f'hits scaled after the switch to Normal (ticks {late})' if late else None


def king_bar(out):
    # Report 250: a hit on the Werelupe King shows him in the monster health bar.
    bars = re.findall(r'BARS tick (\d+): player 1 \(Some\(\d+\), "Werelupe King", (\d+)\)', out)
    hits = re.findall(r'hit the Werelupe King|Werelupe King .* -> Flinch', out)
    return None if bars else f'no bar for the King ({len(hits)} hits seen)'


def dodger_listed(out):
    # Report 252: a Minion Wizard dodging Roberta's shots (outer 5 or 6) stays on her target list.
    rows = re.findall(r'LOCKWHY tick (\d+): Minion Wizard id (\d+) d ([\d.]+) .*?outer Some\(\((\d+), (\d+)\)\).*?\| lock \S+ targets (\[.*?\])$', out, re.M)
    dodging = [(t, i, targets) for t, i, d, _, outer, targets in rows if outer in ('5', '6') and float(d) < 30]
    gone = [(t, i, targets) for t, i, targets in dodging if f'({i},' not in targets]
    return None if dodging and not gone else f'dodging samples {dodging[:4]}, off the list {gone[:4]}'


def otto_still(out):
    # Report 253: walking into Otto the Old Miner beside his rocks never moves him.
    pts = [(float(x), float(z)) for x, z in re.findall(r'FACING \d+ (-?[\d.]+) (-?[\d.]+) ', out)]
    if len(pts) < 600:
        return f'{len(pts)} Otto lines'
    moved = max(math.hypot(x - pts[0][0], z - pts[0][1]) for x, z in pts)
    return None if moved < 0.01 else f'Otto moved {moved:.2f}'


def otto_violet(out):
    # Report 254: in the occupied mines (flags 216 and 57) Otto's block loads with the colour override and its draw mask.
    skin = re.search(r'SKIN "Otto the Old Miner" of pack 822 slot \d+: selector Some\(4\), override true', out)
    mask = re.search(r'rig Otto the Old Miner.*?draw mask 0x80000000: 15 parts', out, re.S)
    return None if skin and mask else f'skin line {bool(skin)}, override mask {bool(mask)}'


def cart_voices(out):
    # Report 259: each cart voice of sound 14 is at its cart's centre now (the voice follows it).
    seen = re.findall(r'^CARTSOUND tick \d+ object \d+: voice ([\d.]+) from', out, re.M)
    if len(seen) < 3:
        return f'only {len(seen)} cart voices seen'
    off = [d for d in seen if float(d) > 0.01]
    return None if not off else f'{len(off)} of {len(seen)} voices away from their carts'


def bucket_pair(out):
    # Report 260: buckets 95 and 103 share a rest point; spread half a loop apart they stand about 96 apart.
    y = dict(re.findall(r'^OBJLOC tick 0 world 864 obj (95|103): .* centre Some\(\[[-\d.]+, ([-\d.]+), ', out, re.M))
    if len(y) < 2:
        return 'no bucket centres'
    d = abs(float(y['103']) - float(y['95']))
    return None if 90.0 <= d <= 100.0 else f'buckets 95 and 103 stand {d:.1f} apart'


def jurgin_rides(out):
    # Report 261: Mayor Jurgin comes down with the lift floor before his walk starts.
    walk = re.search(r'entity walks \[43\]', out)
    before = out[:walk.start()] if walk else out
    ys = [float(y) for y in re.findall(r'char Mayor Jurgin 864 entity Some\(43\) at \([-\d.]+, ([-\d.]+), ', before)]
    if not ys:
        return 'no Jurgin samples before the walk'
    return None if min(ys) <= 49.0 else f'Jurgin stays at {min(ys):.1f} or above until his walk'


def ixi_meshes(out):
    # Report 255: the Dark Ixi that come near the hero at the report's place keep off mesh 17's triangle 12, whose three
    # equal corners hold every point (they hold mesh 20 there, the closest by height).
    seen = re.findall(r'^ENEMYMESH tick \d+ Dark Ixi \w+ at .* mesh Some\((\d+)\) kind Some\(\d\) triangle Some\(\((\d+),', out, re.M)
    if len(seen) < 3:
        return f'only {len(seen)} Ixi samples near the hero'
    bad = sum(1 for m in seen if m == ('17', '12'))
    return None if bad == 0 else f'{bad} of {len(seen)} samples on mesh 17 triangle 12'


def own_trails(*named):
    # Report 237: the swing trails by holder. Tor has one, and of the enemies that strike only the named (those whose clip lists start one).
    def test(out):
        held = set(re.findall(r'step [\d.]+ \d+ of ([^;\n]+?)(?: clip \d+)?(?=;|$)', '\n'.join(re.findall(r'trails on tick .*', out)), re.M)) - {'let go'}
        struck = set(re.findall(r'^ATK strike "([^"]+)"', out, re.M))
        if 'hero' not in held or not struck:
            return f'the hero has no trail, or nobody struck ({held}, {struck})'
        wrong = held - {'hero'} - set(named)
        missing = set(named) - held
        return f'trails of {sorted(wrong)}, none of {sorted(missing)}' if wrong or missing else None
    return test


def card_row(path, row=1):
    # Save `row` of the game folder on a memory card image, read by the public card layout (a
    # second reader, so the writer is not only checked against itself): keys A, B, C and the place.
    raw = open(os.path.join(repo, path), 'rb').read()
    cluster = lambda c: b''.join(raw[528 * p:528 * p + 512] for p in (2 * c, 2 * c + 1))
    word = lambda b, o: struct.unpack_from('<I', b, o)[0]
    sb = cluster(0)
    assert sb[:28] == b'Sony PS2 Memory Card Format ' and len(raw) == 8650752, 'not a card'

    def chain(c, size):
        out = b''
        while len(out) < size:
            assert c != 0xFFFFFFFF, 'a chain ends early'
            out += cluster(word(sb, 0x34) + c)
            fat = cluster(word(cluster(word(sb, 0x50)), 4 * (c // 256)))
            c = word(fat, 4 * (c % 256))
            assert c >> 31, 'a chain runs into a free cluster'
            c = c if c == 0xFFFFFFFF else c & 0x7FFFFFFF
        return out[:size]

    def names(d):
        return {d[k + 0x40:k + 0x60].split(b'\0')[0].decode(): (word(d, k + 4), word(d, k + 0x10)) for k in range(0, len(d), 512)}

    top = names(chain(0, 512 * word(cluster(word(sb, 0x34)), 4)))
    n, first = top['BASCUS-97367-0']
    files = names(chain(first, 512 * n))
    assert list(files) == ['.', '..', 'icon.sys', 'BASCUS-97367-0', 'icon1.ico', 'savegame.01'], files
    size, first = files['savegame.01']
    save = chain(first, size)
    assert size == 0xC400
    at = (row - 1) * 0x3100
    return struct.unpack_from('<3i', save, at + 0x24), struct.unpack_from('<3f', save, at)


def on_card(path, place, row=1):
    # That save of the card starts at that place (x, y, z), its world known and key C empty.
    def test(out):
        try:
            keys, at = card_row(path, row)
        except (AssertionError, KeyError, OSError, struct.error) as e:
            return f'the card: {e!r}'
        near = all(abs(a - b) < 0.5 for a, b in zip(at, place))
        return None if near and keys[0] >= 0 and 0 <= keys[1] < 0xFFFF and keys[2] == -1 else f'the card has keys {keys} at {at}'
    return test


def rope_with_sword(out):
    # Report 278: Tor with a sword, aim mode on anchor 2 of 956, presses C (R2, also the attack button) on tick 205: the press
    # goes to the rope (state 27) at once, not into a swing, and the rope pulls him up beside the anchor (height 34.7).
    rows = [(int(t), float(y), int(st)) for t, y, st in re.findall(r'^ *(\d+) pos \( *\S+ +(\S+) +\S+\) state +(\d+)', out, re.M)]
    first = next((t for t, y, st in rows if st == 27), None)
    top = max((y for t, y, st in rows if st == 27), default=None)
    swung = [t for t, y, st in rows if st == 13 and 205 <= t <= 215]
    return None if first is not None and first <= 207 and top is not None and top > 25 and not swung else f'rope state from tick {first}, highest {top}, swing ticks {swung[:3]}'


def rope_let_go(out):
    # Reports 286 and 287: the Rope Gun (model 575) is drawn in the hand in state 27, the hang at the rope's end (phase 4)
    # offers Let go (label 20), and Square on tick 560 lets go (state 1).
    rope = re.findall(r'^ *rope phase Some\((\d)\) prompt (\S+) held \[([^\]]*)\]', out, re.M)
    held = sum('575' in h for _, _, h in rope)
    prompt = any(ph == '4' and pr == 'Some(20)' for ph, pr, _ in rope)
    rows = [(int(t), int(st)) for t, st in re.findall(r'^ *(\d+) pos \(.*?\) state +(\d+)', out, re.M)]
    after = [st for t, st in rows if t >= 570]
    return None if held > 20 and prompt and after and 27 not in after else f'{len(rope)} rope ticks, gun drawn on {held}, let go prompt {prompt}, states after the press {sorted(set(after))}'


def charm_trigger_off(out):
    # Report 290: a save made in 706 with flag 248 and Illusen's Charm (item 14), loaded: 706's Init sees the charm, so its
    # trigger 0 ("Don't you think we might need Illusen's Charm...") is not registered; triggers 1 and 2 are.
    m = re.search(r'loaded slot 4: world (\d+), .*script triggers \[([^\]]*)\]', out)
    if not m:
        return 'the slot did not load'
    got = [int(x) for x in m.group(2).split(',') if x.strip()]
    return None if m.group(1) == '706' and 0 not in got and 1 in got else f'world {m.group(1)}, triggers {got}'


def guild_faces_marl(out):
    # Reports 296 to 298: in 1017's opening scene each guildsman's own talk target is Guildmaster Marl, so while speaking
    # it turns to him (rate 0.3), not to the hero; Marl turns to entity 1 and then entity 3 for his lines.
    rows = re.findall(r'^TALKFACE tick (\d+) (.+?) own target (\w+) faces it (\S+) faces the hero (\S+)', out, re.M)
    guild = {}
    for t, name, own, it, hero in rows:
        if name.startswith('Guildsman') and own == 'true':
            guild[name] = max(guild.get(name, -2.0), float(it))
    marl = [float(it) for t, name, own, it, hero in rows if 'Marl' in name and own == 'true']
    ok = len(guild) >= 3 and all(v > 0.95 for v in guild.values()) and marl and max(marl) > 0.95
    return None if ok else f'{len(rows)} talk ticks; best facing to the target by guildsman {guild}, Marl {max(marl, default=None)}'


def petpet_follows_down(out):
    # Report 299: the hero, with a kind 7 petpet, stands on 986's trapdoor floor (object 7, height 143.4) when it gives
    # way; MoveHero puts him at the pit's bottom (101.8). The petpet has no edge guard (it falls through the opened floor)
    # and its bumped recovery brings it near him, so it does not stay on the floor above, where the horizontal feed test
    # still reached it. Its height on tick 600 must be near the hero's.
    m = re.search(r'^PETSTEP tick 600 state \d+ at \(\S+, (\S+), \S+\) hero \(\S+, (\S+), \S+\)', out, re.M)
    if not m:
        return 'no petpet line on tick 600'
    pet, hero = float(m.group(1).rstrip(',')), float(m.group(2).rstrip(','))
    return None if abs(pet - hero) < 2.0 and hero < 110.0 else f'petpet at height {pet}, hero at {hero}'


def gelert_on_floor(out):
    # Reports 276 and 277: 985's Gelert Assassin dodging Roberta's shots stays on walk mesh 0 at the arena's floor height.
    # How often he dodges varies: a world loaded in the background arrives on another tick from run to run.
    dodges = len(re.findall(r'Gelert Assassin \S+ -> DodgeMissile', out))
    rows = [(int(t), m, float(y)) for t, m, y in re.findall(r'gelerts on tick (\d+): \[id \d+ entity Some\(0\) [^]]*walker (\S+) at \(\S+, (\S+),', out)]
    late = [(t, m, y) for t, m, y in rows if t >= 900]
    off = [(t, m, y) for t, m, y in late if m != 'Some(Some(0))' or abs(y - 121.4) > 0.5]
    return None if dodges >= 1 and late and not off else f'{dodges} dodges, {len(late)} samples, off the floor or mesh {off[:4]}'


def sw_wall_holds(out):
    # Report 279: walked straight at 985's south-west sealing wall (gate 2, face normal about
    # (0.423, 0, 0.906) through (-656.19, -568.09)), the hero stays the body radius in front of it.
    rows = [(int(t), float(x), float(z)) for t, x, z in re.findall(r'^\s*(\d+) pos \(\s*(\S+)\s+\S+\s+(\S+)\)', out, re.M)]
    side = [(t, 0.423 * (x + 656.19) + 0.906 * (z + 568.09)) for t, x, z in rows if t > 905]
    held = sum(1 for _, d in side if d < 1.3)
    low = min((d for _, d in side), default=None)
    return None if low is not None and low > 1.1 and held >= 100 else f'closest {low}, {held} ticks at the wall'


def vine_wall_holds(out):
    # Reports 301 and 302: walked east along 986's walkway at the vine wall (climb panel 7, its face at
    # x about 971.3; on this line the grab refuses, u = 6.35 past 6.2), the hero is held the body radius in
    # front of it and does not walk past it and fall.
    rows = [(int(t), float(x), float(y), int(st)) for t, x, y, st in re.findall(r'^\s*(\d+) pos \(\s*(\S+)\s+(\S+)\s+\S+\) state +(\d+)', out, re.M)]
    late = [(x, y, st) for t, x, y, st in rows if t >= 90]
    held = sum(1 for x, y, st in late if 970.3 < x < 971.1 and abs(y - 157.69) < 0.2)
    falls = sorted({st for _, _, st in late if st in (30, 37, 4, 5)})
    return None if late and held >= 60 and not falls and max(x for x, _, _ in late) < 971.1 else f'{held} ticks at the wall, furthest x {max((x for x, _, _ in late), default=None)}, fall states {falls}'


def keeps_705_back_in_986(out):
    # Report 314: the Black Knight's defeat replaces the exterior with 986 by script; only E is released
    # (SPEC-0006 Exterior replacement), so 705, streamed into T in the arena, is still the other world.
    worlds = re.findall(r'WORLDS \(SPEC-0006\): current (\d+) \(\w+\), other (none|\d+)', out)
    if not worlds:
        return 'no WORLDS lines'
    arena = any(c == '989' and o == '705' for c, o in worlds)
    cur, other = worlds[-1]
    return None if arena and cur == '986' and other == '705' else f'arena with 705 {arena}; last: current {cur}, other {other}'


def keeps_705_through_990s_door(out):
    # Reports 326 and 327 (R-0315): 990's door 0 is a paired replacement with 986 that releases T
    # too; 986's cells name 705 (the byte at cell record +0x18), so the pending step streams it back.
    if not re.search(r'door 0: replacing the exterior with 986', out):
        return 'door 0 did not replace the exterior with 986'
    worlds = re.findall(r'WORLDS \(SPEC-0006\): current (\d+) \(\w+\), other (none|\d+)', out)
    if not worlds:
        return 'no WORLDS lines'
    cur, other = worlds[-1]
    return None if cur == '986' and other == '705' else f'last: current {cur}, other {other}'


def fyora_waits_for_the_scene(out):
    # Report 410: with flag 322 the 1428 filter never streams record 1, the Darkest Faerie, in
    # (SPEC-0041 1428 Init), so Queen Fyora's controller waits and no orb flies until the
    # boss-room return activates her after movie 55; then the duel starts.
    m = re.search(r'movie 55 played \(trace\) on tick (\d+)', out)
    if not m:
        return 'movie 55 never played'
    first = re.search(r'entities of region 1428 in slot 255: (\[[^\n]*\])', out)
    if not first or 'Darkest Faerie' in first.group(1):
        return f'the first 1428 stream: {first.group(1) if first else "none"}'
    before = out[:m.start()]
    if re.search(r'orb flight effect \d+|Queen Fyora state 0 -> 3|Darkest Faerie code', before):
        return 'the duel ran before movie 55'
    return None if re.search(r'orb flight effect \d+ \(duel slot \d\)', out[m.end():]) else 'no orb after the return'


def duel_runs_free(out):
    # Report 411: the boss-room return's two MoveEntity calls pass CTL 1 (SPEC-0041 1428; SPEC-0030
    # row 112), so neither is held after it: both controllers run (Queen Fyora's states and the
    # Darkest Faerie's codes change) and orbs fly.
    m = re.search(r'movie 55 played \(trace\) on tick (\d+)', out)
    if not m:
        return 'movie 55 never played'
    after = out[m.end():]
    chars = [l for l in re.findall(r'CHARACTERS [^\n]*', after) if 'Darkest Faerie [' in l]
    if not chars:
        return 'no CHARACTERS line with the Darkest Faerie after the return'
    held = [l for l in chars if 'held]' in l]
    if held:
        return f'{len(held)} of {len(chars)} lines show a held character'
    fyora = len(re.findall(r'Queen Fyora state \d+ -> \d+', after))
    faerie = len(re.findall(r'Darkest Faerie code \d+ -> \d+', after))
    orbs = len(re.findall(r'orb flight effect \d+ \(duel slot \d\)', after))
    return None if fyora >= 3 and faerie >= 3 and orbs >= 3 else f'after the return: {fyora} Fyora states, {faerie} Faerie codes, {orbs} orbs'


def switch_columns_add_faintly(out):
    # Reports 413 and 414: the switch columns' effect models (1701 to 1703: the glow column, model 1,
    # the bolt, model 2, and the sparkles, model 4, all ALPHA 0x48) take the display-space add with
    # the clamped colour scale (pass1::effect_add), and the glow runs at scale alpha 0.17.
    for model in (1, 2, 4):
        if not re.search(r'effect model %d slot \d+: Some\(1\) parts\n  part 0: [^\n]*alpha Some\("0x48"\) [^\n]*display-space add true' % model, out):
            return f'effect model {model} is not drawn with the display-space add'
    fx = re.findall(r'fx models on tick \d+: [^\n]*', out)
    if not fx:
        return 'no fx models line'
    glows = re.findall(r'1:\d+ \[[\d.]+, [\d.]+, [\d.]+, 0\.17\] at \[-49\.0, 16\.5, -3(?:20\.3|25\.4|30\.5)\]', fx[-1])
    return None if len(glows) >= 3 else f'{len(glows)} switch glows at scale alpha 0.17 in the last fx models line'


def fyora_rig_whole(out):
    # Report 412: Queen Fyora's record names sub-part skeleton 0 with table -1; the family is still
    # bound (SPEC-0005 Lookup miss: no table gives clip 0), so main, sub-part and face fill her
    # 56-bone mesh skeleton and her face joints are skin bones 42 to 55. Every rig of the chamber
    # (Fyora, the Darkest Faerie, the Minion Warriors) adds up to its bone table.
    rigs = re.findall(r'rig ([^:\n]*): scale set -?\d+, bones (\d+), families \(role, skeleton, joints\) (\[[^\n]*?\]), tree roles', out)
    if not any(name == '' for name, _, _ in rigs) or not any(name == 'Darkest Faerie' for name, _, _ in rigs):
        return f'rigs seen: {sorted({n for n, _, _ in rigs})}'
    for name, bones, fams in rigs:
        joints = [int(j) for j in re.findall(r'\(\d+, -?\d+, (\d+)\)', fams)]
        if sum(joints) != int(bones):
            return f'{name or "Queen Fyora"}: families {fams} for {bones} bones'
    fyora = next(f for n, _, f in rigs if n == '')
    return None if fyora.startswith('[(0, 0, 33), (1, 0, ') else f'Queen Fyora: families {fyora}'


def spin_glow_ends(out):
    # Reports 275 and 310: Roberta's spin glow 242 is a continuous emitter; it is stopped when the
    # spin ends (SPEC-0034 3.17, like the leap glow of SPEC-0036 Timed glow), so no 242 spawner is
    # left in the listings after it (it was released alone and ran on at the spot for ever).
    if 'glow Some((242' not in out:
        return 'no spin glow started'
    lists = re.findall(r'spawners by effect \[([^\]]*)\]', out)
    if not lists:
        return 'no spawner listings'
    seen = [('242:' in l) for l in lists]
    if not any(seen):
        return 'no 242 spawner listed during the spin'
    last = max(i for i, v in enumerate(seen) if v)
    left = len(lists) - 1 - last
    return None if left >= 3 else f'242 still listed {len(lists) - 1 - last} listings before the end: {lists[last]}'


def rope_ends_by_the_anchor(out):
    # Report 305: the Rope Gun at 956's anchor 2 (-720.7, 34.7, -838.2) reels the hero up and the hang
    # (phase 4, SPEC-0033 State 27) leaves him beside the post under it, not hanging 6 units away.
    rows = [(int(t), float(x), float(y), float(z), int(st)) for t, x, y, z, st in re.findall(r'^\s*(\d+) pos \(\s*(\S+)\s+(\S+)\s+(\S+)\) state +(\d+)', out, re.M)]
    hang = any(re.search(r'^ *rope phase Some\(4\)', out, re.M) for _ in [0])
    end = [r for r in rows if r[0] >= 480]
    if not end:
        return 'no rows'
    t, x, y, z, st = end[-1]
    d = ((x + 720.7) ** 2 + (z + 838.2) ** 2) ** 0.5
    return None if hang and st == 27 and d < 2.5 and y > 26.5 else f'hang {hang}, state {st}, {d:.2f} from the anchor at height {y:.2f}'


def gelert_slip_untouched(out):
    # Report 281: swings that touch the Gelert Assassin while it cannot be hit (the slip among them) reach
    # no hit; only hits in its hittable states reach its controller.
    slips = len(re.findall(r'GELERTPASS a swing touched the Gelert Assassin in Slip', out))
    bad = re.findall(r'GELERTHIT .*\(hittable false\).*', out)
    hits = len(re.findall(r'GELERTHIT .*\(hittable true\)', out))
    return None if slips >= 10 and hits >= 1 and not bad else f'{slips} slip touches, {hits} hits, unhittable hits {bad[:3]}'


def arc_beam_hits(out):
    # Reports 280 and 282: a hero standing in the light arc's path is hit by the beam between the balls,
    # which ends the loop before its 200 ticks (the balls alone diverge from him).
    starts = {int(t): 0 for t in re.findall(r'Gelert Assassin LightArc\(1\) -> LightArc\(2\) .* on tick (\d+)', out)}
    ends = [int(t) for t in re.findall(r'Gelert Assassin LightArc\(2\) -> LightArc\(3\) .* on tick (\d+)', out)]
    loops = [e - max(s for s in starts if s < e) for e in ends if any(s < e for s in starts)]
    return None if loops and all(n < 200 for n in loops) else f'arc loops {loops}'


def rainbow_sparkles(out):
    # R-0310 (b): the sparkles 429 start on the tick after the dash's first step and stop on the tick after
    # its end clip starts, whatever the visiting order (it is drawn from the shared random stream).
    t0 = re.search(r'Gelert Assassin Slip\(2, Rainbow\) -> Rainbow\(0\) .* on tick (\d+)', out)
    t8 = re.search(r'Gelert Assassin Rainbow\(7\) -> Rainbow\(8\) .* on tick (\d+)', out)
    if not (t0 and t8):
        return f'dash start {bool(t0)}, end clip {bool(t8)}'
    a, b = int(t0.group(1)) + 1, int(t8.group(1)) + 1
    on = re.search(rf'rainbow sparkles 429 on him from tick {a}\b', out)
    off = re.search(rf'rainbow sparkles 429 stopped on tick {b}\b', out)
    return None if on and off else f'sparkles from {a}: {bool(on)}, stopped on {b}: {bool(off)}'


def one_hit_falls(out):
    # The one-hit cheat: the first sword hit that lands takes all 800 of the Gelert Assassin's health (no
    # partial damage ever shows), and he dies after it. Swings he dodges (Idle -> DodgeMelee) count for
    # nothing; how many come first depends on his random picks.
    rows = [(int(h), int(t)) for h, t in re.findall(r'Gelert Assassin .*? -> .*? \(hp (\d+), pattern \d+\) on tick (\d+)', out)]
    zero = [t for h, t in rows if h == 0]
    if not zero:
        return 'his health never reached 0'
    t = zero[0]
    if not re.search(rf'GELERTHIT .*\(hittable true\) for 1000000 on tick {t}\b', out):
        return f'no counted sword hit on tick {t}, when his health reached 0'
    partial = sorted({h for h, _ in rows if 0 < h < 800})
    if partial:
        return f'partial health {partial}'
    return None if re.search(r'Gelert Assassin \w+ -> Death \(hp 0, ', out) else 'no death'


def heal_aura_stops(out):
    # Reports 284 and 285: the heal aura 428 runs in healing phases 0 and 1 and is stopped when phase 3 starts.
    rows = [(st, int(n)) for st, n in re.findall(r'gelert tick \d+: .* state (\S+) aura spawners (\d+)', out)]
    during = [n for st, n in rows if st in ('Heal(0)', 'Heal(1)')]
    after = [n for st, n in rows if st not in ('Heal(0)', 'Heal(1)')]
    healed = re.search(r'Gelert Assassin Heal\(1\) -> Heal\(3\)', out)
    return None if healed and during and min(during) > 0 and after and max(after) == 0 else f'healed {bool(healed)}, during {during}, after max {max(after, default=None)}'


def count(pattern, want):
    def test(out):
        n = len(re.findall(pattern, out))
        return None if n == want else f'{n} matches of {pattern!r}, wanted {want}'
    return test


def has(pattern):
    def test(out):
        return None if re.search(pattern, out) else f'no match of {pattern!r}'
    return test


def lacks(pattern):
    def test(out):
        return f'a match of {pattern!r}' if re.search(pattern, out) else None
    return test


def both(a, b):
    def test(out):
        return a(out) or b(out)
    return test


# Part 56 (building kits): a small house of one disc world's kit pieces (Market Town's, --level-catalog kit 684), each
# `solid box`: a plain wall 9.2 long, 9 high and 0.8 thick (along its own x), a floor and a tiled roof, stretched to
# cover it. Two walls with a door gap of KIT_GAP between them at the front (z below 0), one stretched across the back,
# one turned a quarter at each side; the floor on the ground (a tray: its tile is at its box's bottom, so the hero
# steps up onto its box's top), the roof on the walls.
KIT_PACK = 684
KIT_WALL = (0, 2095760, 0, 9.2, 9.0, 0.8)
KIT_FLOOR = (0, 1881072, 4, 16.1, 0.4, 16.1)
KIT_ROOF = (0, 909728, 0, 23.2, 5.8, 23.2)
KIT_GAP = 3.5
# Report 395: a boulder of Illusen's Glade (--level-scenery 706 kits: a rock about 10.1 x 4.8 x 9.9), and its width.
ROCK = (706, 0, 511584, 0, 10.1)


def kit_house():
    """The house's lines, and its faces: the back wall's inner face (z), the side walls' inner and outer faces (x, either
    side) and the front wall's outer face (z)."""
    (wt, wl, wp, w, h, t), (ft, fl, fp, fx, fy, fz), (rt, rl, rp, rx, ry, rz) = KIT_WALL, KIT_FLOOR, KIT_ROOF
    width, depth = 2 * w + KIT_GAP, w
    r = lambda v: f'{v:.3f}'.rstrip('0').rstrip('.')
    def add(i, piece, x, y, z, turn=0, size=None):
        s = '' if size is None else f' size {r(size[0])} {r(size[1])} {r(size[2])}'
        return f'add {i} scenery {KIT_PACK} {piece[0]} {piece[1]} {piece[2]} at {r(x)} {r(y)} {r(z)} turn {turn} 0 0{s} solid box'
    lines = ['name "Kit house"', 'start at 0 0 -20',
             add(1, (wt, wl, wp), -(KIT_GAP + w) / 2, 0, -depth / 2),
             add(2, (wt, wl, wp), (KIT_GAP + w) / 2, 0, -depth / 2),
             add(3, (wt, wl, wp), 0, 0, depth / 2, 0, (width / w, 1, 1)),
             add(4, (wt, wl, wp), -width / 2, 0, 0, 90),
             add(5, (wt, wl, wp), width / 2, 0, 0, 90),
             add(6, (ft, fl, fp), 0, 0, 0, 0, (width / fx, 1, depth / fz)),
             add(7, (rt, rl, rp), 0, h, 0, 0, ((width + 2) / rx, 1, (depth + 2) / rz))]
    return '\n'.join(lines), {'back': depth / 2 - t / 2, 'side_in': width / 2 - t / 2, 'side_out': width / 2 + t / 2, 'front_out': -depth / 2 - t / 2, 'width': width}


# The level editor's checks (docs/LEVEL-EDITOR.md) read their own test levels from here, written by `main`; every
# other check runs without the user's own edits (NEOPETS_NO_EDITS; a --play-trace run leaves them out anyway).
LEVELS = os.path.join('private', 'scen_levels')
TEST_LEVELS = {
    # The Strafe lock-on mod (this build's own): three skeletons in front of the hero's start.
    'lockon': {909: 'event 1 enter once ever do go 91000 0',
               91000: 'name "Lock"\nstart at 0 0 0\n'
                      'add 1 character 754 0 at -5 0 12\n'
                      'add 2 character 754 0 at 0 0 15\n'
                      'add 3 character 754 0 at 6 0 12'},
    # Bug report 445: a Minion Magician (region 1000's first) added in the Arena District 2.5 in front of the town wall
    # south of the report's spot, facing the wall and waiting underground until the hero comes within 15.
    'r445': {1350: 'add 1 character 1000 0 at 91.5 0 -542.9 turn 0 156.5 0 emerge 15 own'},
    # The racetrack (92000) as the user's own copy, the editor's whole-world save once its pieces differ from the
    # mod's (report 396): one character where the mod's track was.
    'racetrack': {92000: 'name "My track"\nstart at 0 0 0\nadd 1 character 534 0 at 0 0 12'},
    # A box 8 wide, 4 high and 2 deep across the reed field, its front face at z 11.
    'box': {90001: 'solid 1 box at 0 0 12 size 8 4 2'},
    # A ramp from z 1 up to 2 units high at z 11.
    'ramp': {90001: 'solid 1 ramp at 0 0 6 size 8 2 10'},
    # A rock of 909's scenery hidden, and a pine moved and turned.
    'scenery': {909: 'scenery 0 494352 0 hide\nscenery 0 1614368 0 at -1797 40 1145 turn 30 0 0'},
    # A world of the user's on Meridell Village's land (docs/EDITOR-ROADMAP.md part 26) with one of its guardsmen
    # brought in acting as the game placed him; the village sends the hero there as he arrives.
    'land': {1023: 'event 1 enter do go 91000 0',
             91000: 'name "Land"\nbase 1023\nstart at -40 27.5 600\nadd 1 character 1026 3 at -109.8 27.5 540.5 turn -13.9 0 0 own'},
    # A guard on the reed field with a conversation (docs/EDITOR-ROADMAP.md part 27): a list of three, then the game's
    # own question, then a line with no words that only gives.
    'talk': {90001: 'add 1 character 1026 3 at 0 0 3 turn 180 0 0\n'
                    'talk 2 1\n'
                    'node 2 1 "Guard" "Pick one." ask "Red" 2 "Green" 3 "Blue" 4\n'
                    'node 2 2 "Guard" "Red." do set colour 1\n'
                    'node 2 3 "Guard" "Green." then 4 do set colour 2\n'
                    'node 2 4 "Guard" "Pass?" ask "Yes" 5 "No" 0\n'
                    'node 2 5 none "" do give 149 1; set passed 1'},
    # An arena of the user's (docs/EDITOR-ROADMAP.md part 28): three waves of two skeletons, one standing at a time,
    # and a skeleton added that stays down; the last wave sends the hero away and back, and nothing comes again.
    'waves': {909: 'event 1 enter once ever do go 91000 0',
              91000: 'name "Arena"\nstart at 0 0 0\n'
                     'spawner 1 character 754 0 count 2 alive 1 every 0.5 waves 3 rest 1 drop 50 drop 51 50 money 30 stays at 0 0 0 size 16 4 16\n'
                     'add 4 character 754 0 at 6 0 6 drop 52 money 5 stays\n'
                     'event 2 cleared 1 do add waves 1\n'
                     'event 3 cleared 1 2 if alive 1 = 0 do set second 1\n'
                     'event 5 when once if hp 4 > 0 do set seen 1\n'
                     'event 6 cleared 1 3 do go 91001 0',
              91001: 'name "Hall"\nstart at 0 0 0\nevent 1 enter do go 91000 0'},
    # A shop of the user's (docs/EDITOR-ROADMAP.md part 30): two potions on its counter at twice their price, two of
    # the first in stock, and a skeleton keeper; 100 NP on arriving and 100 more five seconds later.
    'shop': {909: 'event 1 enter once ever do go 91000 0',
             91000: 'name "Shop"\nstart at 0 0 0\n'
                    'add 1 item 50 at 0 0 2 price 30 stock 2\n'
                    'add 2 item 51 at 0 0 3.5 price 10\n'
                    'add 3 character 754 0 at 6 0 6\n'
                    'shop 4 times 2 keeper 3 at 0 0 2 size 6 4 6\n'
                    'event 5 enter once do money 100; wait 5; money 100\n'
                    'event 6 bought 1 do add first 1\n'
                    'event 7 bought 4 do add any 1\n'
                    'event 8 when once if value first = 2 do set sold 1\n'
                    'event 9 pickup 1 do set picked 1'},
    # Hazards of the user's (docs/EDITOR-ROADMAP.md part 34), one every 30 units along x, the hero dropped on each in
    # turn every 2 seconds (healed first): spikes, a poison cloud, a vent, lava with a checkpoint, a kill that stands
    # him up on a point, a blow that kills and a died event that spares him, and a swinging log carrying a model.
    'hazard': {909: 'event 1 enter once ever do go 91000 0',
               91000: 'name "Hazards"\nstart at 0 0 0\n'
                      'point 1 at 0 0 0\npoint 2 at 30 0 0\npoint 3 at 60 0 0\npoint 4 at 90 0 0\npoint 5 at 120 0 0\n'
                      'point 6 at 150 0 0\npoint 7 at 165 0 0\npoint 8 at 180 0 0\npoint 9 at 195 0 0\npoint 10 at 210 0 0\n'
                      'add 11 model 909 13 at 210 0 0\n'
                      'hazard 12 hurt 2 at 0 0 0\n'
                      'hazard 13 status poison 10 once cylinder at 30 0 0\n'
                      'hazard 14 hurt 1 wait 0.1 cycle 0.25 0.75 at 60 0 0\n'
                      'hazard 15 deadly hot at 90 -1 0 size 6 1.5 6\n'
                      'hazard 16 kill 7 at 150 0 0\n'
                      'hazard 17 hurt 999 at 180 0 0\n'
                      'hazard 18 hurt 1 wait 0.2 swing 60 2 model 11 at 210 0 0 size 2 6 2\n'
                      'event 20 enter once do timer step 2 repeat\n'
                      'event 21 timer step do add n 1\n'
                      'event 22 when once if value n = 1 do heal; drop 2\n'
                      'event 23 when once if value n = 2 do heal; drop 3\n'
                      'event 24 when once if value n = 3 do heal; checkpoint 5; drop 4\n'
                      'event 25 when once if value n = 5 do heal; drop 6\n'
                      'event 26 when once if value n = 6 do heal; drop 8\n'
                      'event 27 when once if value n = 7 do heal; drop 10\n'
                      'event 30 died do add deaths 1\n'
                      'event 31 died spare once if value n >= 6 do heal 10; drop 9'},
    # Script logic (docs/EDITOR-ROADMAP.md part 35): two meanwhile lanes beside the enter event's actions (the hero's
    # walk, two waits and a guard's walk), a repeat, ifs on the new tests, leave areas walked and lunged out of or left
    # by a drop, a guard entering an area, a hit area struck once an attack with numbers in its text.
    'logic': {909: 'event 1 enter once ever do go 91000 0',
              91000: 'name "Logic"\nstart at 0 0 0\npoint 1 at 0 0 0\npoint 2 at 30 0 0\n'
                     'add 4 character 754 5 at 60 0 10\npoint 5 at 60 0 -10\n'
                     'event 6 enter once do meanwhile; walk hero 2 wait; add walked 1; end; meanwhile; wait 1; add lane 1; '
                     'wait 1; add lane 1; walk 4 5; end; set main 1; repeat 3; add reps 1; end; '
                     'if value reps = 3 and hero tor and time < 5 and hp hero > 0 and near 1 2; set iffy 1; else; set iffy 2; end; '
                     'if movie 0 seen; set film 1; else; set film 2; end; if chance 0; set never 1; end; '
                     'if chance 100; set always 1; end\n'
                     'event 7 leave box at 0 0 0 size 6 3 6 do add left 1\n'
                     'event 8 enters 4 cylinder at 60 0 -10 size 4 3 4 do add entered 1\n'
                     'event 9 hit box at 30 0 6 size 8 3 16 do add hits 1; text "Hit {hits}! {money} NP, {hp} of {maxhp} HP, {time} s."\n'
                     'event 10 when once if value hits >= 2 do drop 1\n'
                     'event 11 leave box at 30 0 0 size 10 3 30 do add left2 1'},
    # A cutscene of the user's on a stage of three characters (docs/EDITOR-ROADMAP.md part 31): the bars, a fade in,
    # a camera looking at one, a walk, a named animation, a line, a shake, a hand-keyed track looking at another, a
    # white fade out and the bars away. The same stage twice: the game plays it, the editor's Timeline moves a key.
    'cutscene': {909: 'event 1 enter once ever do go 91000 0',
                 91000: 'name "Stage"\nstart at 0 0 -12\n'
                       'add 1 character 914 0 at -4 0 4 turn 180 0 0\nadd 2 character 1026 3 at 4 0 4 turn 180 0 0\n'
                       'add 3 character 910 3 at 0 0 8 turn 180 0 0\npoint 4 at -1.5 0 1 turn 90 0 0\n'
                       'camera 5 at 0 3 -8 turn 0 10 0\ncamera 6 at -9 2.5 -2 turn 60 8 0\ncamera 7 at 9 2.5 -2 turn -60 8 0\n'
                       'event 8 enter once do letterbox on 0.5 wait; camera 5 look 3; fade in 1; wait 1; walk 1 4; anim 2 wave; '
                       'wait 1; say "Guard" "Welcome to the stage."; shake 1 2; track 5 2 6 2 7 look 2; fade out 1 white wait; '
                       'letterbox off 0.5\nanimname 2 wave 12'},
    # A flat world of the user's to sculpt (docs/EDITOR-ROADMAP.md part 32): a rock and a hill to stand on the
    # terrain, and wading water for the valley.
    'terrain': {91000: 'name "Vale"\nground grass\nstart at 0 0 -60\nhill 1 cliff at 48 0 30 size 8 6 8\n'
                       'hill 2 round at -20 0 -50 size 16 3 16\nwater 3 wade at 0 -2 15 size 34 1 30\n'},
    'timeline': {91000: 'name "Stage"\nstart at 0 0 -12\n'
                       'add 1 character 914 0 at -4 0 4 turn 180 0 0\nadd 2 character 1026 3 at 4 0 4 turn 180 0 0\n'
                       'add 3 character 910 3 at 0 0 8 turn 180 0 0\npoint 4 at -1.5 0 1 turn 90 0 0\n'
                       'camera 5 at 0 3 -8 turn 0 10 0\ncamera 6 at -9 2.5 -2 turn 60 8 0\ncamera 7 at 9 2.5 -2 turn -60 8 0\n'
                       'event 8 enter once do letterbox on 0.5 wait; camera 5 look 3; fade in 1; wait 1; walk 1 4; anim 2 wave; '
                       'wait 1; say "Guard" "Welcome to the stage."; shake 1 2; track 5 2 6 2 7 look 2; fade out 1 white wait; '
                       'letterbox off 0.5\nanimname 2 wave 12'},
    # Four boxes off the grid for the editor's grid and arranging (docs/EDITOR-ROADMAP.md part 29).
    'grid': {91000: 'name "Grid"\nstart at 0 0 -12\n'
                    'solid 1 box at 0.3 0 0.4 size 2 2 2\nsolid 2 box at 4.2 0 1 size 2 2 2\n'
                    'solid 3 box at 9.7 1 3 size 2 2 2\nsolid 4 box at 2 0 8 size 1 3 1'},
    # A camp (Lucy, her talk that walks her to a point, an area that sends the hero to that point) to copy, and a
    # field to paste it into.
    'prefab': {91000: 'name "Camp"\nstart at 0 0 -12\n'
                      'add 1 character 914 0 at 4 0 8 turn 180 0 0\nname 1 "Lucy"\npoint 2 at 10 0 8 turn 90 0 0\n'
                      'talk 3 1 at 4 2.5 8\nnode 3 1 "Lucy" "Shall I walk?" do walk 1 2\n'
                      'event 4 box at -10 0 8 turn 0 0 0 size 4 3 4 do go 91000 2\n'
                      'solid 5 box at 0 0 14 size 4 2 4\nhill 6 round at 30 0 30 size 10 2 10',
               91001: 'name "Field"\nstart at 0 0 -12\nsolid 1 box at 0 0 -10 size 2 2 2\nsolid 2 box at 6 0 -10 size 2 2 2'},
    # A Farm Road pine painted in the reed field, its trunk across the hero's way (docs/EDITOR-ROADMAP.md part 36), and
    # an empty world to paint.
    'trees': {90001: 'plants 1 world 934 key 4 at 0 0 20 size 4 3 4 spots 0 0 0 0 1'},
    # A Farm Road coin bush painted ahead of the hero in the reed field, a swing's lunge away.
    'bush': {90001: 'plants 1 world 934 key 33 at 0 0 5 size 4 3 4 spots 0 0 0 0 1'},
    'plants': {91000: 'name "Glade"\nstart at 0 0 -12'},
    # A grass world of the user's with flat sculpted ground and a sand layer to paint (docs/EDITOR-ROADMAP.md part 40),
    # a soft-edged paint in the Farm Road's ground texture and a dirt one.
    'grounds': {91000: 'name "Ground"\nground grass\nstart at 0 0 -30\nterrain 2\nlayer 1 sand\n'
                       'paint 1 texture 934 0 soft 0.5 at 25 0 10 size 16 4 16\npaint 2 dirt at -40 0 10 size 14 4 14'},
    # A play-test (docs/EDITOR-ROADMAP.md part 37): an enter event with a value, a quest, a timer and a counter; a box
    # far off that adds to the value and turns story flag 300 on (fired by hand); a when that ends the quest; a point.
    'effects': {91000: 'name "Test"\nstart at 0 0 0\npoint 1 at 10 0 30\npoint 9 at 0 0 0\n'
                       'effect 2 113 at 0 0 20\neffect 3 131 off at 5 0 20\neffect 4 127 once off at -5 0 20\n'
                       'event 5 box at 60 0 60 size 4 3 4 do effect 2 stop; effect 3 start; effect 4 start\n'
                       'event 6 box at 70 0 60 size 4 3 4 do effect 2 start; move 2 1 0'},
    # Music and sounds of the user's (docs/EDITOR-ROADMAP.md part 41): the world's music, a point's waterfall loop
    # from area bank 405, a music zone with another world's music and one with none, an enter event with two
    # stingers (the second refused while the first plays), a main-bank sound, one from another bank at point 2, a loop
    # started and stopped, the point's own loop stopped and brought back, and a box whose event changes the music for a
    # while (with a stinger) and gives the world's back.
    'music': {909: 'event 1 enter once ever do go 91000 0',
              91000: 'name "Music"\nstart at 0 0 0\nmusic 11\n'
                     'point 1 at 5 0 0 sound 0 bank 405 radius 30 inner 5\npoint 2 at -5 0 0\n'
                     'musiczone 3 18 at 0 0 40 size 20 6 20\nmusiczone 4 off at 0 0 80 size 10 6 10\n'
                     'event 5 enter once do wait 1; sting 2; sting 5; sound 142; sound 2 2 bank 416; sound 4 bank 426 loop; wait 3; sound 4 bank 426 stop; sound 0 1 stop; wait 2; sound 0 1 loop\n'
                     'event 6 box at 0 0 -40 size 6 6 6 once do music 6; sting 7; wait 4; music back'},
    # The editor's sound list (part 41): the same world's sounds named, played and shown.
    'sounds': {91000: 'name "Sounds"\nstart at 0 0 0\nmusic 11\n'
                      'point 1 at 5 0 0 sound 0 bank 405 radius 30 inner 5\npoint 2 at -5 0 0\n'
                      'musiczone 3 18 at 0 0 30 size 20 6 20\n'
                      'event 5 enter once do sound 142; sound 0 1 bank 405 stop; sound 4 bank 426 loop; music off; sting 3'},
    # The Hierarchy's groups (docs/EDITOR-ROADMAP.md part 43): Stalls (a skeleton and a box) in Market with a locked
    # ramp, an event at the top and a box hidden in the editor's view.
    'groups': {91000: 'name "Groups"\nstart at 0 0 0\ngroup 20 "Market"\ngroup 21 "Stalls" in 20\n'
                      'add 1 character 754 0 at 6 0 10\neditor 1 in 21\nsolid 2 box at -6 0 10 size 3 2 3\neditor 2 in 21\n'
                      'solid 3 ramp at 0 0 20 size 4 2 6\neditor 3 in 20 lock\n'
                      'event 4 box at 0 0 -10 size 4 3 4 do text "Hi"\nname 4 "Gate event"\n'
                      'solid 6 box at 10 0 -5 size 2 2 2\neditor 6 hide'},
    'playtest': {91000: 'name "Test"\nstart at 0 0 0\npoint 1 at 20 0 10 turn 90 0 0\n'
                        'event 2 enter once do set coins 3; quest "Bell" "Ring the bell"; timer bell 30; counter coins "Coins" of 5\n'
                        'event 3 box at 60 0 60 size 4 3 4 do add coins 1; flag 300 on\n'
                        'event 4 when once if value coins >= 4 do set rang 1; done "Bell"'},
    # A walled maze for the navigation mesh (docs/EDITOR-ROADMAP.md part 42): Lucy on the south side, two walls with
    # their gaps at opposite ends (the first on a flat hill), a point past them, and a ramp up onto a box; two events
    # far off walk her to the point and then onto the box.
    'navmesh': {91000: 'name "Maze"\nstart at 0 0 -40\n'
                       'solid 1 box at -12.5 0 8 size 1 3 46\nsolid 2 box at 12.5 0 8 size 1 3 46\n'
                       'solid 3 box at 0 0 -14.5 size 26 3 1\nsolid 4 box at 0 0 30.5 size 26 3 1\n'
                       'solid 5 box at -3.5 0 -5 size 17 3 1\nsolid 6 box at 3.5 0 5 size 17 3 1\n'
                       'solid 7 ramp at 0 0 16 size 6 2 10\nsolid 8 box at 0 0 25 size 8 2 8\n'
                       'hill 9 flat at 8.5 0 -9 size 14 1 14\n'
                       'add 10 character 914 0 at 0 0 -10\nname 10 "Lucy"\n'
                       'point 11 at -6 0 10 turn 90 0 0\npoint 12 at 0 2 26\n'
                       'event 13 box at 60 0 60 size 4 3 4 do walk 10 11\nevent 14 box at 70 0 60 size 4 3 4 do walk 10 12'},
    # Minigames of the user's (docs/EDITOR-ROADMAP.md part 39), one after another: the 758 prize wheel (the hero starts
    # in its box; its go-on prompt answered no, so a won spin cashes out), a time trial to a finish gate, a find game
    # (two items at random spots and a character), two targets of two blows each, a delivery, and an arena's two
    # waves timed by the HUD clock. Each won or lost event moves the hero on to the next (the hero given a sword for the
    # targets, swung once a second from tick 1550, each swing's lunge undone by a drop on his stand each second; a swing
    # meets the target ahead and to his right).
    'minigames': {909: 'event 1 enter once ever do go 91000 0',
                  91000: 'name "Fair"\nstart at 0 0 0\n'
                         'add 1 model 1023 0 at 0 4 10\nwheel 2 copy 758 model 1 at 0 0 0 size 8 4 8\n'
                         'event 3 enter once do money 100\n'
                         'event 4 won 2 do set wheel 1; drop 10; wait 1; walk hero 12 wait\n'
                         'event 5 lost 2 do set wheel 2; drop 10; wait 1; walk hero 12 wait\n'
                         'point 10 at 40 0 -10\npoint 12 at 40 0 25\n'
                         'trial 20 limit 120 finish 12 at 40 0 5\n'
                         'event 21 won 20 if score 20 <= 30 do set trial 1; wait 1; drop 45; wait 1; walk hero 43 wait; walk hero 44 wait; walk hero 49 wait\n'
                         'add 41 item 50 at -50 0 -5 hide\nadd 42 item 50 at -50 0 -8 hide\nadd 48 character 1026 3 at -30 0 5 turn 180 0 0 hide\n'
                         'point 43 at -45 0 8\npoint 44 at -35 0 -6\npoint 45 at -40 0 -25\npoint 49 at -30 0 2\n'
                         'find 40 things 41 42 48 spots 43 44 limit 90 at -40 0 0 size 30 4 30\n'
                         'event 46 won 40 do set find 1; drop 56; wait 1; walk hero 53 wait; timer back 1 repeat\n'
                         'add 51 model 909 9 at 43 0 -40\nadd 52 model 909 9 at 67 0 -40\n'
                         'point 53 at 37 0 -44\npoint 54 at 61 0 -44\npoint 56 at 37 0 -52\n'
                         'targets 50 things 51 52 hits 2 at 52 0 -40 size 36 4 12\n'
                         'event 55 timer back if score 50 = 0 do drop 53\n'
                         'event 58 timer back if score 50 = 1 do drop 54\n'
                         'event 57 won 50 do set targets 1; timer back off; drop 63\n'
                         'add 61 character 914 0 at -40 0 -40 turn 180 0 0\nadd 62 character 1026 4 at -60 0 -40 turn 180 0 0\n'
                         'point 63 at -40 0 -42.5\npoint 64 at -60 0 -42.5\n'
                         'delivery 60 51 count 2 from 61 to 62\n'
                         'event 65 when once if score 60 = 1 do walk hero 64 wait; face hero 62\n'
                         'event 66 won 60 do set delivery 1; drop 73; clock up; spawn 70\n'
                         'spawner 70 character 754 0 count 1 alive 1 every 0.5 waves 2 rest 1 off at 0 0 -80 size 16 4 16\n'
                         'point 73 at 0 0 -75\n'
                         'event 72 cleared 70 2 do clock stop; if clock <= 60; money 7; set arena 1; end'},
    # The hero, the party and Motes of the user's (docs/EDITOR-ROADMAP.md part 47), a step a second: Tor given a sword,
    # a shield, the Water and Rock Motes, two cures and two Spyder Juices; the Rock Mote equipped in his weapon word
    # (a Lava Mote he doesn't hold refused), the Water Mote in his armour word, and a switch to Roberta refused by a
    # new game's swap mode; with the Rock Mote's element seen by a test, the Water Mote in his weapon word and the Rock
    # in his shield word, and poison, then a cure used (a second refused); with the Water Mote's element seen, the Rock
    # Mote charged and used up, and a charge used from the armour word; the swap mode freed and Roberta switched to,
    # the next action held while the switch runs; then with her played no request for her, no weapon for her Mote, Tor's
    # armour word emptied, and the mode locked refusing Tor; a Spyder Juice taken by a used event once, and the second one used; her empty
    # weapon word seen by a test.
    'party': {909: 'event 1 enter once ever do go 91000 0',
              91000: 'name "Party"\nstart at 0 0 0\n'
                     'event 1 enter once do give 98 1; give 106 1; give 163 100; give 165 100; give 54 2; give 51 2; timer step 1 repeat\n'
                     'event 2 timer step do add n 1\n'
                     'event 3 when once if value n = 1 do equip 165 weapon; equip 161 weapon; equip 163 armour; switch roberta effects fade\n'
                     'event 4 when once if value n = 2 and mote weapon leaf do equip 163 weapon; equip 165 shield; status poison 30\n'
                     'event 6 when once if value n = 3 and mote weapon water do charge 165 25; charge shield -125; charge armour -10\n'
                     'event 7 when once if value n = 4 do swap free; switch roberta effects fade; set after 1\n'
                     'event 8 when once if value n = 6 and hero roberta do switch roberta; equip 163 weapon; equip none armour tor; swap locked; switch tor\n'
                     'event 9 used 54 do set cured 1\n'
                     'event 10 used 51 instead once do set kept 1\n'
                     'event 11 when once if value n = 7 and mote weapon none do set empty 1'},
    # Element gates of the user's (part 47): a mushroom only a water Mote breaks, ahead of the hero; Tor given a sword
    # and the Water and Rock Motes. The level script equips the Rock Mote (event 5) and swings (he bounces off), then
    # the Water Mote (event 6) and swings again (it breaks, and its broken event runs); then a switch to Tor, who is
    # played (event 7): no request, but his drawn sword is put away.
    'gate': {909: 'event 1 enter once ever do go 91000 0',
             91000: 'name "Gate"\nstart at 0 0 0\n'
                    'breakable 1 732 3 element water at 0 0 3\n'
                    'event 2 enter once do give 98 1; give 163 100; give 165 100\n'
                    'event 4 broken 1 do set gate 1\n'
                    'event 5 timer rock do equip 165 weapon\n'
                    'event 6 timer water do equip 163 weapon\n'
                    'event 7 timer sheathe do switch tor'},
    # The climbing pieces of the user's (docs/EDITOR-ROADMAP.md part 46), in a row along x: a ladder against a box,
    # its top 1.2 above the box's; two solid ledges whose ends meet; a solid climbing wall; a grab line 5 up; two
    # platforms with a gap between them and a Rope Gun anchor over the far one; a solid climbing ceiling 5 up.
    'climbing': {909: 'event 1 enter once ever do go 91000 0',
                 91000: 'name "Climbs"\nstart at 0 0 0\n'
                        'solid 1 box at 0 0 12 size 8 6 4\nladder 2 at 0 0 9.75 turn 180 0 0 size 1.6 7.2 0.5\n'
                        'ledge 3 solid at 30 0 12 turn 180 0 0 size 8 5 4\nledge 9 solid at 38 0 12 turn 180 0 0 size 8 5 4\n'
                        'climbwall 4 solid at 60 0 12 turn 180 0 0 size 6 8 3\ngrabline 5 at 90 5 4 size 0.5 0.5 20\n'
                        'solid 6 box at 120 0 0 size 8 8 8\nsolid 7 box at 120 0 28 size 8 8 8\nanchor 8 at 120 20 27\n'
                        'climbwall 10 ceiling solid at 150 5 10 size 6 1 6'},
    # The HUD, signs and books of a user's level (docs/EDITOR-ROADMAP.md part 50): a book station holding book 5, a
    # plain sign, a copy of 1023's "To Meridell Plains" signpost with the user's words on it, an enemy the bar names,
    # an enter event that shows a message, four prompts (R2's for 6 s), a red count-down clock and the bar, a press
    # area that shows its words and runs on Square, and a box that takes the message, the bar, two prompts and the
    # clock away.
    'story': {91000: 'name "Story"\nstart at 0 0 0\npoint 9 at 0 0 0\nbook 1 5 at 8 0 6\n'
                     'sign 2 "Welcome to the field\\nof stories" at 0 0 6 turn 180 0 0\n'
                     'add 3 scenery 1023 near 2.7 365.4 2.5 at -5 0 6 turn 180 0 0\nsign 4 "To the book" on 3 reach 2.5 at -5 0 6\n'
                     'add 5 character 754 0 at 4 0 30 turn 180 0 0\n'
                     'event 6 enter once do message "The story begins" 5; prompt l1 "Guard" 20; prompt l2 "Map"; prompt r1 "Jump"; prompt r2 "Items" 6; clock down 90; clock colour 255 80 80; bar 5 "Field Boss"\n'
                     'event 7 press "Ring the bell" box at 8 0 -6 size 4 3 4 once do message "Ding!" 2; prompt cross "Run"; prompt square "Shout"\n'
                     'event 8 box at -8 0 -6 size 4 3 4 once do message off; bar off; prompt l1 off; prompt square off; clock off'},
    # Movers of the user's (docs/EDITOR-ROADMAP.md part 45), one after another: the hero dropped on a platform that
    # slides 10 out and back, a lift that takes him up 6 and down again, a turntable turning him round, a plank swinging
    # under him, then walked at a gate an event area opens. World 91001 (its own scenario, in a window: an added disc
    # model's clip is read with its model): a Bogshot Swamp lily pad (735 29) whose clip takes it 10 along z and 5 down and back, the hero put on it, then its own clip looped by an event the
    # script fires.
    'movers': {909: 'event 1 enter once ever do go 91000 0',
               91000: 'name "Works"\nstart at 0 0 0\n'
                      'solid 1 box at 0 2 20 size 4 0.5 4\nmover 2 slide 10 0 0 4 pause 1 things 1 off at 0 2 20\npoint 11 at 0 4 20\n'
                      'solid 3 box at 20 0 20 size 4 0.5 4\nmover 4 slide 0 6 0 3 pause 1 smooth things 3 off at 20 0 20\npoint 13 at 20 3 20\n'
                      'solid 5 cylinder at 40 1 20 size 8 0.5 8\nmover 6 turn 360 8 loop things 5 off at 40 1 20\npoint 15 at 42.5 3.5 20\n'
                      'solid 7 box at 60 1 20 size 2 0.5 6\nmover 8 swing 15 4 things 7 at 60 6 20\npoint 17 at 60 3.5 20\n'
                      'solid 9 box at 0 0 40 size 6 4 0.5\nmover 10 slide 0 4.5 0 1 once things 9 off at 0 0 40\npoint 19 at 0 0 30\npoint 18 at 0 0 48\n'
                      'event 21 box at 0 0 36 size 6 3 4 once do mover 10 start wait; set gate 1\n'
                      'event 30 enter once do drop 11; wait 1.5; mover 2 start; wait 10; drop 13; wait 1.5; mover 4 start wait; wait 4.5; '
                      'drop 15; wait 1.5; mover 6 start; wait 5; drop 17; wait 4; drop 19; wait 1; walk hero 18',
               91001: 'name "Clip"\nstart at 0 0 -10\nadd 20 model 735 29 at 0 6 20\nevent 30 box at 0 0 -40 size 2 2 2 do animate 20 loop'},
    # The puzzle pieces of the user's (docs/EDITOR-ROADMAP.md part 53): a push block whose room (2 by 12) ends a push
    # past z 14, a plate only blocks press at z 15, a hit switch that stays on, a statue started 270 degrees round,
    # and the gate they open (by all three) in a wall across z 24; an event as it opens, and an area past it that
    # tests them all.
    'puzzles': {909: 'event 1 enter once ever do go 91000 0',
                91000: 'name "Puzzles"\nstart at 0 0 0\n'
                       'block 2 room 2 12 at 0 0 10 size 2 2 2\nplate 3 blocks at 0 0 15 size 2 0.2 2\n'
                       'hitswitch 4 stays at 6 0 4 size 0.8 1.8 0.8\nstatue 5 start 270 at -6 0 4 size 1.4 3 1.4\n'
                       'gate 6 by 3 4 5 at 0 0 24 size 6 4 0.5\nsolid 7 box at -8 0 24 size 10 4 0.5\nsolid 8 box at 8 0 24 size 10 4 0.5\n'
                       'event 9 switched 6 on once do set gate 1\n'
                       'event 10 box at 0 0 30 size 6 3 4 once if gate 6 open and switch 3 on and switch 4 on and facing 5 0 do set through 1'},
    # The Project panel's second round (part 44): an empty world to place in.
    'browser': {91000: 'name "Browser"\nstart at 0 0 -12\n'},
    # Quests made of steps (part 49) on Meridell Village's land (so the map page has its area): a main quest of three
    # steps, each with a marker and rewards, and a side quest of one; events move them on.
    'quests': {91000: 'name "Quest land"\nbase 1023\nstart at -40 27.5 600\n'
                      'add 1 character 1026 3 at -109.8 27.5 540.5 turn -13.9 0 0 own\nname 1 "Lucy"\n'
                      'point 2 at -60 27.5 620 turn 0 0 0\n'
                      'add 3 item 153 at -20 27.5 640\n'
                      'quest 4 "Lucy\'s errand" about "Lucy needs a hand, {found} found." reward money 50 reward item 153 at -40 30 600\n'
                      'step 4 1 "Go to the old well" marker 2 reward money 10\n'
                      'step 4 2 "Find the speckled negg" marker 3\n'
                      'step 4 3 "Take it back to Lucy" marker 1 reward flag 600\n'
                      'event 5 talk 1 if quest "Lucy\'s errand" new do step "Lucy\'s errand" 1; step "Side job" 1\n'
                      'event 6 box at -60 27.5 620 size 6 4 6 if step "Lucy\'s errand" = 1 do step "Lucy\'s errand" next\n'
                      'event 7 pickup 3 if step "Lucy\'s errand" = 2 do add found 1; step "Lucy\'s errand" next\n'
                      'event 8 talk 1 if step "Lucy\'s errand" = 3 do step "Lucy\'s errand" next\n'
                      'quest 9 "Side job" side about "Have a look round." at -40 30 604\n'
                      'step 9 1 "Look round the well" marker 2\n'
                      'event 10 when once if quest "Lucy\'s errand" done and item 153 >= 1 do set gotnegg 1\n'},
    # Items and treasure (docs/EDITOR-ROADMAP.md part 48): a dig site like Crossroads' (880's group 0) giving 37 NP,
    # the Treasure Map whose pickup gives its map, a potion, and two Red Neggs (once in an area); a box to a hall whose
    # arrival sends the hero straight back.
    'treasure': {909: 'event 1 enter once ever do go 91000 0',
                 91000: 'name "Treasure"\nstart at 0 0 0\n'
                        'dig 1 880 0 money 37 map 2 at 0 0 30 turn 0 0 0\n'
                        'add 2 item 175 at 20 0 0\n'
                        'add 3 item 51 at -20 0 0\n'
                        'add 4 item 174 at -20 0 20\n'
                        'add 5 item 174 at -40 0 20\n'
                        'event 6 dug 1 do set dug 1\n'
                        'event 8 when once if money >= 37 do set rich 1\n'
                        'event 7 box at 60 0 -60 size 4 3 4 do go 91001 0',
                 91001: 'name "Hall"\nstart at 0 0 0\nevent 1 enter do go 91000 0'},
    # Part 57, online with edits: the host's levels (Meridell's start sends the hero to the host's world 91000, where
    # walking out of the start's box hides a gate (909's object 6), moves a block (object 14) and sets a value,
    # walking into the ring around it shows a stack (object 12), and two players set a value), and the joiner's own
    # world 91000, which must be neither played nor changed while it is in the host's game.
    'coop_host': {909: 'event 1 enter do go 91000 0',
                  91000: 'name "Together"\nstart at 0 0 0\npoint 9 at 6 0 40\n'
                         'add 2 model 909 6 at 0 0 26\nadd 3 model 909 14 at 6 0 26\nadd 4 model 909 12 at -6 0 26 hide\n'
                         'event 10 leave box at 0 0 0 size 8 10 8 once do hide 2; move 3 9 2; set gate 1; quest "Gate" "Player 2 opened the gate."\n'
                         'event 11 box at 12 0 0 size 8 10 32 if value ring < 1 do add ring 1; show 4\n'
                         'event 12 box at -12 0 0 size 8 10 32 if value ring < 1 do add ring 1; show 4\n'
                         'event 13 box at 0 0 12 size 32 10 8 if value ring < 1 do add ring 1; show 4\n'
                         'event 14 box at 0 0 -12 size 32 10 8 if value ring < 1 do add ring 1; show 4\n'
                         'event 15 when once if players >= 2 do set two 1'},
    'coop_join': {91000: 'name "Decoy"\nstart at 50 0 50\nadd 7 model 909 9 at 3 0 3\nevent 8 enter do set decoy 1'},
    # Building kits (docs/EDITOR-ROADMAP.md part 56): the kit house (kit_house) in 91000, the hero sent there from 909;
    # in 91001 four of the kit's walls: the second 0.6 off the first's end (and 0.3 up), a third far off, a fourth by the
    # first's other end, its own end by the first's corner once it is turned a quarter.
    'kits': {909: 'event 1 enter once ever do go 91000 0',
             91000: kit_house()[0],
             91001: 'name "Kit snaps"\nstart at 0 0 -30\n'
                    f'add 1 scenery {KIT_PACK} {KIT_WALL[0]} {KIT_WALL[1]} {KIT_WALL[2]} at 0 0 0 solid box\n'
                    f'add 2 scenery {KIT_PACK} {KIT_WALL[0]} {KIT_WALL[1]} {KIT_WALL[2]} at {KIT_WALL[3] + 0.6:g} 0.3 0.05 solid box\n'
                    f'add 3 scenery {KIT_PACK} {KIT_WALL[0]} {KIT_WALL[1]} {KIT_WALL[2]} at 40 0 0 solid box\n'
                    f'add 4 scenery {KIT_PACK} {KIT_WALL[0]} {KIT_WALL[1]} {KIT_WALL[2]} at {-KIT_WALL[3] / 2 + KIT_WALL[5] / 2 + 0.2:g} 0 {-KIT_WALL[5] / 2 - KIT_WALL[3] / 2 - 0.1:g} solid box'},
    # Report 405: Meridell Village with nothing of the user's at the start (the copies made go in here).
    'r405': {1023: ''},
    # Part 64 (the File menu): one world of the user's with nothing in it; its versions and its copy go at each run.
    'files': {91000: 'name "Files"\nstart at 0 0 0\n'},
    # Rocks (report 395): one of the kit's walls, and a boulder of Illusen's Glade (ROCK) put just past its end, where a
    # wall would snap to it.
    'rocks': {91001: 'name "Rocks"\nstart at 0 0 -30\n'
                     f'add 1 scenery {KIT_PACK} {KIT_WALL[0]} {KIT_WALL[1]} {KIT_WALL[2]} at 0 0 0 solid box\n'
                     f'add 2 scenery {ROCK[0]} {ROCK[1]} {ROCK[2]} {ROCK[3]} at {KIT_WALL[3] / 2 + 0.3 + ROCK[4] / 2:g} 0 0 solid box'},
    # Petpets (docs/EDITOR-ROADMAP.md part 54): a wild petpet of kind 0 (its package's record), two Mortogs standing in
    # a shrine's zone that needs two, the petpet trigger and tests; a box to a hall whose arrival sends the hero back.
    'petpets': {909: 'event 1 enter once ever do go 91000 0',
                91000: 'name "Petpets"\nstart at 0 0 0\n'
                       'add 1 character 534 0 at 0 0 12\n'
                       'add 2 character 539 0 at -1 0 26\n'
                       'add 3 character 539 0 at 1 0 26\n'
                       'shrine 4 need 2 at 0 0 28\n'
                       'event 5 petpet do add fed 1\n'
                       'event 6 petpet 0 if petpet 0 and petpet any do set kind 0\n'
                       'event 7 when once if petpet none do set none 1\n'
                       'event 8 when once if petpet 0 do set has 1\n'
                       'event 9 won 4 if score 4 >= 2 do set shrine 1\n'
                       'event 10 box at 40 0 0 size 4 3 4 do go 91001 0\n'
                       'event 11 defeat 1 do set lost 1',
                91001: 'name "Hall"\nstart at 0 0 0\nevent 1 enter do go 91000 0'},
    # A campaign of the user's (part 51, its campaign.txt in TEST_CAMPAIGNS): world 91000 with a walk-in area exit to
    # world 91001's point 5 and two map icons, world 91001 with an exit back and an area that rolls the credits.
    'campaign': {91000: 'name "Meadow"\nground grass\nstart at 0 0 0\npoint 1 at 0 0 10\npoint 2 at 0 0 36 turn 180 0 0\n'
                        'solid 3 box at 20 0 20 size 6 3 6\ndoor 4 go 91001 5 touch at 0 0 45 turn 180 0 0 size 6 4 1\n'
                        'mapicon 5 main "The gate" at 0 0 45\nmapicon 6 treasure "A box" at 20 0 20',
                 91001: 'name "Glen"\nground grass\nstart at 0 0 0\npoint 5 at 0 0 8\n'
                        'door 6 go 91000 2 touch at 0 0 -6 size 6 4 1\n'
                        'event 7 box at 0 0 30 size 4 4 4 once do credits'},
    # Skies, lights and water (docs/EDITOR-ROADMAP.md part 52): a dusk world with Fyora's Palace's sky, a warm low sun and
    # a dim blue ambient; water flowing across its forward; a light zone with a noon sun and a red ambient, two boxes
    # to see the light on (one in the zone); and a second file for the Ellis Family Farm with a light zone only.
    'skies': {91000: 'name "Dusk"\nground grass\nsky 1335\nsun 30 40 colour 255 200 150 strength 0.5\nambient 40 40 60\n'
                     'start at 0 0 0\npoint 9 at 0 0 0\nwater 1 wade flow 2 90 at 0 0.3 20 size 16 1 16\n'
                     'lightzone 2 sun 0 90 ambient 200 120 120 fade 2 at 0 0 -30 size 12 6 12\n'
                     'solid 3 box at 8 0 4 size 3 3 3\nsolid 4 box at 3 0 -30 size 3 3 3'},
}

# The campaign file a scenario's levels folder starts with (`campaign.txt`, part 51), by folder.
TEST_CAMPAIGNS = {
    'campaign': 'neo-rs campaign 1\nname "Two Glens"\nworld 91000\nworld 91001\nstart 91000 point 1\nkit off\n'
                'flag 300 on\nvalue chapter 2\nitem 12 2\nitem 47\nmoney 250\ncredits before\n'
                'credit title "Two Glens"\ncredit heading "Worlds"\ncredit "The user"\n',
}


def boss_level(word, kit=' kit', extra=''):
    """A user's world with boss piece 1 (docs/EDITOR-ROADMAP.md part 55): its fight starts as the hero arrives and again,
    once, when it is lost; its defeat, won and lost events set values."""
    return {909: 'event 1 enter once ever do go 91000 0',
            91000: 'name "Bosses"\nstart at 0 0 0\npoint 2 at 0 0 -10\n'
                   f'boss 1 {word} near 0 back 2{kit} at 0 0 12 turn 180 0 0\n'
                   'event 3 enter once do fight 1\nevent 4 lost 1 once do fight 1\n'
                   'event 5 defeat 1 do set beaten 1\nevent 6 won 1 do set won 1\nevent 7 lost 1 do set lost 1' + extra}


# Part 55: every fight the boss piece offers, from a user's world.
BOSS_WORDS = ['juppie1', 'gnarfas', 'serpent', 'knight', 'juppie3', 'ixi', 'king', 'gelert', 'draik', 'sisters', 'darkest', 'fyora',
              'arena1', 'arena2', 'arena3', 'arena4', 'arena5']
for _w in BOSS_WORDS:
    TEST_LEVELS['boss_' + _w] = boss_level(_w)
# The Cloud Beast, fought here: on the user's six points 101 to 106 (a ring 15 round the middle 15 ahead of it).
TEST_LEVELS['boss_cloud'] = boss_level('cloud', kit='', extra=''.join(
    f'\npoint {101 + k} at {15 * math.sin(math.radians(60 * k + 180)):.2f} 0 {12 + 15 + 15 * math.cos(math.radians(60 * k + 180)):.2f}' for k in range(6)))

# The editor's own settings file a scenario's levels folder starts with (`level-editor.txt`, where a script's run
# keeps the Project's recent list, part 44), by folder: another setting's line and one recent thing.
TEST_SETTINGS = {
    'browser': "# The level editor's own settings (this build's, not the game's).\ngrid_step 2\nrecent item 47\n",
    # Report 405: no favourites at the start.
    'r405': "# The level editor's own settings (this build's, not the game's).\n",
    # Part 70: the live link kept on (File > AI live link), so it opens as the game starts.
    'live': "# The level editor's own settings (this build's, not the game's).\nlive_link on\n",
}

# Part 70's world: a box to select, an entry point to play from, and an enter event that sets a value, a story flag
# and a quest's step.
TEST_LEVELS['live'] = {91000: 'name "Live"\nstart at 0 0 0\nsolid 1 box at 0 0 10 size 4 2 4\npoint 2 at 20 0 10 turn 90 0 0\n'
                              'quest 4 "Bell" at 0 0 0\nstep 4 1 "Ring the bell"\nstep 4 2 "Come back"\n'
                              'event 3 enter once do set coins 3; flag 300 on; step "Bell" 1'}

# Level scripts (`--level-script`) the editor's scenarios run, by name.
EDITOR_SCRIPTS = {
    # Part 45: an added disc model looping its own clip, the hero put on it (the movers' world 91001).
    'story': '''world open 91000
god on
play point 9
wait 1.5
story
hero to 0 0 3.6
wait 0.6
story
pad SQUARE 0.1
wait 1
story
pad SQUARE 0.1
wait 1
story
hero to -5 0 3.8
wait 0.6
story
hero to 8 0 6
wait 0.6
story
pad SQUARE 0.1
wait 2.5
story
pad CROSS 0.1
wait 1.5
story
hero to 8 0 -6
wait 0.6
story
pad SQUARE 0.1
wait 0.6
story
hero to -8 0 -6
wait 0.6
story
''',
    'movers-clip': '''world open 91001
play
wait 1
hero to 0 6.5 20
wait 1.5
fire 30
movers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers\nwait 0.25\nmovers
''',
    'terrain': '''world open 91000
sculpt spacing 2
sculpt size 30
sculpt strength 8
sculpt raise
sculpt at -45 20 2
sculpt at 45 25 2
sculpt lower
sculpt size 22
sculpt strength 4
sculpt at 0 16 1.5
sculpt smooth
sculpt size 30
sculpt strength 8
sculpt at -45 20 1
sculpt raise
sculpt size 5
sculpt strength 16
sculpt at -30 -20 1
sculpt at -26 -20 1
sculpt at -22 -20 1
sculpt at -18 -20 1
sculpt at -14 -20 1
sculpt at -10 -20 1
sculpt at -6 -20 1
sculpt at -2 -20 1
sculpt at 2 -20 1
sculpt at 6 -20 1
sculpt at 10 -20 1
sculpt at 14 -20 1
sculpt at 18 -20 1
sculpt at 22 -20 1
sculpt at 26 -20 1
sculpt at 30 -20 1
sculpt size 30
sculpt strength 3
sculpt at 0 -40 1
land 0 16
land -45 20
land 48 30
land 0 -23
land 0 -48
land 0 -40
undo
land 0 -40
redo
reload
land 0 -40
play
wait 1
pad WALK_UP 2
hero
pad WALK_UP 3
hero
''',
    'timeline': '''world open 91000
pick 8
timeline
timeline keys
timeline at 2.0
timeline keys
timeline at 6.5
timeline keys
timeline stop
timeline move 5 2.0
timeline keys
''',
    'grid': '''world open 91000
view all
grid 1
snap on
pick 1
focus
tool move
grab x
down
move 160 0
up
grab py
down
move 90 70
up
pick 1
quarter right
pick 1
pick 2
pick also 3
pick also 1
fields 1 0
align z
pick also 4
spread x
pick 4
copies 3 0 0 2.5
pick 7
measure
at 0.45 0.5
down
up
at 0.6 0.55
down
up
measure say
''',
    'prefab': '''world open 91000
pick 1
pick also 2
pick also 3
pick also 4
clip copy
clip print
prefab save Lucy camp
pick 5
prefab save
world export
world open 91001
clip paste
prefab place Lucy camp 20 0 0
pick 1
clip cut
clip paste 0 0 20
world import Camp
''',
    'skies': '''world open 91000
view 0 14 -60 0 0 0
wait 4
sky
shot private/shots/p52_dusk.png
view 0 10 6 0 0 20
wait 1
shot private/shots/p52_water_a.png
wait 1
shot private/shots/p52_water_b.png
play point 9
wait 3
lights
hero to 0 0 -30
wait 5
lights
hero to 0 0 0
wait 5
lights
''',
    'effects': '''world open 91000
view 0 6 -8 0 2 20
wait 2
effects
play point 9
wait 2
effects
fire 5
wait 1
effects
wait 5
effects
fire 6
wait 2
effects
''',
    'quests': '''world open 91000
editor
wait 2
view -30 70 520 -55 27.5 600
pick 4
wait 1
shot private/shots/p49_inspector.png
flag note 600 Lucy has her negg back
value note found Neggs found for Lucy
flags show used
wait 1
flags print
shot private/shots/p49_flags_used.png
flags show all
wait 1
shot private/shots/p49_flags_all.png
flags off
quest new
quest step 1 "Find the cat" marker 2 reward money 5
quest add
quest step 2 "Bring it home" marker 1
quest add
quest del 3
settings "Side job"
settings "Cat hunt" side about "Where is it?" reward item 153 2
search Quest
hierarchy
search
play point 2
wait 3
np 100
quests
fire 5
wait 1
quests
test watch
pad RIGHT
wait 2
shot private/shots/p49_journal_start.png
pad CROSS
wait 2
shot private/shots/p49_map_from_journal.png
pad TRIANGLE
wait 1
pad TRIANGLE
wait 1
fire 6
wait 1
fire 7
wait 1
quests
pad LEFT
wait 2
shot private/shots/p49_map_step3.png
pad TRIANGLE
wait 1
fire 8
wait 1
quests
test watch
np
pad RIGHT
wait 2
shot private/shots/p49_journal_done.png
pad TRIANGLE
wait 1
''',
    # Part 51: the campaign's map picture taken in play and its world's map page, then the game ended to the title, the
    # campaign chosen on New Game and started there, the area exit walked into, and the credits area reached.
    'campaign': '''world open 91000
play
wait 2
mapshot
page map
wait 2
page
page play
title
wait 1
campaign on
wait 1
pad CROSS
wait 8
campaign
hero
hero to 0 0 45
wait 6
campaign
hero
hero to 0 0 30
wait 4
page
''',
    'playtest': '''world open 91000
view 30 6 0 30 0 20
play here
wait 2
hero
test watch
fire 3
wait 1
test watch
test mouse on
at 0.814 0.067
down
up
wait 0.5
test mouse off
fly on
pad CROSS 0.5
hero
pad WALK_UP 1
hero
fly off
wait 3
hero
reset level
wait 5
hero
test watch
test log
editor
wait 2
play point 1
wait 2
hero
test log
''',
    'sounds': '''world open 91000
view 0 9 -16 0 0 22
sound name 405 0 Waterfall
sound name 347 142 Chest open
sound name 347 143 Gone
sound name 347 143
sound names
project sounds
wait 4
add search water
add print
add pick 0
add name Big fall
wait 1
shot private/shots/p41_naming.png
add enter
wait 1
sound names
add search
wait 1
shot private/shots/p41_sounds.png
sound play 405 0
wait 2
pick 5
wait 1
shot private/shots/p41_event.png
pick 3
wait 1
shot private/shots/p41_zone.png
settings off
wait 1
sounds
hero to 0 0 30
wait 1
sounds
musiczone
wait 1
''',
    'groups': '''world open 91000
god on
view all
wait 2
characters
hierarchy
shot private/shots/p43_tree.png
# A row dragged onto a group: event 4 into Market.
at 0.06 0.1037
down
at 0.06 0.1222
at 0.06 0.1407
up
wait 1
hierarchy
# The eye of group 21 (Stalls), clicked.
at 0.006 0.1778
down
up
wait 1
hierarchy
characters
search box
hierarchy
shot private/shots/p43_search.png
search hidden
hierarchy
search
pick 4
pick also 3
group new Gate
hierarchy
undo
hierarchy
redo
group pick 22
key Delete
wait 1
hierarchy
undo
wait 1
hierarchy
ungroup 22
hierarchy
undo
rename 20 Bazaar
lock 4 on
group pick 21
key F2
type Tents
wait 1
shot private/shots/p43_rename.png
key Enter
layer hide solid
layers
layers menu on
pick 3
wait 1
hierarchy
shot private/shots/p43_layers.png
layers menu off
fold 20 on
hierarchy
fold 20 off
play
wait 3
characters
editor
wait 2
hierarchy
characters
layer show solid
wait 1
# Gate event dragged onto the world's row: out of its groups.
at 0.06 0.2333
down
at 0.06 0.2
at 0.06 0.0852
up
wait 1
hierarchy
''',
    'browser': '''world open 91000
view 0 12 -24 0 0 10
wait 25
add recent
add everywhere on
add search coin
add print
wait 2
shot private/shots/p44_search.png
add search
add solid on
add world 909
add print
add world list
wait 2
shot private/shots/p44_filter.png
add world any
add solid off
add everywhere off
project all worlds
add pick 0
add choose
project effects
add pick 0
add choose
project recent
add recent
wait 2
shot private/shots/p44_recent.png
project all worlds
add hover 1
wait 4
shot private/shots/p44_hover.png
wait 1
shot private/shots/p44_hover2.png
add hover off
at 0.40 0.45
add drag 2
wait 3
shot private/shots/p44_ghost.png
add drop
wait 1
add pick 1
add stamp on
at 0.30 0.40
down
up
at 0.42 0.33
down
up
at 0.55 0.40
down
up
at 0.47 0.52
wait 3
shot private/shots/p44_stamped.png
add stamp off
add recent
''',
    'grounds': '''world open 91000
texture look sand
texture size 6
texture strength 4
texture at -10 10 1
texture weights -10 10
texture world 909 group 4
texture at -2 10 1
texture weights -10 10
texture weights -6 10
texture weights -2 10
texture weights 30 30
texture erase -2 10 1
texture weights -2 10
undo
texture weights -2 10
texture floor
texture at -10 10 1
texture weights -10 10
wait 3
texture read
reload
texture weights -2 10
texture weights -10 10
''',
    'plants': '''world open 91000
plants world 934 key 4
plants size 10
plants density 2
plants apart 3
plants scale 1 1
plants at 0 20 1
plants at 0 20 1
plants size 30
plants erase 0 20
plants size 10
plants at 40 20 1
''',
    'navmesh': '''world open 91000
nav
nav at 0 -10
nav at 0 -5
nav at 8.5 -5
nav at 0 26
nav route 0 -10 -6 10
nav route -6 10 0 26
nav on
play
wait 2
fire 13
''' + 'nav walkers\n' * 140 + 'fire 14\n' + 'nav walkers\n' * 90 + '''editor
wait 2
nav walkers
''',
    # Part 47's water gate: the Rock Mote equipped and a swing, then the Water Mote and a swing.
    'gate': '''world open 91000
play
wait 2
fire 5
pad CIRCLE
wait 2
fire 6
pad CIRCLE
wait 2
party
fire 7
party
''',
    # Part 56: the kit walls of 91001 snapped by `kit snap`, a quarter turn and two small drags (one with kit snapping
    # off), and a wall placed from the Project's Walls folder (the kit world's first) just past wall 2's end, which it
    # snaps to; pictures of them and of the kit house.
    'kits': f'''world open 91001
view 0 14 -16 0 0 0
wait 30
kits
pick 2
kit snap
pick 3
kit snap
pick 4
quarter right
kit snap
pick 2
focus
tool move
grab x
down
move 20 0
up
kit snap
kit snap off
grab x
down
move 20 0
up
kit snap
kit snap on
kit snap
view {1.5 * KIT_WALL[3] + 1.5:g} 22 -30 {1.5 * KIT_WALL[3] + 1.5:g} 0 0
project walls
add world {KIT_PACK}
add print
add pick 0
add choose
view 8 20 -36 10 3 0
wait 3
shot private/shots/p56_snaps.png
world open 91000
wait 5
view -20 13 -30 0 5 0
wait 3
shot private/shots/p56_house.png
view 8 6 3.5 -4 1 -3.5
wait 2
shot private/shots/p56_house_inside.png
''',
    # Report 395: the kits read (rocks among them), the Project's Rocks folder with Illusen's Glade's rocks, and the
    # boulder and the wall beside it each asked to snap.
    'rocks': f'''world open 91001
view 0 14 -16 0 0 0
wait 30
kits
project rocks
add world {ROCK[0]}
add print
pick 2
kit snap
pick 1
kit snap
view 6 12 -22 6 0 0
wait 2
shot private/shots/r395_rocks.png
''',
}


# Part 58, the rebuild (docs/EDITOR-ROADMAP.md part 58): Meridell Village's land and its townsfolk brought in by
# `--level-import 1023` (Sir Aldwin then made to stand, without `own`), and with the editor's own pieces a stall (a
# counter, four priced items and a keeper), a quest of three steps, Sir Aldwin's conversation with a choice, an
# arrival cutscene and two waves of bandits on the north road (across the river, on the land's walking mesh).
REBUILD_LEVEL = (
    'name "World 1 (Meridell Village)"\n'
    'ground grass\n'
    'sky 1\n'
    'base 1023\n'
    'music 1320\n'
    'start at -23.155369 27.524612 533.1708\n'
    'add 1 character 1026 0 at 18.874529 27.62371 603.05743 turn -90.5 0 0 own\n'
    'add 2 character 1026 1 at 18.418398 27.62371 615.3174 turn -93 0 0 own\n'
    'add 3 character 1026 2 at -24.979399 27.515724 743.69836 turn 173 0 0 own\n'
    'add 4 character 1026 3 at -109.74916 27.504251 540.28577 turn -13.9 0 0 own\n'
    'add 5 character 1026 5 at 106.274445 27.518192 394.75586 turn -88.4 0 0 own\n'
    'add 6 character 1031 0 at -109.075264 27.506184 529.80316 turn 180 0 0\n'
    'add 7 character 1031 1 at -94.50009 27.527842 618.6927 turn 91 0 0 own\n'
    'add 8 character 1032 0 at -24.933187 24.658688 628.47656 turn 179.3 0 0 own\n'
    'add 9 character 1032 1 at -149.24634 33.125015 667.505 turn -113.7 0 0 own\n'
    'add 10 item 40 at -35.70717 36.657326 512.37756\n'
    'add 11 item 41 at 1.2854494 45.57813 517.11914 turn -43.9 0 0\n'
    'add 12 item 43 at -8.454188 36.705 550.0041 turn 60.2 0 0\n'
    'solid 13 box at -60 27.47 560 size 9 1 2.5\n'
    'shop 14 keeper 19 at -60 27.47 560 size 11 4 6\n'
    'add 15 item 150 at -63 28.47 560 price 25\n'
    'add 16 item 146 at -61 28.47 560 price 60\n'
    'add 17 item 50 at -59 28.47 560 price 150\n'
    'add 18 item 106 at -57 28.47 560 price 200 stock 1\n'
    'add 19 character 1032 0 at -60 27.47 562.5 turn 180 0 0\n'
    'name 19 "Stall keeper"\n'
    'spawner 20 character 772 3 count 3 alive 2 waves 2 off money 10 stays at 40 27.5 410 size 24 6 24\n'
    'quest 21 "The broken sword" about "Sir Aldwin\'s sword lies in pieces about the village." reward money 100 at -95 27.5 549\n'
    'step 21 1 "Find the blade, the guard and the tip ({pieces}/3)" marker 11\n'
    'step 21 2 "Take the pieces to Sir Aldwin" marker 6\n'
    'step 21 3 "Drive the bandits from the north road" marker 22 reward item 106\n'
    'point 22 at 40 27.5 410 turn 180 0 0\n'
    'talk 23 6 if quest "The broken sword" new\n'
    'node 23 1 "Sir Aldwin" "Bandits broke my sword and scattered the pieces about the village." then 2\n'
    'node 23 2 "Sir Aldwin" "Will you find them for me?" ask "Yes" 3 "Not now" 4\n'
    'node 23 3 "Sir Aldwin" "My thanks! Look for the blade, the guard and the tip." do step "The broken sword" 1\n'
    'node 23 4 "Sir Aldwin" "Come back if you change your mind."\n'
    'talk 24 6 if step "The broken sword" = 2\n'
    'node 24 1 "Sir Aldwin" "You found them all! Now drive those bandits off the north road." do take 40 1; take 41 1; take 43 1; step "The broken sword" next; spawn 20\n'
    'camera 26 at -23 60 500 turn 0 35 0\n'
    'camera 27 fov 40 at -80 33 545 turn -135 10 0\n'
    'event 25 enter once ever do letterbox on 0.5 wait; camera 26; text "Meridell Village"; glide 27 3; camera 27 look 6; say "Sir Aldwin" "You there! A word, if you please."; letterbox off 0.5; camera off\n'
    'event 28 pickup 10 do add pieces 1\n'
    'event 29 pickup 11 do add pieces 1\n'
    'event 30 pickup 12 do add pieces 1\n'
    'event 31 when if value pieces >= 3 and step "The broken sword" = 1 do step "The broken sword" next\n'
    'event 32 bought 14 do say "Stall keeper" "Thank you kindly!"\n'
    'event 33 cleared 20 2 do step "The broken sword" next; text "The north road is safe again."'
)
TEST_LEVELS['rebuild'] = {91000: REBUILD_LEVEL}
# Part 74 found the sword's three pieces 9 to 18 above the road, where the hero can't get to them (the scenarios
# "where the hero can go" below). Part 73's solving is of a copy with them lowered to the ground under them, where
# `--level-reach` says to put them.
REBUILD_REACHABLE = (REBUILD_LEVEL
                     .replace('add 10 item 40 at -35.70717 36.657326 512.37756', 'add 10 item 40 at -30 27.6 508')
                     .replace('add 11 item 41 at 1.2854494 45.57813 517.11914', 'add 11 item 41 at 0 27.6 514')
                     .replace('add 12 item 43 at -8.454188 36.705 550.0041', 'add 12 item 43 at -14 27.51 544'))
assert REBUILD_REACHABLE.count(' 27.6 5') == 2 and 'at -14 27.51 544' in REBUILD_REACHABLE
# Part 73, can it be finished: the rebuild solved, and a copy with event 28's `add pieces 1` taken out (the blade
# picked up no longer counts), whose step 2 can then never be reached.
SOLVE_BROKEN = REBUILD_REACHABLE.replace('event 28 pickup 10 do add pieces 1', 'event 28 pickup 10 do text "The blade!"')
assert SOLVE_BROKEN != REBUILD_REACHABLE
TEST_LEVELS['solve'] = {91000: REBUILD_REACHABLE, 91001: SOLVE_BROKEN}
EDITOR_SCRIPTS['solve'] = '''world open 91001
wait 6
editor
wait 3
solve
'''
# Part 77, fair fights and prices: a wave far too strong for a hero with the start's things (a new game's kit and the
# Wooden Sword lying by the start), a shop nobody can afford (all its world's NeoPoints are 50), and a balanced world (a
# Squire's Sword, two waves of one Dumb Skeleton, a Red Juppie he can pay for once they fall).
BALANCE_HARD = ('name "Too strong"\nstart at 0 0 0\nadd 1 item 98 at 0 0 4\n'
                'spawner 2 character 754 0 count 8 alive 8 waves 5 at 0 0 40 size 20 4 20')
BALANCE_DEAR = ('name "Dear"\nstart at 0 0 0\nchest 1 757 1 money 50 at 0 0 10 turn 180 0 0\n'
                'shop 2 at 8 0 0 size 8 4 8\nadd 3 item 105 at 8 0 0 price 5000')
BALANCE_FAIR = ('name "Fair"\nstart at 0 0 0\nadd 1 item 99 at 0 0 4\nchest 2 757 1 money 10 at 0 0 10 turn 180 0 0\n'
                'shop 3 at 8 0 0 size 8 4 8\nadd 4 item 150 at 8 0 0 price 25\n'
                'spawner 5 character 754 0 count 1 waves 2 money 10 at 0 0 40 size 20 4 20')
# A time trial whose 4 s clock is shorter than the player bot's run from its gate to a finish 120 away (part 75's bot,
# about 6.4 s), and one that ends back at its own gate (not judged).
BALANCE_CLOCK = ('name "Clock"\nstart at 0 0 0\ntrial 1 limit 4 finish 2 at 0 0 10 size 6 4 2\npoint 2 at 0 0 130\n'
                 'trial 3 limit 60 at 30 0 10')
TEST_LEVELS['balance'] = {91000: BALANCE_HARD, 91001: BALANCE_DEAR, 91002: BALANCE_FAIR, 91003: BALANCE_CLOCK}
EDITOR_SCRIPTS['balance'] = '''world open 91000
wait 6
editor
wait 3
balance
'''
EDITOR_SCRIPTS['rebuild'] = '''world open 91000
wait 2
hierarchy
play
wait 3
pad SQUARE
wait 5
pad SQUARE
wait 2
hero to -109 28 526.5
wait 1
pad SQUARE
wait 4
pad SQUARE
wait 3
pad CIRCLE
wait 4
pad SQUARE
wait 2
log after the first talk
quests
hero to -35.7 40 512.4
wait 2
pad SQUARE
wait 1.5
hero to 1.3 50 517.1
wait 2
pad SQUARE
wait 1.5
hero to -8.5 40 550
wait 2
pad SQUARE
wait 3
log after the pieces
quests
hero to -109 28 526.5
wait 1
pad SQUARE
wait 4
pad SQUARE
wait 2
log after the second talk
quests
np 500
hero to -63 28 556.5
wait 1.5
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3.5
pad SQUARE
wait 3
pad SQUARE
wait 1
np
god
hero to 40 28 412
wait 7
defeat
wait 4
defeat
log wave 1 down
quests
wait 7
defeat
wait 4
defeat
wait 3
shot private/shots/p58_rebuild.png
pad SQUARE
wait 2
log at the end
quests
np
'''


def village_rebuilt(out):
    """Part 58: the world on Meridell Village's land opens in the editor (its Hierarchy's world row); played, Sir
    Aldwin's Yes starts the quest, the three sword pieces move it on, his second talk takes them and starts the
    bandits, the stall sells a Red Juppie for 25, the spawner's two waves of three come on the land's walking mesh and
    fall, and the second wave's end completes the quest with its 100 NP."""
    if not re.search(r'script: row 0 world 91000 ', out):
        return "the editor didn't open on world 91000 (no Hierarchy world row)"
    steps = re.findall(r'script: quest "The broken sword" (under way step \d|done step \d)', out)
    want = ['under way step 1', 'under way step 2', 'under way step 3', 'under way step 3', 'done step 4']
    if steps != want:
        return f'the quest went {steps}, not {want}'
    # The bandits drop 10 NP each where they fall: the hero may pick some up by the end.
    nps = re.findall(r'script: (\d+) NP', out)
    if nps[:2] != ['500', '475'] or len(nps) != 3 or int(nps[2]) not in range(575, 636, 10):
        return f"the NeoPoints went {nps}, not 500, 475 (a Red Juppie bought) and 575 (the quest's 100) with any of the bandits' 10s picked up"
    # A first Red Juppie is held up and told of (SPEC-0050 section 3 step 5): the stall keeper's thanks wait for that.
    bought, thanks = re.search(r'EVENT 32 of 91000 ran on tick (\d+)', out), re.search(r'TEXT on tick (\d+): Stall keeper: Thank you kindly!', out)
    if not bought or not thanks or int(thanks[1]) < int(bought[1]) + 120:
        return f"the stall keeper's thanks came with the item's own card up ({bought and bought[1]}, {thanks and thanks[1]})"
    spawned = re.findall(r'SPAWN 20 wave (\d) enemy (\d)', out)
    if sorted(spawned) != [(w, e) for w in '12' for e in '123']:
        return f'the bandits that came were {spawned}, not three in each of two waves'
    if 'CLEARED 20 wave 2 of 2' not in out:
        return "the spawner's second wave was never cleared"
    return None


# Part 59: the land's own doors, brought in as pieces: a door piece that is the land's tavern door (door 1) and a box
# event whose action takes the land's door 8 (a house); story flag 136 opens them (NEOPETS_START_FLAGS).
LAND_DOORS_LEVEL = (
    'name "Land doors"\n'
    'base 1023\n'
    'start at -118 27.6 490 turn -133 0 0\n'
    'door 1 land 1 at -125.99 24.38 482.04 turn 47 0 0 size 5.33 9.4 1\n'
    'event 2 box at -100 27.6 470 size 4 6 4 once do landdoor 8'
)
TEST_LEVELS['land_doors'] = {91000: LAND_DOORS_LEVEL}
EDITOR_SCRIPTS['land_doors'] = '''world open 91000
wait 2
play
wait 2
hero
hero to -124.5 25 483.5
wait 1
pad SQUARE
wait 10
hero
hero to 5.5 0.2 8.3
wait 1
pad SQUARE
wait 10
hero
hero to -100 28 470
wait 10
hero
hero to 0 0.2 18
wait 1
pad SQUARE
wait 10
hero
shot private/shots/p59_land_doors.png
'''


def land_doors_taken(out):
    """Part 59: in world 91000 on Meridell Village's land, the door piece that is the land's door 1 takes the hero
    into the inn (1150) by the land's own door script, and its way out brings him back to that door in world 91000;
    the box event's `landdoor 8` takes him into the house 1140, and its way out brings him back to door 8."""
    heroes = re.findall(r'script: hero at (\S+) \S+ (\S+) in world (\d+)( \(the land of user world 91000\))?', out)
    if len(heroes) != 5:
        return f'{len(heroes)} hero reports, not 5'
    land = lambda h: h[2] == '1023' and h[3] != ''
    near = lambda h, x, z: math.hypot(float(h[0]) - x, float(h[1]) - z) < 7
    if not land(heroes[0]):
        return f"the hero didn't start in world 91000 on the village's land: {heroes[0]}"
    if heroes[1][2] != '1150':
        return f"the land's door 1 didn't take the hero into the inn (1150): {heroes[1]}"
    if not (land(heroes[2]) and near(heroes[2], -125.99, 482.04)):
        return f"leaving the inn didn't bring the hero back to the land's door 1 in world 91000: {heroes[2]}"
    if heroes[3][2] != '1140' or 'LANDDOOR 8 of 1023' not in out:
        return f"the event's landdoor 8 didn't take the hero into the house (1140): {heroes[3]}"
    if not (land(heroes[4]) and near(heroes[4], -27.92, 390.8)):
        return f"leaving the house didn't bring the hero back to the land's door 8 in world 91000: {heroes[4]}"
    return None

# Part 63: an event on a three-wave spawner set to each wave, then to one wave (at first the last) by the Inspector's
# trigger choices. Its folder is its own: part 28's arena has 'waves' (sharing it, this level took the arena's place).
TEST_LEVELS['wave_events'] = {91000: 'name "Waves"\nspawner 4 character 772 3 waves 3 at 0 0 6 size 10 4 10\nevent 5 enter do heal'}
EDITOR_SCRIPTS['wave_events'] = '''world open 91000
wait 2
pick 5
event trigger 11
wait 0.5
hierarchy
shot private/shots/p63_each_wave.png
event trigger 26
wait 0.5
hierarchy
shot private/shots/p63_one_wave.png
wait 1
'''


def waves_said(out):
    """Part 63: the trigger button's "Each wave cleared" writes `cleared 4` and "One wave cleared" writes `cleared 4 3`
    (spawner 4's last of three waves); the Hierarchy names the event by each."""
    rows = re.findall(r'script: row \d+ \S+ 5 "([^"]*)"', out)
    if 'Event 5 (each wave cleared)' not in rows or 'Event 5 (one wave cleared)' not in rows:
        return f"the event's rows were {rows}, not each wave then one wave"
    text = open(os.path.join(LEVELS, 'wave_events', '91000.txt'), encoding='utf-8').read()
    if not re.search(r'^event 5 cleared 4 3\b', text, re.M):
        return 'the saved event is ' + repr([l for l in text.splitlines() if l.startswith('event 5')]) + ", not `cleared 4 3`"
    return None

# Part 62: Sir Aldwin (1031 0, who wanders the village's ways with `own`) standing at his place in 91001 (`own stay`),
# and kept within 5 of it in 91000 (`own stay 5`), where event 3 walks him off to point 2 and sends him `home`. Meridell
# Village's townsfolk have no talk routine in this build, so the talk is Oscar's (724 0) on Bogshot Village's land in
# 91002 (`own stay`).
STAY_ALDWIN = 'add 1 character 1031 0 at -109.075264 27.506184 529.80316 turn 180 0 0 own stay'
TEST_LEVELS['stay'] = {
    91001: 'name "Stays"\nbase 1023\nstart at 40 28 412 turn 0 0 0\n' + STAY_ALDWIN,
    91000: (
        'name "Stays near"\nbase 1023\nstart at 40 28 412 turn 0 0 0\n' + STAY_ALDWIN + ' 5\n'
        'point 2 at -97 27.5 537 turn 90 0 0\n'
        'event 3 timer never do walk 1 2 wait; wait 6; home 1 wait'
    ),
    91002: 'name "Stays and talks"\nbase 722\nstart at 2482.3188 115.15639 -1092.5557 turn 26.4 0 0\nadd 1 character 724 0 at 2463.5935 115.97135 -1063.7754 own stay',
}
EDITOR_SCRIPTS['stay'] = '''world open 91001
wait 2
play
wait 15
characters
world open 91000
wait 2
play
wait 25
characters
fire 3
wait 5
characters
wait 12
characters
world open 91002
wait 2
play
wait 8
hero to 2463.59 117 -1066.0
wait 1.5
story
pad SQUARE 0.1
wait 2
story
'''


def stay_kept(out):
    """Part 62: `own stay` keeps Sir Aldwin within 0.6 of his place for 15 seconds; `own stay 5` keeps him within 7 for
    25; event 3 walks him to point 2 (beyond 5: the stay leaves a walked character alone) and `home` brings him back
    within 1.5; Oscar with `own stay` on Bogshot's land keeps his own talk (the Talk caption, then the text box)."""
    home = (-109.075264, 529.80316)
    spots = [[(float(x), float(z)) for x, z in re.findall(r'script: character "Sir Aldwin" at (\S+) \S+ (\S+)', part)] for part in re.split(r'script: \d+ characters in world', out)[1:]]
    if len(spots) != 4 or any(len(s) != 1 for s in spots):
        return f'Sir Aldwin was listed {spots}, not once in each of 4 lists'
    d = [math.hypot(s[0][0] - home[0], s[0][1] - home[1]) for s in spots]
    if d[0] > 0.6:
        return f'with own stay he went {d[0]:.1f} from his place'
    if 'square caption "Talk"' not in out or 'text box open' not in out:
        return "Oscar with own stay didn't keep his own talk (no Talk caption, or no text box after Square)"
    if d[1] > 7:
        return f'with own stay 5 he went {d[1]:.1f} from his place'
    if math.hypot(spots[2][0][0] + 97, spots[2][0][1] - 537) > 2:
        return f'event 3 walked him to {spots[2][0]}, not to point 2 at -97 537'
    if d[3] > 1.5:
        return f'home left him {d[3]:.1f} from his place'
    return None

# Part 61: a spawner on Meridell Village's open grass east of the road, where no walking mesh reaches, one whose box
# covers the inn (the Blue Unicorn) and its yard, and the river with god mode on.
OPEN_GROUND_LEVEL = (
    'name "Open ground"\n'
    'base 1023\n'
    'start at 40 28 412 turn 0 0 0\n'
    'spawner 20 character 772 3 count 2 alive 2 every 0.5 waves 1 at 116 27.5 430 size 8 6 8\n'
    'spawner 21 character 772 3 count 4 alive 4 every 0.5 waves 1 at -135 27.5 474 size 18 6 18'
)
TEST_LEVELS['open_ground'] = {91000: OPEN_GROUND_LEVEL}
EDITOR_SCRIPTS['open_ground'] = '''world open 91000
wait 2
play
wait 2
god
hero to 116 28 430
wait 7
hero
characters
shot private/shots/p61_open_ground.png
hero to -127 28 467
wait 8
hero
characters
shot private/shots/p61_inn.png
hero to 40 28 412
wait 2
hero to -10 28 458
wait 4
hero
'''


def open_ground_fought(out):
    """Part 61: the grass spawner's two bandits come off the walking mesh and reach the hero; the four of the box over
    the inn all come where they see him (not inside its walls) and reach him in its yard; with god mode on, the river
    puts the hero back where he last stood on dry ground (the road at 40 412), not dead."""
    for spawner, n in (('20', 2), ('21', 4)):
        made = re.findall(rf'SPAWN {spawner} wave 1 enemy (\d)', out)
        if len(made) != n:
            return f'spawner {spawner} brought {len(made)} bandits, not {n}'
    heroes = [(float(x), float(z)) for x, _, z in re.findall(r'script: hero at (\S+) (\S+) (\S+) in world', out)]
    if len(heroes) != 3:
        return f'{len(heroes)} hero reports, not 3'
    lists = re.split(r'script: \d+ characters in world', out)[1:]
    if len(lists) != 2:
        return f'{len(lists)} character lists, not 2'
    # (One of the four may be waiting its turn about 10 off, SPEC-0038 Behavior 45.)
    for k, want, near in ((0, 2, 5.0), (1, 3, 8.0), (1, 4, 12.0)):
        hx, hz = heroes[k]
        bandits = [(float(x), float(z)) for x, z in re.findall(r'script: character "Bandit" at (\S+) \S+ (\S+)', lists[k])]
        close = [b for b in bandits if math.hypot(b[0] - hx, b[1] - hz) <= near]
        if len(close) < want:
            return f'only {len(close)} bandits within {near} of the hero at {hx} {hz} (of {bandits}), not {want}'
    if 'GODSAFE' not in out:
        return "god mode didn't put the hero back on dry ground from the river"
    x, z = heroes[2]
    if math.hypot(x - 40, z - 412) > 3:
        return f'after the river the hero was at {x} {z}, not back at 40 412'
    return None

# Part 60: Fyora's Palace Gardens (1300) brought in as a new world of the user's in an empty folder (its stalls' stock
# as priced items in shop pieces), then played: a Red Juppie bought from the brought-in stall for its 25.
TEST_LEVELS['shop_import'] = {}
TEST_FRESH = ['shop_import', 'crokabek']
# The Whinny races mod's Crokabek Shoot (play/gallery.rs): the mod's own racetrack (an empty levels folder), Square on
# the white line with Tor alone (refused by a new game's swap mode), with the mode free but no wand (refused), then with
# Roberta's wand: Tor hands over, the test aim (NEOPETS_GALLERY_AIM) shoots, and Triangle stops in round 2.
TEST_LEVELS['crokabek'] = {}
EDITOR_SCRIPTS['crokabek'] = '''wait 2
world warp 92000
wait 6
hero to 53.69 0.3 141.39
wait 2
pad SQUARE
wait 1
swap free
pad SQUARE
wait 1
give 111
pad SQUARE
wait 40
pad TRIANGLE
wait 2
'''
# Part 76 (text that fits): a world of the user's with two `say`s of Tor's, each fired by the script (their boxes are
# out of the way): one short line that fits the dialogue box, and one too long for it (more lines than the box shows
# with its Next row on the screen).
TEXTFIT_SHORT = 'Hello there! Lovely day for a walk.'
TEXTFIT_LONG = ('Welcome to the meadow, traveller. The wind here carries the smell of the sea from far away, and on a clear '
                'day you can see the towers of Meridell over the hills. Many have walked this path before you, and few came '
                'back the same. Take this lantern, and keep it lit when the sun goes down, for the woods grow dark and the '
                'paths turn about themselves. If you find the old well, drop a coin in it and make a wish, for they say it '
                'listens to those who are kind.')
TEST_LEVELS['textfit'] = {91000: 'name "Text that fits"\nstart at 0 0 0\n'
                                 f'event 3 box at 300 0 300 size 2 2 2 do say "Tor" "{TEXTFIT_SHORT}"\n'
                                 f'event 4 box at 300 0 -300 size 2 2 2 do say "Tor" "{TEXTFIT_LONG}"\n'}
# Played: the short line's box opened and read, closed, then the long line's, each pictured once typed out.
EDITOR_SCRIPTS['textfit'] = '''world open 91000
wait 6
play
wait 3
fire 3
wait 4
textbox
shot private/shots/textfit_short.png
pad SQUARE 0.1
wait 2
textbox
fire 4
wait 30
textbox
shot private/shots/textfit_long.png
'''
# Part 64 (the user: "is there the ability to save and load levels yet?"): the File menu in world 91000 of the user's.
# Opened, a version of it as it was found is kept; a box makes it changed; Save keeps a version; two more boxes,
# then Revert to saved takes them away; the version as found brought back, and saved; the menu pictured; the Saved
# versions folder listed; Save as makes world 91001, "Files copy", and opens it; Your worlds lists both; Open goes to
# Meridell Village (1023) with the editor open there, and the Game worlds folder lists the game's worlds.
EDITOR_SCRIPTS['files'] = '''world open 91000
wait 6
editor
wait 3
file versions
box
wait 1
file versions
file save
file versions
box
box
wait 1
file versions
file revert
wait 1
file versions
file version 1
wait 1
file versions
file save
file versions
filemenu on
wait 1
shot private/shots/files_menu.png
filemenu off
project Saved versions
wait 1
add print
file saveas
wait 8
file versions
project Your worlds
wait 1
add print
file open 1023
wait 40
file versions
project Game worlds
wait 2
add print
'''

# Report 405 (the user: "I want the ability to click on a model and add it to my favorites. or click on multiple
# things and add it to a prefab"): in Meridell Village (1023) the level's own placed object 4 and scenery piece
# 0.3274560.2 (the one in the report's picture) picked, their Model sections read, each put in Favourites; a kit wall
# of the level's own (0.3461504.0) read and duplicated; the scenery piece and the object picked together, saved as a
# prefab and copied to the clipboard; the object duplicated; the Favourites folder listed.
EDITOR_SCRIPTS['r405'] = '''world warp 1023
wait 8
editor
wait 30
pick object 4
model print
favourite
wait 1
model print
pick scenery 0 3274560 2
model print
favourite
wait 1
model print
pick scenery 0 3461504 0
model print
copy
wait 1
model print
pick scenery 0 3274560 2
pick also object 4
prefab save Test 405
clip copy
clip print
pick object 4
focus
wait 2
copy
wait 1
model print
shot private/shots/r405_copy.png
add folder 0
wait 1
add print
'''

# Part 71 (names for the disc's things): a levels folder of its own with no names at first; the command-line tools
# run before the level script (`TOOL_RUNS`): models 909 12 and 909 14 and character 534 0 named with tags (one answer
# as JSON), a model the catalogue doesn't have refused, one named and its name cleared; the catalogue searched by a
# tag, every kind by a word as JSON, and world 909's models not named yet with their contact sheet pages. Then in the
# editor (Ellis Family Farm, 909): the Project's This world folder searched for the names, pictured, the first tile
# renamed from the search box with new tags, the names file read back by a script, and a name set while the editor is
# open (as an AI would) found in the Project within a second.
TEST_LEVELS['names'] = {}
TOOL_RUNS = {
    'names': [
        ['--level-name', 'model', '909', '12', 'Test model one', 'tags', 'test,', 'alpha'],
        ['--level-name', 'model', '909', '14', 'Test model two', 'tags', 'test,', 'beta', '--json'],
        ['--level-name', 'character', '534', '0', 'Test critter', 'tags', 'test'],
        ['--level-name', 'model', '909', '99', 'Nothing here'],
        ['--level-name', 'model', '909', '9', 'Gone soon'],
        ['--level-name', 'model', '909', '9', '--clear'],
        ['--level-catalog', 'model', '--find', 'alpha'],
        ['--level-catalog', 'find', 'test', '--json'],
        ['--level-catalog', 'find', 'gone'],
        ['--level-catalog', 'model', '909', '--unnamed', '--json'],
    ],
}
# The files a scenario's tools start without (each run starts with no names).
TOOL_FRESH = {'names': ['names.txt']}
EDITOR_SCRIPTS['names'] = """world warp 909
wait 8
editor
wait 30
add search test model
wait 4
add print
shot private/shots/p71_names.png
add pick 0
add name Renamed one tags test, gamma
add enter
wait 2
names find gamma
names set model 909 6 Live name tags delta
wait 2
add search delta
wait 1
add print
shot private/shots/p71_names_live.png
"""


def names_checked(out):
    """Part 71: names set by --level-name (a model the catalogue doesn't have refused, a name cleared), found by tag
    and word (as JSON too), the models not named yet with their pages of world 909's contact sheet (48 a page, in
    catalogue order); in the editor the named tiles found by the Project's search with their names over their own
    words, one renamed from the search box, a name set by a script while the editor is open shown within a second,
    and the names file as it ends."""
    import json
    # A tool's own lines (its block ends at the next `tool:`).
    own = r'\n(?:(?!tool: )[^\n]*\n)*?'
    steps = [r'tool: --level-name model 909 12 Test model one tags test, alpha \(exit 0\)' + own + r'model 909 12 "Test model one" tags test, alpha\n',
             r'tool: --level-name model 909 99 Nothing here \(exit 1\)' + own + r"model 909 99 isn't in the catalogue \(--level-catalog model 909 lists world 909's\)",
             r'tool: --level-name model 909 9 --clear \(exit 0\)' + own + r'model 909 9 has no name now',
             r'tool: --level-catalog model --find alpha \(exit 0\)' + own + r'model 909 12 about [^\n]*\(Ellis Family Farm\)  "Test model one" tags test, alpha\n',
             r'tool: --level-catalog find gone \(exit 1\)' + own + r'Nothing named so']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    answers = [json.loads(l) for l in out.splitlines() if l.startswith('{')]
    two = [a for a in answers if a.get('line') == 'model 909 14 "Test model two" tags test, beta']
    if len(two) != 1 or two[0].get('tags') != ['test', 'beta'] or two[0].get('numbers') != [909, 14]:
        return f'--level-name ... --json answered {two}'
    # The catalogue's answers (part 65's entries, each with its line) apart from --level-name's (each with its file).
    found = sorted(a['key'] for a in answers if a.get('name') and 'sheet' not in a and 'file' not in a)
    if found != ['character 534 0', 'model 909 12', 'model 909 14']:
        return f'--level-catalog find test --json found {found}'
    unnamed = [a for a in answers if 'sheet' in a]
    keys = [a['key'] for a in unnamed]
    if len(unnamed) != 15 or 'model 909 12' in keys or 'model 909 14' in keys or 'model 909 9' not in keys:
        return f'the models of 909 not named yet were {keys}'
    last = unnamed[-1]
    if (last['key'], last['sheet'], last['page'], last['tile'], last['sheet_all']) != ('model 909 22', 'model 909', 1, 17, 'model all'):
        return f'the last model of 909 is on {last}'
    # The editor: the search finds both named models, each tile its name (a name longer than a tile's line takes both
    # of its lines; a short one has its number under it).
    for n, o, t in (('one', 12, 'alpha'), ('two', 14, 'beta')):
        if not re.search(rf'add window: Ellis Family Farm, object {o} \| [^\n]*\| named "Test model {n}" tags test, {t} \(model 909 {o}\) \| tile "Test model {n}"\n', out):
            return f'the Project search for "test model" has no tile of model 909 {o} named "Test model {n}"'
    # The script's lines and the Project's log lines come on different streams: each looked for on its own.
    for p in (r'add window: model 909 12 is "Renamed one" now, tags test, gamma \(kept in \S*names\.txt\)',
              r'script: 3 named things in \S*names\.txt, 1 found\s+script: model 909 12 "Renamed one" tags test, gamma',
              r'script: named model 909 6 "Live name" tags delta',
              r'add window: Ellis Family Farm, object 6 \| [^\n]*\| named "Live name" tags delta \(model 909 6\) \| tile "Live name\\nObject 6"'):
        if not re.search(p, out):
            return f'no {p}'
    try:
        text = open(os.path.join(LEVELS, 'names', 'names.txt'), encoding='utf-8').read()
    except OSError:
        return 'no names.txt written'
    want = ('neo-rs names 1\ncharacter 534 0 "Test critter" tags test\nmodel 909 6 "Live name" tags delta\n'
            'model 909 12 "Renamed one" tags test, gamma\nmodel 909 14 "Test model two" tags test, beta\n')
    if text != want:
        return f'names.txt ends as {text!r}'
    return None

# Part 67 (changes as operations): the world the scenario's batches made, open in the editor; a batch written from
# outside (`--level-op`, run by `level_ops_run` when the script says it is ready) and one by the script's own `op`
# each make one undo step, and two undos take both back.
EDITOR_SCRIPTS['level_ops'] = '''world open 91000
wait 6
editor
wait 3
history
log ready for the batch
wait 12
history
op [{"op": "add", "line": "point _ at 5 0 5"}, {"op": "set", "id": 1, "hide": true}]
wait 2
history
undo
wait 1
history
undo
wait 1
history
'''

# Part 75 (the player bot): `--level-playtest` on part 58's rebuild of Meridell Village (91000) finishes its quest
# from a new game with a Squire's Sword and three Kauvara's Potions (with the Wooden Sword alone its playtest said the
# hero fell to the six bandits: part 58's scenario fought them with `god` and `defeat`); a copy made impossible (91001: event 31, which moves step 1 on once the three
# pieces are found, taken out) reports being stuck, with why and a picture from above; goals a world doesn't have are
# refused. Then in the editor, the script's `playtest` turns the bot on in a small flat world (91002) and it reaches
# a point in real time. The rebuild here has the sword's three pieces on the road beside where part 58 put them: there
# they lie on top of a rack, a fence and a wooden frame 9 to 18 above the road, which the bot finds no way up to (its
# first playtest said so: "no route", with pictures); part 58's own scenario put the hero up there with `hero to`.
PLAYBOT_LEVEL = (REBUILD_LEVEL.replace('item 40 at -35.70717 36.657326 512.37756', 'item 40 at -30 27.6 522')
                 .replace('item 41 at 1.2854494 45.57813 517.11914', 'item 41 at -8 27.6 525')
                 .replace('item 43 at -8.454188 36.705 550.0041', 'item 43 at -13.2 27.6 550.2'))
TEST_LEVELS['playbot'] = {
    91000: PLAYBOT_LEVEL,
    91001: '\n'.join(l for l in PLAYBOT_LEVEL.split('\n') if not l.startswith('event 31 ')),
    91002: 'name "Walk"\nstart at 0 0 0\npoint 1 at 14 0 8\n',
}
TOOL_RUNS['playbot'] = [
    ['--level-playtest', '91000', 'quest', 'The broken sword', '--give', '99', '--give', '58', '--give', '58', '--give', '58', '--json'],
    ['--level-playtest', '91000', 'quest', 'The broken sword', '--give', '99', '--give', '58', '--give', '58', '--give', '58', '--solve', '--json'],
    ['--level-playtest', '91001', 'quest', 'The broken sword', '--give', '98', '--ticks', '20000', '--json'],
    ['--level-playtest', '91000', 'quest', 'No such quest', 'fight', '10', '--json'],
    ['--level-playtest', '91002', 'reach', '1'],
]
EDITOR_SCRIPTS['playbot'] = '''world open 91002
wait 2
play
wait 3
playtest reach 1
wait 10
playtest
playtest off
'''


def playbot_checked(out):
    """Part 75: the bot finishes the rebuild's quest (each step in order, the bandits fought) and every line of its
    answer is JSON; the impossible copy ends stuck with nothing to do, why naming step 1, and a picture of the place
    that is a PNG file; goals the world doesn't have are an error with a fix; in words the small world's goal is
    reached; in the editor the script's `playtest` reaches point 1. The pictures are deleted after."""
    import json
    blocks = re.split(r'^tool: ', out, flags=re.M)
    def answers(prefix):
        block = next((b for b in blocks if b.startswith(prefix)), None)
        if block is None:
            return None, f'no run of {prefix}'
        lines = [l for l in block.splitlines()[1:] if l.strip()]
        objs = []
        for l in lines:
            if not l.startswith('{'):
                continue
            try:
                objs.append(json.loads(l))
            except ValueError:
                return None, f'{prefix} printed a line that is not JSON: {l[:120]}'
        return objs, None
    done, problem = answers('--level-playtest 91000 quest The broken sword --give 99 --give 58 --give 58 --give 58 --json (exit 0)')
    if problem:
        return problem
    # (A thing it gave up on for a while on the way has a picture too: none is kept.)
    for p in {d['picture'] for d in done if d.get('picture')}:
        os.remove(p)
    summary = done[-1] if done else {}
    if summary.get('ended') != 'all goals reached' or summary.get('reached') != 1:
        stuck = [d for d in done if 'stuck' in d]
        return f'the rebuild\'s quest ended {summary.get("ended")} ({stuck[:2]})'
    steps = [(d['step'], d['done']) for d in done if d.get('did') == 'quest']
    if steps != [(1, False), (2, False), (3, False), (4, True)]:
        return f'the quest went {steps}'
    if not any(d.get('did') == 'fight' for d in done) or not any(d.get('did') == 'talk' and d.get('character') == 6 for d in done):
        return 'the bot neither fought nor talked to Sir Aldwin (character 6)'
    goal = [d for d in done if 'goal' in d and 'reached' in d]
    if len(goal) != 1 or not goal[0]['reached'] or not goal[0].get('seconds'):
        return f'the goal line was {goal}'
    # Part 73's way through handed to the bot (--solve): the solver's steps from the first talk to the bandits, each
    # done in turn, and the quest finished.
    way, problem = answers('--level-playtest 91000 quest The broken sword --give 99 --give 58 --give 58 --give 58 --solve --json (exit 0)')
    if problem:
        return problem
    for p in {d['picture'] for d in way if d.get('picture')}:
        os.remove(p)
    head = way[0] if way else {}
    if not head.get('way') or head['way'][0] != 'talk 6' or head['way'][-1] != 'clear 20' or head.get('finished') is not True:
        return f"the solver's way handed on was {head}"
    # (The last step's line may not come: the quest done ends the run in the tick the bandits' last wave falls.)
    done_steps = [d.get('step') for d in way if d.get('did') == 'way']
    if way[-1].get('ended') != 'all goals reached' or done_steps != list(range(1, len(done_steps) + 1)) or len(done_steps) < len(head['way']) - 1:
        return f"following the solver's way the run ended {way[-1]} ({[d for d in way if d.get('did') in ('way', 'talk', 'target') or 'stuck' in d]})"
    stuck, problem = answers('--level-playtest 91001 quest The broken sword --give 98 --ticks 20000 --json (exit 0)')
    if problem:
        return problem
    lines = [d for d in stuck if 'stuck' in d]
    if not lines or stuck[-1].get('ended') != 'stuck' or lines[-1]['stuck'] != 'nothing to do':
        return f'the impossible copy ended {stuck[-1:]} with {lines}'
    if 'from step 1' not in lines[-1]['why'] or len(lines[-1].get('at', [])) != 3:
        return f'the impossible copy\'s stuck line was {lines[-1]}'
    pictures = sorted({d['picture'] for d in lines if d.get('picture')})
    if not pictures:
        return f'no picture of the stuck place: {lines}'
    for p in pictures:
        with open(p, 'rb') as f:
            if f.read(8) != b'\x89PNG\r\n\x1a\n':
                return f'{p} is not a PNG file'
    for p in pictures:
        os.remove(p)
    bad, problem = answers('--level-playtest 91000 quest No such quest fight 10 --json (exit 1)')
    if problem:
        return problem
    if len(bad) != 1 or 'nothing in the world is quest "No such quest"' not in bad[0].get('error', '') or "piece 10 isn't a spawner" not in bad[0]['error'] or not bad[0].get('fix'):
        return f'goals the world does not have were answered {bad}'
    if not re.search(r'tool: --level-playtest 91002 reach 1 \(exit 0\)\n(?:[^\n]*\n)*?Goal `reach 1`: reached after [\d.]+ s\nWorld 91002: 1 of 1 goals reached; all goals reached', out):
        return 'the small world\'s goal was not reached in words'
    if not re.search(r'script: playtest on in world 91002: reach 1', out):
        return 'the script\'s playtest did not start'
    if not re.search(r'script: playtest \{"goal":"reach 1","reached":true', out):
        return 'the script\'s playtest did not reach point 1'
    return None


EDITOR_SCRIPTS['shop_import'] = '''world warp 1300
wait 10
editor
world land
wait 3
play
wait 2
np 500
hero to 197.44 1533 -20.5
wait 1.5
pad SQUARE
wait 2
np
hero
shot private/shots/p60_shop.png
'''


def shop_imported(out):
    """Part 60: world 1300's land made into world 91000 with its stalls' stock: the potionmaker's three and the
    shopkeeper's five items at their prices in two shop pieces, the first kept by the potionmaker; played, the Red
    Juppie is bought for 25."""
    if 'script: world 91000 is built on the land of world 1300' not in out:
        return "world 1300's land wasn't made into world 91000"
    try:
        text = open(os.path.join(LEVELS, 'shop_import', '91000.txt'), encoding='utf-8').read()
    except OSError:
        return 'no 91000.txt written'
    sale = sorted(re.findall(r'^add \d+ item (\d+) at .* price (\d+)$', text, re.M))
    want = sorted([('56', '500'), ('52', '150'), ('51', '150'), ('150', '25'), ('146', '60'), ('149', '20'), ('157', '40'), ('153', '75')])
    if sale != want:
        return f'the items for sale brought in were {sale}, not {want}'
    shops = re.findall(r'^shop \d+( keeper \d+)? at ', text, re.M)
    if len(shops) != 2 or not shops[0]:
        return f'the shops brought in were {shops}, not two (the first with its keeper)'
    nps = re.findall(r'script: (\d+) NP', out)
    if nps != ['500', '475']:
        return f'the NeoPoints went {nps}, not 500 then 475 (a Red Juppie bought)'
    return None


def campaign_played(out):
    """Part 51: the map picture saved and the world's map page with its icons, the title offering the campaign and its
    New Game starting it in world 91000 at point 1 with its flag, value and items, an area exit to world 91001's point 5,
    and the credits rolling with the campaign's lines first."""
    if not re.search(r'script: map picture of world 91000 saved to .*91000\.map\.png \(512 x 448', out):
        return 'no map picture of world 91000 saved'
    if not re.search(r"script: page \d+ \(map area 1000, the user's map of world 91000 with 2 icons", out):
        return "world 91000's map page with its 2 icons wasn't open"
    if not re.search(r'script: the title \(the campaign "Two Glens" offered\)', out):
        return "the title didn't offer the campaign"
    reports = re.findall(r'campaign "Two Glens": world (\d+) at (\S+) (\S+) (\S+), a campaign\'s game (\w+), flags (\d+) of (\d+) as set, values (\d+) of (\d+), items (\d+) of (\d+) held, (\d+) NP', out)
    if len(reports) < 2:
        return f'{len(reports)} campaign reports, not 2'
    w, x, y, z, ours, f, fn, v, vn, i, n, np = reports[0]
    if w != '91000' or abs(float(x)) > 1.5 or abs(float(z) - 10) > 1.5 or ours != 'yes':
        return f"the new game isn't the campaign's in world 91000 at point 1: {reports[0]}"
    if (f, v, i) != (fn, vn, n) or int(np) < 250:
        return f"the campaign's flag, value, items or Neopoints aren't as it set them: {reports[0]}"
    w, x, y, z = reports[1][:4]
    if w != '91001' or abs(float(x)) > 1.5 or abs(float(z) - 8) > 1.5:
        return f"the area exit didn't take the hero to world 91001's point 5: {reports[1]}"
    pages = re.findall(r'script: page \d+ \(map area -?\d+[^)]*; (\d+) credit rows, the first "([^"]*)"\)', out)
    if not pages or pages[-1][1] != 'Two Glens':
        return f"the credits don't start with the campaign's lines: {pages[-1:]}"
    return None


def music_traced(out):
    """The level's music and sounds, in order: the world's music on arrival; two stingers asked for in one tick (the
    second refused while the first plays); a main-bank sound, one from another bank at point 2, and a loop that sounds
    until its stop; the point's own waterfall loop stopped and brought back; the music zones' music and silence as the
    hero is put in them; the world's music again outside; an event's music for a while (and its stinger), and the
    world's back. The voices the cue engine keeps show the loops on and off."""
    steps = [r'MUSIC tick \d+: music 11 from the world: row \d+, bank Some\(\d+\)', r'STING 2 on tick \d+: asked for', r'STING 5 on tick \d+: refused',
             r'SOUND 142 from None on tick \d+: started', r'SOUND 2 of bank 416 from Some\(\[-5\.0, 0\.0, 0\.0\]\) on tick \d+: started',
             r'SOUND tick (\d+): loop 4 of bank 426 from None on', r'stingers \[2\] on tick \d+',
             r'SOUND tick (\d+): loop 4 of bank 426 from None stopped', r"SOUND tick (\d+): point 1's own sound 0 stopped",
             r"SOUND tick (\d+): point 1's own sound 0 on again",
             r'MUSIC tick \d+: music 18 from music zone 3: ', r'MUSIC tick \d+: off from music zone 4: row \d+, bank None \(stop\)',
             r'MUSIC tick \d+: bank Some\(\d+\) at \d+ \(faded out\)', r'MUSIC tick \d+: music 11 from the world: ',
             r'MUSIC tick \d+: an event chose music 6', r'STING 7 on tick \d+: asked for', r'stingers \[7\] on tick \d+', r'MUSIC tick \d+: music 6 from an event: ',
             r"MUSIC tick \d+: an event chose the level's own", r'MUSIC tick \d+: music 11 from the world: ']
    at, ticks = 0, []
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
        if m.groups():
            ticks.append(int(m.group(1)))
    loop_on, loop_off, own_off, own_on = ticks
    voices = [(int(t), v) for t, v in re.findall(r'^VOICES tick (\d+) \([^)]*\): (\[[^\]]*\])', out, re.M)]
    def sounding(v, block, cue):
        return re.search(rf'"{block}:{cue} #\d+ vol \d+ ch \d+( done)?"', v) is not None
    checks = [(loop_on + 5, loop_off, 426, 4, True, 'the loop'), (loop_off + 30, own_on, 426, 4, False, 'the stopped loop'),
              (60, own_off, 405, 0, True, "point 1's waterfall"), (own_off + 30, own_on, 405, 0, False, "point 1's stopped waterfall"),
              (own_on + 5, 499, 405, 0, True, "point 1's waterfall again")]  # till the hero is put in the zones, out of its reach
    for lo, hi, block, cue, on, what in checks:
        seen = [sounding(v, block, cue) for t, v in voices if lo <= t <= hi]
        if not seen or any(s != on for s in seen):
            return f'{what} ({block}:{cue}) is not {"sounding" if on else "silent"} in every VOICES line from tick {lo} to {hi}: {seen}'
    return None


def sounds_named(out):
    """The editor's sound list: names given, taken away and kept in the levels folder's names file; the Sounds folder
    names its tiles with them (the named first), one named again from the search box; a sound played as a tile's
    double-click plays it, its bank read from the disc (a hidden window has no sound, so it doesn't start); the
    picked event's actions shown with the names; a music zone's settings and the sounds report's music."""
    steps = [r'script: Sound 0 of bank 405 is "Waterfall" now', r'script: Sound 142 of bank 347 is "Chest open" now', r'script: Sound 143 of bank 347 has no name now',
             r'script: 2 sound names in \S*sounds\.txt\s+script: sound 347 142 "Chest open"\s+script: sound 405 0 "Waterfall"',
             r'script: 2 sound names in \S*sounds\.txt\s+script: sound 347 142 "Chest open"\s+script: sound 405 0 "Big fall"',
             r'script: sound 0 of bank 405  "Big fall" asked for', r'script: Sound 0 of bank 405 \(in sound slot \d+, read after \d+ frames\): not started',
             r'script: music 11 from the world: ', r'script: music off from music zone 3: ']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    # The add window's list goes to the log, not with the script's lines: the search's first tile is the named one.
    first = re.search(r'add window: ([^\n]*)', out)
    if not first or not first.group(1).startswith('Waterfall | bank 405 sound 0, an area'):
        return f'the search for "water" lists {first.group(1) if first else "nothing"} first, not the sound named Waterfall'
    return None


def groups_checked(out):
    """The Hierarchy's groups and layers: the file's groups shown as a tree (a hidden box's own hide, a locked ramp's
    lock); a row dragged onto a group goes in it; a group's eye clicked hides what it holds (its skeleton gone from the
    editor's world); a search by words keeps the rows found and the groups they are in; a group made of the pick, undone
    and done again; a group picked and Deleted with its pieces, and undone; a group taken away (what it held to the
    group it was in), undone; renamed by a script and in place (F2); a piece locked; the solids' layer hidden; a group
    folded shut; in play the hidden skeleton is there (the game the same), and gone again back in the editor; a row
    dragged onto the world's row goes to the top; and the file has the group and editor lines."""
    W = '0 world 91000 "World 91000: Groups"'
    box6, stalls, skel, box2 = '1 box 6 "Box 6" hide', '2 group 21 "Stalls" hide', '3 character 1 "C" hidden', '3 box 2 "Box 2" hidden'
    want = [
        [W, '1 event 4 "Gate event"', box6, '1 group 20 "Market"', '2 ramp 3 "Ramp 3" lock', '2 group 21 "Stalls"', '3 character 1 "C"', '3 box 2 "Box 2"'],
        [W, box6, '1 group 20 "Market"', '2 ramp 3 "Ramp 3" lock', '2 event 4 "Gate event" picked', '2 group 21 "Stalls"', '3 character 1 "C"', '3 box 2 "Box 2"'],
        [W, box6, '1 group 20 "Market"', '2 ramp 3 "Ramp 3" lock', '2 event 4 "Gate event" picked', stalls, skel, box2],
        [W, box6, '1 group 20 "Market"', stalls, box2],
        [W, box6, '1 group 20 "Market"', stalls, skel, box2],
        [W, box6, '1 group 20 "Market"', stalls, skel, box2, '2 group 22 "Gate" picked', '3 ramp 3 "Ramp 3" lock picked', '3 event 4 "Gate event" picked'],
        [W, box6, '1 group 20 "Market"', '2 ramp 3 "Ramp 3" lock picked', '2 event 4 "Gate event" picked', stalls, skel, box2],
        [W, box6, '1 group 20 "Market"', stalls, skel, box2],
        [W, box6, '1 group 20 "Market"', stalls, skel, box2, '2 group 22 "Gate"', '3 ramp 3 "Ramp 3" lock', '3 event 4 "Gate event"'],
        [W, box6, '1 group 20 "Market"', '2 ramp 3 "Ramp 3" lock', '2 event 4 "Gate event"', stalls, skel, box2],
        [W, box6, '1 group 20 "Bazaar"', '2 group 21 "Tents" hide', skel, box2, '2 group 22 "Gate"', '3 ramp 3 "Ramp 3" hidden lock picked', '3 event 4 "Gate event" lock'],
        [W, box6, '1 group 20 "Bazaar" shut'],
        [W, box6, '1 group 20 "Bazaar"', '2 group 21 "Tents" hide', skel, box2, '2 group 22 "Gate"', '3 ramp 3 "Ramp 3" hidden lock', '3 event 4 "Gate event" lock'],
        [W, '1 event 4 "Gate event" lock picked', box6, '1 group 20 "Bazaar"', '2 group 21 "Tents" hide', skel, box2, '2 group 22 "Gate"', '3 ramp 3 "Ramp 3" lock'],
    ]
    got = [[re.sub(r'character 1 "[^"]*"', 'character 1 "C"', r) for r in re.findall(r'script: row ([^\n]*)', b)] for b in re.split(r'script: hierarchy \d+ rows[^\n]*', out)[1:]]
    if len(got) != len(want):
        return f'{len(got)} Hierarchy prints, not {len(want)}'
    for k, (g, w) in enumerate(zip(got, want)):
        if g != w:
            return f'Hierarchy print {k + 1} is {g}, not {w}'
    counts = re.findall(r'script: (\d+) characters in world 91000', out)
    if counts != ['1', '0', '1', '0']:
        return f'the characters standing were {counts}, not 1 in the editor, 0 with Stalls hidden, 1 in play and 0 back in the editor'
    for p in [r'script: layer solid "Solids" 3 hidden', r'script: picture private/shots/p43_layers\.png']:
        if not re.search(p, out):
            return f'no {p}'
    with open(os.path.join(LEVELS, 'groups', '91000.txt'), encoding='utf-8') as f:
        lines = [l for l in f.read().splitlines() if l.startswith(('group ', 'editor '))]
    file_want = ['group 20 "Bazaar"', 'group 21 "Tents" in 20 hide', 'group 22 "Gate" in 20', 'editor 1 in 21', 'editor 2 in 21', 'editor 3 in 22 lock', 'editor 4 lock', 'editor 6 hide']
    if lines != file_want:
        return f"the file's group and editor lines are {lines}, not {file_want}"
    return None


def browser_checked(out):
    """The Project panel's second round (part 44): the recent list in the levels folder's settings file is read back
    (the coin item it starts with); a search in every folder finds the coin item and the coin bushes, each saying its
    folder; Solid with world 909 keeps that world's solid models only; each thing placed comes first in Recent, once,
    and the file keeps the list with its other line; a tile dragged into the scene is placed there; and Stamp places
    three copies at three spots."""
    # The Project's lines and the actions after them, in the order they ran.
    groups, said = [], []
    for line, act in re.findall(r'add window: ([^\n]*)|NEOPETS_EDITOR_TEST: ([^;\n]*)', out):
        if act:
            groups.append((act.strip(), said))
            said = []
        else:
            said.append(line.strip())
    recents = [s for a, s in groups if a == 'add recent']
    prints = [s for a, s in groups if a == 'add print']
    if len(recents) != 3 or len(prints) != 2:
        return f'{len(recents)} recent lists and {len(prints)} prints, not 3 and 2'
    ends = [[r.split(' | ')[-1] for r in s] for s in recents]
    if ends[0] != ['recent item 47']:
        return f'the recent list read back is {ends[0]}, not the coin item the file starts with'
    if len(ends[1]) != 3 or not re.fullmatch(r'recent effect \d+', ends[1][0]) or ends[1][1:] != ['recent model 699 0', 'recent item 47']:
        return f'after a model and an effect the recent list is {ends[1]}'
    if ends[2] != ['recent model 699 1', 'recent model 699 2', ends[1][0], 'recent model 699 0', 'recent item 47']:
        return f'after a drop and three stamps the recent list is {ends[2]}'
    if not prints[0] or not all(' | in ' in p for p in prints[0]) or not any(p.endswith('| item 47 | in Items') for p in prints[0]) or not any(re.search(r'coin bush \| .* \| in Plants$', p) for p in prints[0]):
        return f'the search for "coin" in every folder lists {prints[0][:3]}'
    if not prints[1] or not all(p.endswith('| in All worlds') and '| world 909,' in p for p in prints[1]):
        return f'Solid and world 909 list {prints[1][:3]}'
    if not re.search(r'NEOPETS_EDITOR_TEST: add stamp on; picked Some\("Added model \d+: object 2 of world 699"\)', out):
        return 'the tile dragged (object 2 of world 699) was not placed where it was let go'
    spots = [tuple(float(v) for v in m) for m in re.findall(r'NEOPETS_EDITOR_TEST: stamped [^;]*; picked Some\("Added model \d+: object 1 of world 699"\); places Piece\(\d+\) Some\(\(\[([-\d.]+), ([-\d.]+), ([-\d.]+)\]', out)]
    if len(spots) != 3 or any(((a[0] - b[0]) ** 2 + (a[2] - b[2]) ** 2) ** 0.5 < 3 for k, a in enumerate(spots) for b in spots[k + 1:]):
        return f'Stamp placed {spots}, not three copies of object 1 at three spots'
    try:
        with open(os.path.join(LEVELS, 'browser', 'level-editor.txt'), encoding='utf-8') as f:
            kept = f.read().splitlines()
    except OSError as e:
        return f'no settings file: {e}'
    if 'grid_step 2' not in kept or [k for k in kept if k.startswith('recent ')] != ends[2]:
        return f'the settings file keeps {kept}'
    return None


def playtest_checked(out):
    """Play here puts the hero where the editor's camera looks; the watch shows the enter event's value, quest, timer
    and counter; an event fired by hand runs its actions and the when after it; a click on the panel turns god mode
    on; fly carries the hero up and ahead and lets him down when it ends; Reset level puts the flag back, forgets the
    values and enters the world again at its start, where the enter event runs again; Play from point 1 stands him on
    it; and each test's log has what ran in it."""
    heroes = [tuple(float(v) for v in m) for m in re.findall(r'script: hero at (\S+) (\S+) (\S+)', out)]
    if len(heroes) != 6:
        return f'the hero was printed {len(heroes)} times: {heroes}'
    here, up, ahead, down, reset, point = heroes
    # The camera at 30 6 0 looks at 30 0 20: the spot is where its line comes within half a unit of the ground.
    if abs(here[0] - 30) > 0.5 or abs(here[2] - 18.75) > 1 or abs(here[1]) > 1:
        return f'Play here put the hero at {here}, not 30 0 18.75'
    if up[1] - here[1] < 4:
        return f'half a second of flying up took the hero from {here} to {up}'
    if ahead[2] - up[2] < 8 or abs(ahead[1] - up[1]) > 0.5:
        return f'a second of flying ahead took the hero from {up} to {ahead}'
    if abs(down[1] - here[1]) > 1:
        return f'with fly off the hero came down to {down}, not the ground'
    if max(abs(reset[0]), abs(reset[2])) > 1:
        return f'after Reset level the hero was at {reset}, not the start'
    if abs(point[0] - 20) > 0.5 or abs(point[2] - 10) > 0.5:
        return f'Play from point 1 put the hero at {point}'
    watch = re.findall(r'script: watch (.*)', out)
    # Three watches of the same lines (as many as the panel has: part 39 added Games).
    n = len(watch) // 3
    if len(watch) != 3 * n or n < 9:
        return f'the watch printed {len(watch)} lines, not 3 times the same 9 or more'
    first, fired, again = watch[:n], watch[n:2 * n], watch[2 * n:]
    want = [(first, ['Values: coins = 3', 'Quests: Bell (started)', 'Counters: Coins: 3 / 5', 'Flags since the test began: on none; off none']),
            (fired, ['Values: coins = 4, rang = 1', 'Quests: Bell (done)', 'Flags since the test began: on 300; off none']),
            (again, ['Values: coins = 3', 'Quests: Bell (started)', 'Flags since the test began: on none; off none'])]
    for lines, wants in want:
        for w in wants:
            if w not in lines:
                return f'the watch has no "{w}": {lines}'
    if not any(l.startswith('Timers: bell 2') for l in first):
        return f'the first watch shows no bell timer: {first}'
    log = re.findall(r'script: log (.*)', out)
    cut = next((i for i, l in enumerate(log) if 'play-test from point 1' in l), None)
    if cut is None:
        return 'the second test\'s log has no "play-test from point 1"'
    one, two = log[:cut], log[cut:]
    for w in ['play-test from 30.0', 'event 2 ran (enter)', 'event 3 fired by hand', 'add coins 1', 'flag 300 on', 'event 4 ran (when)', 'set rang 1',
              'god mode on', 'fly on', 'fly off', 'story flags put back as the test began (1 changed)', 'level state reset; world 91000 entered again']:
        if not any(w in l for l in one):
            return f'the first test\'s log has no "{w}": {one}'
    if sum('event 2 ran (enter)' in l for l in one) != 2:
        return f'the enter event ran {sum("event 2 ran (enter)" in l for l in one)} times in the first test, not twice (before and after the reset)'
    if any('fired by hand' in l for l in two):
        return f'the second test\'s log kept the first\'s: {two}'
    return None


def skies_lit(out):
    """A user's world's sky, sun and ambient, and a light zone (docs/EDITOR-ROADMAP.md part 52): the world takes Fyora's
    Palace's sky (its area's dome 2 and its haze's colour, read from the disc); the hero is lit by the world's ambient in slot 0
    and its sun (colour times strength) in slot 1; put in the light zone he takes its noon sun and red ambient (eased
    in by the game's 5 percent a pass), and the trace says he went in; put back, the world's again and he is out."""
    sky = re.findall(r'script: sky world (\d+) dome (\d+) colour \(([^)]*)\)', out)
    if not sky or sky[-1][:2] != ('1335', '2') or sky[-1][2].split(', ')[-1] in ('0', ''):
        return f'the sky printed is {sky}, not Fyora\'s Palace\'s (1335: dome 2 with its haze)'
    lights = re.findall(r'script: hero lights (.*)', out)
    if len(lights) != 3:
        return f'the hero\'s lights were printed {len(lights)} times, not 3'
    def slots(line):
        return [(int(t), int(f), tuple(float(c) for c in rgb.split(', '))) for t, f, rgb in re.findall(r'\[t(\d) f(\d) w[\d.]+ \(([^)]*)\)\]', line)]
    def near(a, b):
        return all(abs(x - y) < 1.0 for x, y in zip(a, b))
    want = [
        ((40, 40, 60), (127.5, 100, 75), None, 'in the world'),
        ((200, 120, 120), (63.75, 63.75, 63.75), 2, 'in light zone 2'),
        ((40, 40, 60), (127.5, 100, 75), None, 'back in the world'),
    ]
    for line, (ambient, sun, zone, where) in zip(lights, want):
        s = slots(line)
        if len(s) < 2 or s[0][0] != 1 or not near(s[0][2], ambient) or s[1][:2] != (2, 1) or not near(s[1][2], sun):
            return f'{where} the hero\'s lights are {line}, not ambient {ambient} and sun {sun}'
        if (f'(light zone {zone})' in line) != (zone is not None) or (zone is None and 'light zone' in line):
            return f'{where} the hero\'s light zone is wrong: {line}'
    trace = re.findall(r'LIGHTS tick \d+: the hero is (in light zone \d+|out of the light zones)', out)
    if trace != ['in light zone 2', 'out of the light zones']:
        return f'the light zone trace is {trace}'
    return None


def effects_traced(out):
    """The level's effects: the running one plays in the editor's view and in play, its particles about its place; the
    off one has none; an event stops the first (its particles, and the burst's, live out their lives: the particles
    alive fall in the next 3 seconds to the second's own), starts the second and plays the once one through; another
    starts the first again and moves it to point 1, where its new particles are."""
    rounds = re.findall(r'script: effect 2 [^\n]*\n(?:script: effect [34] [^\n]*\n){2}script: particles \d+', out)
    if len(rounds) != 5:
        return f'the effects were printed {len(rounds)} times, not 5'
    def state(r, id):
        m = re.search(rf'script: effect {id} \(\d+\) at (\S+) \S+ (\S+): ([^;]*); (\d+) particles(?: about (\S+) (\S+))?', r)
        if not m:
            return None
        about = (float(m.group(5)), float(m.group(6))) if m.group(5) else None
        return (float(m.group(1)), float(m.group(2))), m.group(3), int(m.group(4)), about
    def near(about, x, z, d=3.0):
        return about is not None and abs(about[0] - x) <= d and abs(about[1] - z) <= d
    editor, play, fired, later, moved = [[state(r, i) for i in (2, 3, 4)] for r in rounds]
    for name, s in (('the editor', editor), ('play', play)):
        two, three, four = s
        if two[1] != 'running' or two[2] == 0 or not near(two[3], 0, 20):
            return f'in {name} effect 2 is {two}, not running with its particles about 0 20'
        if three[1] != 'off' or three[2] != 0:
            return f'in {name} effect 3 is {three}, not off with no particles'
        if four[1] != 'once, played 0 times':
            return f'in {name} effect 4 is {four}, not played yet'
    two, three, four = fired
    if two[1] != 'off':
        return f'after event 5 effect 2 is {two}, not off'
    if three[1] != 'running' or three[2] == 0 or not near(three[3], 5, 20):
        return f'after event 5 effect 3 is {three}, not running with its particles about 5 20'
    if four[1] != 'once, played 1 times':
        return f'after event 5 effect 4 is {four}, not played once'
    totals = [int(re.search(r'script: particles (\d+)', r).group(1)) for r in rounds]
    if totals[2] <= fired[1][2]:
        return f"just after event 5 the particles alive are {totals[2]}, no more than effect 3's {fired[1][2]}: the stopped fire's and the burst's are gone at once"
    if later[0][2] != 0 or totals[3] >= totals[2] or totals[3] > later[1][2] + 3:
        return f"6 seconds after event 5 the particles alive are {totals[3]} (effect 3 has {later[1][2]}, effect 2 {later[0][2]}), from {totals[2]}: the stopped ones didn't live out"
    two = moved[0]
    if two[0] != (10.0, 30.0) or two[1] != 'running' or two[2] == 0 or not near(two[3], 10, 30):
        return f'after event 6 effect 2 is {two}, not running at point 1 (10 30) with its particles there'
    return None


# The navmesh level's walls (x0, z0, x1, z1) and its points.
NAV_WALLS = [(-13, -15, -12, 31), (12, -15, 13, 31), (-13, -15, 13, -14), (-13, 30, 13, 31), (-12, -5.5, 5, -4.5), (-5, 4.5, 12, 5.5)]


def navmesh_walked(out):
    """The maze's meshes are made (the floor's and the box top's joined by the ramp, a wall's middle in none); the
    route from Lucy to the point goes round, and so does Lucy: through the first wall's gap at the east (over the
    hill), the second's at the west, never inside a wall and never placed (no jump); then up the ramp onto the box
    top, where she stands at its height."""
    made = re.search(r'script: nav of world 91000: (\d+) meshes \((\d+) triangles', out)
    if not made or int(made.group(1)) < 1:
        return 'the maze has no navigation mesh'
    if not re.search(r'script: nav at 0 -5: no mesh holds it', out):
        return "the first wall's middle is on a mesh"
    if not re.search(r'script: nav at 0 26: mesh \d+ triangle \d+ height 2\.00 \(a walker', out):
        return "the box top isn't a walker's mesh at height 2"
    r = re.search(r'script: nav route from 0 -10 to -6 10: mesh (\d+), \d+ triangles, about (\d+) long \(straight (\d+)\)', out)
    if not r or int(r.group(2)) < int(r.group(3)) + 10:
        return f'the route through the maze is {r.group(0) if r else None}, not round the walls'
    up = re.search(r'script: nav route from -6 10 to 0 26: mesh (\d+)', out)
    if not up or up.group(1) != r.group(1):
        return "the box top isn't on the floor's mesh (the ramp doesn't join them)"
    if 'script: event 14 fired' not in out:
        return 'event 14 was not fired'
    first_walk, second_walk = out.split('script: event 14 fired', 1)
    sample = lambda text: [tuple(float(v) for v in m) for m in re.findall(r'script: walker "Lucy" at (\S+) (\S+) (\S+) mesh \d+', text)]
    walk1, walk2 = sample(first_walk), sample(second_walk)
    trace = walk1 + walk2
    if len(walk1) < 100 or len(walk2) < 50:
        return f'Lucy was on a mesh in {len(walk1)} and {len(walk2)} samples, not 100 and 50'
    for x, y, z in trace:
        for x0, z0, x1, z1 in NAV_WALLS:
            if x0 - 0.25 < x < x1 + 0.25 and z0 - 0.25 < z < z1 + 0.25:
                return f'Lucy at {x} {y} {z} is inside a wall'
    for (a, b) in zip(trace, trace[1:]):
        if math.hypot(b[0] - a[0], b[2] - a[2]) > 4.0:
            return f'Lucy jumped from {a} to {b}'
    def crossing(zc):
        for a, b in zip(trace, trace[1:]):
            if a[2] < zc <= b[2]:
                return a[0] + (b[0] - a[0]) * (zc - a[2]) / max(b[2] - a[2], 1e-6)
        return None
    first, second = crossing(-5.0), crossing(5.0)
    if first is None or not 5 < first < 12:
        return f'Lucy crossed the first wall at x {first}, not through its gap (5 to 12)'
    if second is None or not -12 < second < -5:
        return f'Lucy crossed the second wall at x {second}, not through its gap (-12 to -5)'
    if not any(5 < x < 12 and -7 < z < -3 and y > 0.3 for x, y, z in trace):
        return 'Lucy went through the first gap without going up the hill'
    # A walk ends within 1 of its point (positions printed to 2 decimals).
    if math.hypot(walk1[-1][0] + 6, walk1[-1][2] - 10) > 1.05:
        return f'the first walk ended at {walk1[-1]}, not at point 11 (-6 10)'
    if not any(12 < z < 20 and 0.3 < y < 1.8 for x, y, z in trace):
        return 'Lucy never walked on the ramp'
    x, y, z = trace[-1]
    if math.hypot(x, z - 26) > 1.05 or abs(y - 2.0) > 0.25:
        return f'Lucy ended at {x} {y} {z}, not on the box top at point 12 (0 2 26)'
    return None


def plants_painted(out):
    """The brush fills its circle to its density (2 plants on each 100 square units: 6 in a circle 10 across) and no
    more where it is held again; erasing takes them all and the piece with them; painted elsewhere, the world's file
    has one plants piece of the Farm Road's pines with those 6 spots."""
    counts = [int(n) for n in re.findall(r'script: plants (?:painted|taken away) at \S+ \S+: (\d+) painted plants', out)]
    if counts != [6, 6, 0, 6]:
        return f'the painted plants after each stroke were {counts}, not [6, 6, 0, 6]'
    text = open(os.path.join(LEVELS, 'plants', '91000.txt'), encoding='utf-8').read()
    lines = [l for l in text.splitlines() if l.startswith('plants ')]
    if len(lines) != 1 or ' world 934 key 4 ' not in lines[0] or ' spots ' not in lines[0]:
        return f'the plants lines are {lines}'
    spots = lines[0].split(' spots ')[1].split()
    if len(spots) != 30:
        return f'the plants piece has {len(spots) / 5} spots'
    return None


def grounds_painted(out):
    """The texture brush lays the sand layer where it is held; a disc world's ground texture (the Ellis Family Farm's
    texture 4) becomes a second layer over it, the two meeting in a soft edge (each at 0.64 halfway between) and
    nothing far off; erasing takes the texture away and undo brings it back; the floor's own look takes the sand
    away; the texture and the paint's (the Farm Road's texture 0) are read from the disc; and the weights, the layer
    lines and the land file's painted blocks are read back from the files."""
    weights = []
    for x, z, rest in re.findall(r'script: texture weights at (\S+) (\S+): (.*?); \d+ painted blocks', out):
        layers = {int(k): float(w) for k, w in re.findall(r'layer (\d+) \([^)]*\) ([\d.]+)', rest)}
        weights.append(((float(x), float(z)), layers.get(1, 0.0), layers.get(2, 0.0)))
    want = [
        ((-10, 10), lambda a, b: a > 0.95 and b == 0.0, 'the sand where it was painted'),
        ((-10, 10), lambda a, b: a > 0.95 and b == 0.0, 'the sand beyond the texture brush'),
        ((-6, 10), lambda a, b: 0.5 < a < 0.8 and 0.5 < b < 0.8, 'the soft edge between them'),
        ((-2, 10), lambda a, b: a < 0.05 and b > 0.95, 'the texture where it was painted'),
        ((30, 30), lambda a, b: a == 0.0 and b == 0.0, 'nothing far off'),
        ((-2, 10), lambda a, b: b < 0.05, 'the texture erased'),
        ((-2, 10), lambda a, b: b > 0.95, 'the erasing undone'),
        ((-10, 10), lambda a, b: a < 0.05, 'the sand taken away by the floor\'s look'),
        ((-2, 10), lambda a, b: b > 0.95, 'the texture read back from the land file'),
        ((-10, 10), lambda a, b: a < 0.05, 'the floor\'s look read back from the land file'),
    ]
    if len(weights) != len(want):
        return f'{len(weights)} weights lines, not {len(want)}: {weights}'
    for ((at, a, b), (where, ok, what)) in zip(weights, want):
        if at != where or not ok(a, b):
            return f'{what}: at {at} sand {a}, texture {b}'
    read = re.findall(r'script: ground textures: (.*)', out)
    if not read or 'world 909 texture 4 read, 128x256' not in read[-1] or 'world 934 texture 0 read, 256x256' not in read[-1]:
        return f'the ground textures read: {read}'
    text = open(os.path.join(LEVELS, 'grounds', '91000.txt'), encoding='utf-8').read()
    if 'layer 1 sand\nlayer 2 texture 909 4\n' not in text:
        return 'the level file has no layer 2 texture 909 4 after its sand layer'
    if b'layers\n' not in open(os.path.join(LEVELS, 'grounds', '91000.land'), 'rb').read():
        return 'the land file has no painted layers'
    return None


def prefab_pasted(out):
    """The camp copied as text, pasted into the field where it was and placed as a prefab, each copy's talk, walk and
    go naming its own Lucy and point; a box cut and pasted with its middle elsewhere; and the camp's world file
    brought in as a new world the same as the camp but for its go, which goes to its own point."""
    clip = re.findall(r'script: clip: (.*)', out)
    if clip[:3] != ['neo-rs pieces 1', 'from 91000', 'middle 0 0 8']:
        return f'the clipboard begins {clip[:3]}'
    if not re.search(r'script: prefab saved to .*prefabs[/\\]Lucy camp\.txt', out):
        return 'the prefab "Lucy camp" was not saved'
    # The box's prefab got the next free name; it goes, so the next run's is Prefab 1 again.
    for f in re.findall(r'script: prefab saved to (.*Prefab \d+\.txt)', out):
        if os.path.exists(f.strip()):
            os.remove(f.strip())
    if not re.search(r'script: world 91000 exported to .*worlds[/\\]Camp\.world', out):
        return 'the camp was not exported'
    if 'script: pasted [3, 4, 5, 6] into world 91001' not in out:
        return 'the paste into the field: ' + str(re.findall(r'script: pasted .*', out)[:1])
    if 'script: prefab Lucy camp put [7, 8, 9, 10] into world 91001' not in out:
        return 'the prefab into the field: ' + str(re.findall(r'script: prefab .* put .*', out)[:1])
    if 'script: pasted [11] into world 91001' not in out:
        return 'the cut box pasted: ' + str(re.findall(r'script: pasted .*', out)[1:2])
    folder = os.path.join(LEVELS, 'prefab')
    field = open(os.path.join(folder, '91001.txt'), encoding='utf-8').read()
    want = ['add 3 character 914 0 at 4 0 8 turn 180 0 0', 'point 4 at 10 0 8 turn 90 0 0', 'talk 5 3 at 4 2.5 8',
            'node 5 1 "Lucy" "Shall I walk?" do walk 3 4', 'go 91001 4',
            'add 7 character 914 0 at 24 0 0 turn 180 0 0', 'point 8 at 30 0 0 turn 90 0 0', 'talk 9 7 at 24 2.5 0',
            'node 9 1 "Lucy" "Shall I walk?" do walk 7 8', 'event 10 box at 10 0 0', 'go 91001 8',
            'name 3 "Lucy"', 'name 7 "Lucy"', 'solid 11 box at 0 0 20']
    lines = field.splitlines()
    missing = [w for w in want if not any(l.startswith(w) or (w.startswith('go ') and w in l) for l in lines)]
    if missing:
        return f'the field (91001.txt) lacks {missing}'
    if any(l.startswith('solid 1 ') for l in lines):
        return 'the cut box is still in the field'
    m = re.search(r'script: .*Camp\.world brought in as world (\d+)', out)
    if not m:
        return 'the camp\'s world file was not brought in'
    new = os.path.join(folder, m.group(1) + '.txt')
    try:
        copy = open(new, encoding='utf-8').read()
    finally:
        if os.path.exists(new):
            os.remove(new)
    camp = open(os.path.join(folder, '91000.txt'), encoding='utf-8').read()
    # The new world's file is written by the editor: its defaults written out and a turn of 0 left out.
    def norm(t):
        return [l.replace(' turn 0 0 0', '') for l in t.splitlines() if l.strip() and l not in ('ground grass', 'sky 1')]
    if norm(copy) != norm(camp.replace('go 91000 2', 'go ' + m.group(1) + ' 2')):
        return f'world {m.group(1)} is not the camp with its go home:\n{copy}\n---\n{camp}'
    return None


def cutscene_runs(out):
    """The user's cutscene as the game runs it: each action when the ones before it let it (the bars' and the fade's
    waits in frames, the waits, the track's seconds), the first camera looking at character 3 and the track, two
    seconds in, at camera 6 looking at character 2."""
    acts = [(name, int(t)) for name, t in re.findall(r'EVENT ACTION (\w+).*? on tick (\d+):', out)]
    names = [n for n, _ in acts]
    want = ['Letterbox', 'Camera', 'Fade', 'Wait', 'Walk', 'Anim', 'Wait', 'Say', 'Shake', 'Track', 'Fade', 'Letterbox']
    if names[-len(want):] != want:
        return f'the actions ran as {names}'
    t = dict()
    for i, (n, tick) in enumerate(acts[-len(want):]):
        t[i] = tick
    gaps = [(1, 0, 31), (4, 1, 60), (7, 4, 60), (10, 9, 240), (11, 10, 61)]
    for a, b, n in gaps:
        if t[a] - t[b] != n:
            return f'{want[a]} came {t[a] - t[b]} ticks after {want[b]}, not {n}'
    views = {int(k): [float(x) for x in v] for k, *v in re.findall(r'^SCENEVIEW (\d+) eye ([-\d.]+),([-\d.]+),([-\d.]+) along ([-\d.]+),([-\d.]+),([-\d.]+)$', out, re.M)}
    def looking(tick, eye, at):
        v = views.get(tick)
        if v is None:
            return f'no scripted camera on tick {tick}'
        if max(abs(v[i] - eye[i]) for i in range(3)) > 0.3:
            return f'the eye is at {v[:3]} on tick {tick}, not {eye}'
        to = [at[i] - v[i] for i in range(3)]
        size = lambda a: sum(n * n for n in a) ** 0.5
        angle = math.degrees(math.acos(max(-1.0, min(1.0, sum(a * b for a, b in zip(to, v[3:])) / (size(to) * size(v[3:]))))))
        return None if angle <= 3.0 else f'on tick {tick} the camera looks {angle:.0f} degrees past {at}'
    return looking(t[1] + 10, [0.0, 3.0, -8.0], [0.0, 1.75, 8.0]) or looking(t[9] + 120, [-9.0, 2.5, -2.0], [4.0, 1.75, 4.0])


def timeline_moves(out):
    """The editor's Timeline: the event's keys where the runner starts them, the preview at 2 and 6.5 seconds (the
    bars in, the first camera, the walk a quarter along; the track at camera 6), and the animation moved half a
    second on, the line after it keeping its time."""
    for p in [r'timeline: 10 keys over 10 s', r'key 5 on Thing\(2\) at 1\.5 for [\d.]+: wave', r'key 7 on Text at 2\.5 for 2 \(holds\)',
              r'key 9 on Camera at 4\.5 for 4 \(holds\): track through 3 cameras', r'at 2 s: fade 0 of \[0, 0, 0\], bars 1,',
              r'shot eye 0\.00 3\.00 -8\.00', r'character 1 at -3\.38 0\.00 3\.25', r'at 6\.5 s: fade 0', r'shot eye -9\.00 2\.50 -2\.00',
              r'key 6 on Thing\(2\) at 2 for [\d.]+: wave', r'key 8 on Text at 2\.5 for 2 \(holds\)']:
        if not re.search(p, out):
            return f'no "{p}" in the editor log'
    return None


def crokabek_shoot(out):
    # The Crokabek Shoot: both birds' disc records found; refused with Tor alone and then without the wand; with the
    # wand Tor hands over, the test aim hits at least the six of round 1's ten it needs and round 2 begins; Triangle
    # ends the game with Tor back and the score's NP (a twentieth) paid.
    for name, region, record in (('Crokabek', 772, 5), ('Swamp Crokabek', 736, 9)):
        if f'crokabek shoot: {name} from region {region}, record {record}' not in out:
            return f'no {name} record'
    if not re.search(r'GALLERY tick \d+: refused: Roberta must be with you to play \(swap mode 0\)', out):
        return 'not refused with Tor alone'
    if not re.search(r'GALLERY tick \d+: refused: Roberta needs her wand to play \(swap mode 2\)', out):
        return 'not refused without the wand'
    hits = re.findall(r'GALLERY tick \d+: bird \d hit at \[[^\]]*\] for (100|150)', out)
    if len(hits) < 6:
        return f'{len(hits)} hits'
    if not re.search(r'GALLERY tick \d+: round 2 ', out):
        return 'round 1 was not passed'
    end = re.search(r'GALLERY tick \d+: game over in round (\d+), (\d+) points, (\d+) NP paid \(now \d+ NP\), hero (\d) back', out)
    if not end:
        return 'no game over'
    if int(end[3]) != int(end[2]) // 20 or end[4] != '0':
        return f'the game over: {end[0]}'
    return None


def terrain_sculpted(out):
    """The editor's terrain: a stroke of each brush where it was held (raised 16, lowered 6, smoothed down a little), a
    rock standing on the raised ground, a ridge too steep to walk and a gentle rise; the last stroke undone and done
    again, and the ground read back from its land file; then in the game the hero stopped at the ridge's foot and
    walking up the gentle rise."""
    land = {(float(x), float(z)): (float(h), int(d), 'too steep' in rest) for x, z, h, d, rest in re.findall(r'land at ([-\d.]+) ([-\d.]+): height ([-\d.]+), slope (\d+) degrees(.*)', out)}
    if abs(land.get((0.0, 16.0), (0,))[0] + 6.0) > 0.01:
        return f'the valley is at {land.get((0.0, 16.0))}, not -6'
    rise = [float(h) for h in re.findall(r'land at 0 -40: height ([-\d.]+)', out)]
    if len(rise) != 3 or abs(rise[0] - 3.0) > 0.01 or abs(rise[1]) > 0.01 or abs(rise[2] - 3.0) > 0.01:
        return f'the last stroke\'s rise read {rise}, not 3, 0 (undone) and 3 (done again, read back from the file)'
    if not 10.0 < land.get((-45.0, 20.0), (0, 0, 0))[0] < 16.0:
        return f'the smoothed ridge is at {land.get((-45.0, 20.0))}, not between 10 and 16'
    if not land.get((48.0, 30.0), (0, 0, 0))[0] > 8.0:
        return f'the ground under the rock is at {land.get((48.0, 30.0))}'
    if not land.get((0.0, -23.0), (0, 0, False))[2]:
        return f'the ridge\'s side is {land.get((0.0, -23.0))}, not too steep'
    if land.get((0.0, -48.0), (0, 99, True))[2] or land.get((0.0, -48.0), (0, 99, True))[1] > 20:
        return f'the gentle rise is {land.get((0.0, -48.0))}'
    heroes = [tuple(float(v) for v in m) for m in re.findall(r'hero at ([-\d.]+) ([-\d.]+) ([-\d.]+)', out)]
    if len(heroes) != 2:
        return f'the hero was read {len(heroes)} times, not 2'
    (gx, gy, gz), (sx, sy, sz) = heroes
    if not (-52.0 < gz < -30.0 and gy > 1.5):
        return f'the hero didn\'t walk up the gentle rise: {heroes[0]}'
    if not (gz < sz < -22.0 and sy < 6.0):
        return f'the hero went up the ridge to {heroes[1]}'
    return None


def shop_sells(out):
    """Bought at the shop's price, refused without enough NeoPoints, bought again once more came, gone once its stock
    of two was bought (the next potion then the pick), its bought events run, and nothing sold once the keeper fell."""
    steps = [r'bought item 50 for 60 NP \(wallet 40\)', r'buy refused: need 20 more NP for item 50', r'bought item 50 for 60 NP \(wallet 80\)',
             r'pick Some\(51\)', r'bought item 51 for 20 NP \(wallet 60\)', r'pick None']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    if re.search(r'bought item', out[at:]):
        return 'something was bought after the keeper fell'
    if re.search(r'EVENT 9 of 91000', out):
        return 'the sold-out potion counted as picked up'
    if len(re.findall(r'EVENT 6 of 91000', out)) != 2 or len(re.findall(r'EVENT 7 of 91000', out)) != 3 or not re.search(r'EVENT 8 of 91000', out):
        return f"bought events: {re.findall(r'EVENT [678] of 91000', out)}"
    return None


def hazards_hurt(out):
    """The spikes every 31 ticks, the cloud's poison once, the vent's hits in bursts, the lava's death (a died event)
    and the respawn at the checkpoint, the kill's move a second on with no died event, the blow's death spared by the
    died event, and the swinging log's hits in bursts as it passes."""
    hits = {}
    for m in re.finditer(r'HAZARD (\d+) on tick \d+ \(visit tick (\d+)\): HazardHit \{ hurt: (\d+), knock: [^,]*, status: (None|Some\(\(\d+, -?\d+\)\)), kill: (\w+), drop: [^,]*, moved: (\w+(?:\(\d+\))?) \}, hp (-?\d+)', out):
        hits.setdefault(int(m.group(1)), []).append((int(m.group(2)), m.group(4), m.group(5), m.group(6), int(m.group(7))))
    gaps = lambda k: [b[0] - a[0] for a, b in zip(hits.get(k, []), hits.get(k, [])[1:])]
    if len(hits.get(12, [])) < 3 or any(g != 31 for g in gaps(12)):
        return f'spikes: {hits.get(12)}'
    if len(hits.get(13, [])) != 1 or 'Some((2, 10))' not in hits[13][0][1]:
        return f'poison cloud: {hits.get(13)}'
    if len(hits.get(14, [])) < 4 or any(7 < g < 40 or g < 7 for g in gaps(14)) or not any(g >= 40 for g in gaps(14)):
        return f'vent gaps: {gaps(14)}'
    k16 = hits.get(16, [])
    if len(k16) != 2 or k16[0][2] != 'true' or k16[1][3] != 'Some(7)' or k16[1][0] - k16[0][0] != 60:
        return f'kill and move: {k16}'
    if not re.search(r'STOOD UP at \[165', out):
        return 'the kill did not stand him up on point 7'
    m = re.search(r'RESPAWN at \[(-?[\d.]+), (-?[\d.]+), (-?[\d.]+)\]', out)
    if not m or abs(float(m.group(1)) - 120) > 0.5 or abs(float(m.group(3))) > 0.5:
        return f'no respawn at the checkpoint (point 5): {m and m.group(0)}'
    died = re.findall(r'EVENT (3[01]) of 91000 ran on tick \d+ \(the hero died; spare (\w+)\)', out)
    if died != [('30', 'false'), ('30', 'true'), ('31', 'true')]:
        return f'died events: {died}'
    if len(hits.get(17, [])) != 1:
        return f'the blow: {hits.get(17)}'
    k18 = hits.get(18, [])
    if len(k18) < 3 or k18[0][4] <= 0 or not any(g >= 20 for g in gaps(18)):
        return f'swinging log: {k18}'
    return None


def script_logic(out):
    """Part 35: two meanwhile lanes started on the enter tick while the main actions go on at once (the lanes' waits
    a second apart, the hero's walk after them), a repeat three times, an if on five tests at once, chance 0 and 100,
    a leave area walked out of and lunged out of but not left by a drop, the guard entering its area, the hit area
    struck once an attack (its text with the numbers in it), and the when event on the hits."""
    lanes = re.findall(r'EVENT LANE on tick (\d+)', out)
    if len(lanes) != 2 or len(set(lanes)) != 1:
        return f'lanes: {lanes}'
    start = int(lanes[0])
    def tick_of(pattern):
        m = re.search(r'EVENT ACTION ' + pattern + r' on tick (\d+)', out)
        return int(m.group(1)) if m else None
    main = tick_of(r'Set \{ name: "main", n: 1 \}')
    lane = [int(t) for t in re.findall(r'EVENT ACTION Add \{ name: "lane", n: 1 \} on tick (\d+)', out)]
    walked = tick_of(r'Add \{ name: "walked", n: 1 \}')
    if main != start or len(lane) != 2 or lane[0] - start != 60 or lane[1] - start != 120 or not walked or walked <= lane[1]:
        return f'lanes ran: main {main}, lane {lane}, walked {walked} (start {start})'
    ifs = re.findall(r'EVENT IF (.*) on tick \d+: (\w+)', out)
    want = [('value reps = 3 and hero tor and time < 5 and hp hero > 0 and near 1 2', 'true'), ('chance 0', 'false'), ('chance 100', 'true')]
    if any(w not in ifs for w in want) or not any(t == 'movie 0 seen' for t, _ in ifs):
        return f'ifs: {ifs}'
    values = {}
    for m in re.finditer(r'EVENT ACTION .* values \{([^}]*)\}', out):
        values = {k: int(v) for k, v in re.findall(r'"(\w+)": (-?\d+)', m.group(1))}
    want = {'main': 1, 'reps': 3, 'iffy': 1, 'always': 1, 'lane': 2, 'walked': 1, 'left': 2, 'entered': 1, 'hits': 2}
    if any(values.get(k) != v for k, v in want.items()) or 'never' in values or 'left2' in values or values.get('film') not in (1, 2):
        return f'values: {values}'
    hits = re.findall(r'HIT areas \{9\} on tick (\d+)', out)
    if len(hits) != 2:
        return f'hits: {hits}'
    texts = re.findall(r'TEXT on tick \d+: (.*)', out)
    if len(texts) != 2 or not all(re.fullmatch(r'Hit [12]! \d+ NP, \d+ of \d+ HP, \d+ s\.', t.strip()) for t in texts):
        return f'texts: {texts}'
    return None


def places_after(out, act):
    """Each picked thing's place (at, turn, size) in the editor's log line after action `act`, by piece id, the
    nth time it came."""
    found = []
    for m in re.finditer(r'NEOPETS_EDITOR_TEST: ' + re.escape(act) + r'; picked [^;]*; places (.*)', out):
        found.append({int(p.group(1)): [[float(v) for v in t.split(',')] for t in (p.group(2), p.group(3), p.group(4))]
                      for p in re.finditer(r'Piece\((\d+)\) Some\(\(\[([^\]]*)\], \[([^\]]*)\], \[([^\]]*)\]\)\)', m.group(1))})
    return found


def grid_arranged(out):
    """Moves with the grid on land on it, a quarter turn turns 90, a number typed with several picked sets all of
    them, Line up and Space out place them, Copies makes a row and the measuring tool measures."""
    picks = places_after(out, 'pick 1')
    if len(picks) < 3:
        return f'the editor log has {len(picks)} "pick 1" lines'
    at = picks[1][1][0]
    if at[0] == 0.3 or at[2] == 0.4 or any(abs(v - round(v)) > 1e-4 for v in at):
        return f'box 1 dragged to {at}, not onto the grid'
    if picks[2][1][1][0] != 90.0:
        return f'box 1 turned {picks[2][1][1]} after a quarter turn'
    al = places_after(out, 'align z')
    if not al or {p[0][1] for p in al[0].values()} != {0.0} or {p[0][2] for p in al[0].values()} != {1.0}:
        return f'after fields 1 0 and align z: {al}'
    sp = places_after(out, 'spread x')
    xs = sorted(p[0][0] for p in sp[0].values()) if sp else []
    if len(xs) != 4 or max(abs((xs[i + 1] - xs[i]) - (xs[3] - xs[0]) / 3) for i in range(3)) > 0.02:
        return f'spread x gave {xs}'
    c = places_after(out, 'pick 7')
    if not c or c[0][7][0][2] != 15.5:
        return f'the third copy is at {c}'
    if not re.search(r'script: Measured [\d.]+: across the ground', out):
        return 'nothing measured'
    return None


def land_guard_walks(out):
    """After the trip onto the land: one guardsman only (the village's others aren't brought), and he walks."""
    at = out.find("the user's world 91000 on the land of world 1023")
    if at < 0:
        return 'the hero never went to the world on the land'
    rows = [(int(m.group(1)), float(m.group(2)), float(m.group(3))) for m in re.finditer(r'FACING (\d+) (\S+) (\S+) \S+ clip \S+ world 1023 current 1023', out[at:])]
    if not rows:
        return 'no guardsman in the world on the land'
    ticks = [r[0] for r in rows]
    if len(ticks) != len(set(ticks)):
        return 'more than one guardsman in the world on the land'
    moved = math.hypot(rows[-1][1] - rows[0][1], rows[-1][2] - rows[0][2])
    return None if moved > 3.0 else f'the guardsman moved {moved:.1f}'


def quests_traced(out):
    """Editor: the flag browser lists flag 600 with the quest step that gives it and the user's note, and value found
    with the event that adds to it and its note; a quest made in the editor has its two steps and its settings. Play:
    a three-step quest goes from its start to its reward, in order, each step's rewards given as it is passed and the
    quest's at the end (NeoPoints counted, the item tested by an event, the flag turned on), the journal's rows say
    where it stands and where its marker is, and the side quest stays under way."""
    for p in [r'script: flag 600 off: game "[^"]*", level "quest 4 step 3 gives it", meaning "", note "Lucy has her negg back"',
              r'script: value found = 0: level "quest 4 shows it; event 7 adds to it", meaning "", note "Neggs found for Lucy"',
              r'script: row \d+ quest 11 "Quest 11 \\?"Cat hunt\\?" \(2 steps\)"',
              r'Quest 9 is called "Side job" already']:
        if not re.search(p, out):
            return f'no {p}'
    steps = [r'QUEST quest "Lucy\'s errand" step 0 to 1 on tick', r'QUEST quest "Side job" step 0 to 1 on tick',
             r'script: journal "Lucy\'s errand": Lucy needs a hand, 0 found\. / Step 1 of 3: Go to the old well / Reward: 10 NP / Quest reward: 50 NP, [^/]+ marker Some\(\(\d+, -60\.0, 620\.0\)\)',
             r'script: journal "Side job" \(side\): Have a look round\. / Step 1 of 1: Look round the well marker Some\(\(\d+, -60\.0, 620\.0\)\)',
             r'QUEST quest "Lucy\'s errand" step 1 to 2, given money 10 on tick', r'QUEST quest "Lucy\'s errand" step 2 to 3 on tick',
             r'script: journal "Lucy\'s errand": Lucy needs a hand, 1 found\. / Step 3 of 3: Take it back to Lucy / Quest reward: 50 NP, [^/]+ marker Some\(\(\d+, -109\.8, 540\.5\)\)',
             r'QUEST quest "Lucy\'s errand" step 3 to 4 \(done\), given flag 600, money 50, item 153 1 on tick',
             r'script: quest "Lucy\'s errand" done step 4', r'script: quest "Side job" under way step 1',
             r'script: journal "Lucy\'s errand" \(done\): Done / Reward: 50 NP, [^/]+ marker None',
             r'script: watch Values: found = 1, gotnegg = 1', r'script: watch Flags since the test began: on 600; off none', r'script: 160 NP']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    if len(re.findall(r'QUEST quest', out)) != 5:
        return f'{len(re.findall(r"QUEST quest", out))} quest steps traced, not 5'
    return None


def talk_picks(out):
    """The stick moved the list's dash to the second choice, Circle answered the question's first, and each line's
    actions ran in order before the talk ended."""
    steps = [r'TALK 2 starts', r'TALK 2 node 1 answered Some\(1\)', r'TALK 2 node 3 on', r'Set \{ name: "colour", n: 2 \}',
             r'TALK 2 node 4 answered Some\(0\)', r'TALK 2 node 5 on', r'Give \{ item: 149, n: 1 \}', r'Set \{ name: "passed", n: 1 \}', r'TALK 2 ends']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    if re.search(r'TALK 2 node 2 on|n: 3 \}|TALK 2 starts[\s\S]*TALK 2 starts', out):
        return 'a wrong choice was taken, or the talk started twice'
    return None


def magician_wall(out):
    """User report 445 (the Arena District, 1350: "The minion magician is hard to hit and Its either doing invisible
    attacks or playing sounds wrong"; the report's picture shows the Magician inside the town wall, only the top of it and
    its claws out). 1350 has no flying mesh, so nothing held its flyers (SPEC-0056), and the Magician's decloak clip carries
    it about 20 forward (SPEC-0064): one that woke facing the wall flew through it and fought from behind it. Test level
    'r445': a Magician 2.5 in front of the wall's town face, facing it; the hero comes within 8 on tick 200. Checked: it
    wakes (state 19), moves toward the wall and is pushed back (FLYWALL lines), and never goes behind the town face
    (plane -0.40 x + 0.92 z + 538.56; its radius stays clear of it). Before, it ended 3.3 behind that face."""
    rows = [(float(x), float(z), int(s)) for x, z, s in re.findall(r'char Minion Magician 1350 entity None at \(([-\d.]+), [-\d.]+, ([-\d.]+)\)[^\n]*? state (\d+)', out)]
    if not rows:
        return 'no CHARS line for the added Magician'
    if not any(s == 19 for _, _, s in rows):
        return f'the Magician never woke (states {sorted(set(s for _, _, s in rows))})'
    wall = [-0.40 * x + 0.92 * z + 538.56 for x, z, _ in rows]
    if min(wall) < 0.3:
        return f'the Magician went into or behind the town wall: nearest {min(wall):.2f} from its face'
    if not re.search(r'FLYWALL Minion Magician tick \d+', out):
        return 'no FLYWALL line: the Magician never met the wall'
    return None


def lock_on_attack(out):
    """User report 444 ("With the lock mod on can you make it, so I can attack while having the lock on"): Tor with a
    sword, L2 held from tick 200 to 600 (a skeleton locked), strafing sideways from 260 to 400, the attack pressed on 300
    and 350 (strafing) and 450 and 500 (standing locked). Checked: each press swings (state 13), each swing faces the
    locked skeleton (0.95 or more) and at least three land on it, and the hero strafes again after each (state 32).
    Before, the strafe state took no attack: no swing."""
    st = {int(t): int(s) for t, s in re.findall(r'^\s*(\d+) pos \(.*?\) state\s+(\d+)', out, re.M)}
    swings = [t for t in (300, 350, 450, 500) if any(st.get(k) == 13 for k in range(t, t + 6))]
    if swings != [300, 350, 450, 500]:
        return f'the presses on 300, 350, 450 and 500 swung on {swings}'
    if not all(any(st.get(k) == 32 for k in range(t + 30, t + 50)) for t in (300, 350, 450)):
        return 'the hero did not go back to strafing after a swing'
    face = [float(h) for t, h in re.findall(r'^LOCKSTATE tick (\d+) player 1 id \d+ d [\d.]+ hero (-?[\d.]+)', out, re.M) if any(int(t) - s in range(0, 40) for s in (300, 350, 450, 500))]
    hits = re.findall(r'^\s+hit Dumb Skeleton for \d+', out, re.M)
    if not face or min(face) < 0.95 or len(hits) < 3:
        return f'the swings faced the lock at worst {min(face, default=0):.3f} ({len(face)} samples) and {len(hits)} landed'
    print(f'      four swings while locked, facing it at worst {min(face):.3f}, {len(hits)} landed')
    return None


def lock_on_held(out):
    """The Strafe lock-on mod (this build's own; the user's plan of 2026-12-15): three skeletons in front of the hero
    (test level 'lockon'), NEOPETS_TRACE_L2 holds L2 from tick 200 to 500 with the stick pushed sideways from 260 to
    480, again from 530 (within a second of letting go) and from 800 (after more than a second). NEOPETS_TRACE_LOCKON
    gives each change and, every 10 ticks while locked, how squarely the hero and the camera face the enemy (1:
    straight at it). Checked: the first press picks the one nearest the middle of the view (within 40 degrees and 25);
    while strafing the hero faces it (0.95 or more) and the camera has swung behind him (0.9 or more by the end); the
    quick press moves to another, the late one picks again (the one now in the middle); the kill on 860 drops it
    (Gone)."""
    ch = [(int(t), k, int(i), float(d), float(a)) for t, k, i, d, a in re.findall(r'^LOCKON tick (\d+) player 1 (\w+)\((\d+)\) .*? d (-?[\d.]+) angle (-?[\d.]+)$', out, re.M)]
    st = [(int(t), int(i), float(h), float(c)) for t, i, h, c in re.findall(r'^LOCKSTATE tick (\d+) player 1 id (\d+) d [\d.]+ hero (-?[\d.]+) camera (-?[\d.]+)', out, re.M)]
    kinds = [k for _, k, _, _, _ in ch]
    want = ['Picked', 'Released', 'Next', 'Released', 'Picked', 'Gone']
    if kinds[:len(want)] != want:
        return f'the changes were {ch}, not {want}'
    first = ch[0]
    if first[0] > 205 or first[4] > 40 or first[3] > 25:
        return f'the first pick was {first}'
    if ch[2][2] == first[2]:
        return f'the quick press kept {first[2]} ({ch[2]})'
    strafe = [s for s in st if 290 <= s[0] <= 490]
    if len(strafe) < 15 or min(s[2] for s in strafe) < 0.95:
        return f'while strafing the hero faced the enemy at worst {min((s[2] for s in strafe), default=0):.3f} ({len(strafe)} samples)'
    end = [s for s in st if 470 <= s[0] <= 500]
    if not end or min(s[3] for s in end) < 0.9:
        return f'the camera was not behind the hero by the end of the strafe ({end})'
    print(f'      first pick {first}; strafing: hero {min(s[2] for s in strafe):.3f} at worst, camera {min(s[3] for s in end):.3f} at the end')
    return None


def lock_on_far(out):
    """The lock drops when the enemy is more than 35 away: L2 held from tick 200 to 300, the hero put 45 back from the
    skeletons on 250."""
    kinds = re.findall(r'^LOCKON tick (\d+) player 1 (\w+)\(', out, re.M)
    return None if [k for _, k in kinds[:2]] == ['Picked', 'Far'] and 250 <= int(kinds[1][0]) <= 252 else f'the changes were {kinds}'


def lock_on_off(out):
    """The same run with the mod off: no lock, no lock trace."""
    return 'a lock with the mod off' if re.search(r'^LOCK(ON|STATE) ', out, re.M) else None


def waves_cleared(out):
    """Each wave came and was cleared in turn, its events ran, every fallen enemy dropped its things, and after the
    hero left and came back neither the spawner nor the added skeleton came again. (The added one stands at 6, 6 and may be
    pushed a little by another: SPEC-0040 Behavior 11.)"""
    steps = [r'EVENT 5 of 91000', r'SPAWN 1 wave 1 enemy 1', r'FALL at [56]\.\d,0\.0,[56]\.\d on tick \d+: items \[52\], 5 NP', r'CLEARED 1 wave 1 of 3',
             r'EVENT 2 of 91000', r'SPAWN 1 wave 2 enemy 2', r'CLEARED 1 wave 2 of 3', r'EVENT 3 of 91000', r'CLEARED 1 wave 3 of 3',
             r'EVENT 6 of 91000', r"to the user's world 91001", r"to the user's world 91000"]
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    falls = re.findall(r'FALL at \S+ on tick \d+: items \[(\d+)?[^\]]*\], (\d+) NP', out)
    if len(falls) != 7 or sum(1 for f in falls if f == ('50', '30')) != 6:
        return f'7 falls wanted (6 with item 50 and 30 NP): {falls}'
    if re.search(r'SPAWN|region 754 for slot 249', out[at:]):
        return 'something came again after the hero came back'
    return None


def boss_piece_fought(out):
    """A boss piece's fight from a user's world (roadmap part 55): the first lost (the hero killed: the game over's
    page left in the arena's game, an arena round's own loss, or the Cloud Beast's hero death), its lost events run and
    nothing beaten (the Cloud Beast's: the hero back where it began, alive); the second won, its defeat and won events run, and no lost event after it. A fight in an arena
    comes back to the user's world both times."""
    m = re.search(r'level editor: boss fight 1 \(.+?\) (?:left after \d+ ticks, lost|lost after \d+ ticks)', out)
    if not m:
        return 'the first fight was not lost'
    won = re.search(r'level editor: boss fight 1 \(.+?\) won on its tick \d+', out[m.end():])
    if not won:
        return 'the second fight was not won'
    between, after = out[m.end():m.end() + won.start()], out[m.end() + won.end():]
    for e in ('EVENT 7 of 91000 ran', 'EVENT 4 of 91000 ran'):
        if e not in between:
            return f'no {e} after the loss'
    if 'EVENT 5 of 91000' in out[:m.end() + won.start()]:
        return 'a defeat event ran before the win'
    for e in ('EVENT 5 of 91000 ran', 'EVENT 6 of 91000 ran'):
        if e not in after:
            return f'no {e} after the win'
    if 'EVENT 7 of 91000' in after:
        return 'a lost event ran after the win'
    if 'boss fight 1 on tick' in out and len(re.findall(r'boss fight over on its game\'s tick \d+: back in 91000', out)) != 2:
        return 'not back in the user\'s world after each fight'
    return None


def party_played(out):
    """The party's steps in order: the Rock Mote equipped in Tor's weapon word, a Lava Mote he doesn't hold refused, the
    Water Mote in his armour word, and a switch to Roberta refused by a new game's swap mode (0); with the leaf test
    holding, the Water Mote in his weapon word and the Rock in his shield word, poison, a cure used (its used event)
    and a second cure refused (no use); with the water test holding, the Rock Mote charged to 125 and used up (the
    shield word emptied) and 10 used from the armour word's; the mode freed and Roberta switched to, the next action
    held until the switch is done; with her played no request for her, no weapon for her Mote, Tor's armour word
    emptied, the mode locked and Tor refused; a Spyder Juice taken by the used event (nothing used) and the second one used; her empty weapon word
    seen by a test."""
    steps = [r'PARTY equip Some\(165\) in hero 0\'s weapon word on tick \d+: equipped', r'PARTY equip Some\(161\) in hero 0\'s weapon word on tick \d+: not held',
             r'PARTY equip Some\(163\) in hero 0\'s armour word on tick \d+: equipped', r'PARTY switch to roberta on tick \d+: refused \(swap mode 0\)',
             r'EVENT 4 of 91000 ran', r'PARTY equip Some\(163\) in hero 0\'s weapon word on tick \d+: equipped',
             r'PARTY equip Some\(165\) in hero 0\'s shield word on tick \d+: equipped',
             r'USED item 54 on tick \d+: 1 left', r'EVENT 9 of 91000 ran', r'EVENT 6 of 91000 ran',
             r'PARTY charge 25 of Mote 165 on tick \d+: 125 left', r'PARTY charge -125 of Mote 165 on tick \d+: 0 left; words \[\[Some\(163\), None, Some\(163\)\]',
             r'PARTY charge -10 of Mote 163 on tick \d+: 90 left',
             r'PARTY swap mode 2 on tick \d+', r'PARTY switch to roberta on tick (\d+): accepted', r'hero 1 selected on tick (\d+)',
             r'EVENT ACTION Set \{ name: "after", n: 1 \} on tick (\d+)', r'switch done on tick (\d+)',
             r'EVENT 8 of 91000 ran', r'PARTY switch to roberta on tick \d+: no request', r'PARTY equip Some\(163\) in hero 1\'s weapon word on tick \d+: no weapon',
             r'PARTY equip None in hero 0\'s armour word on tick \d+: emptied; words \[\[None, None, Some\(163\)\]',
             r'PARTY swap mode 3 on tick \d+', r'PARTY switch to tor on tick \d+: refused \(swap mode 3\)',
             r'USED item 51 on tick \d+: taken by the level \(nothing used\)', r'EVENT 10 of 91000 ran', r'USED item 51 on tick \d+: 1 left',
             r'EVENT 11 of 91000 ran']
    at, got = 0, {}
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        got[p] = m.groups()
        at = m.end()
    if len(re.findall(r'USED item 54 on tick', out)) != 1 or not re.search(r'use of item 54 refused', out):
        return 'the second cure was not refused'
    switched, selected, held, done = (int(got[steps[k]][0]) for k in (14, 15, 16, 17))
    if not (switched < selected < held and held == done):
        return f'the action after the switch (tick {switched}, Roberta on {selected}) ran on tick {held}, the switch done on {done}'
    return None


def gate_passed(out):
    """The water gate: the Rock Mote equipped in Tor's weapon word and his swing bouncing off it (element 4 against
    kind 2, nothing broken), then the Water Mote equipped and his swing breaking it, its broken event running; a
    switch to Tor while he is played makes no request but puts his drawn sword away (SPEC-0053 test vectors)."""
    steps = [r'EVENT 2 of 91000 ran', r'script: event 5 fired', r'PARTY equip Some\(165\) in hero 0\'s weapon word on tick \d+: equipped',
             r'breakable \d+: element 4 against Mote kind 2: recoil', r'script: event 6 fired', r'PARTY equip Some\(163\) in hero 0\'s weapon word on tick \d+: equipped',
             r'breakable \d+ of 91000 broken', r'EVENT 4 of 91000 ran', r'script: party: hero 0 .*Mote words \[\[None, None, Some\(163\)\].*weapon drawn true',
             r'script: event 7 fired', r'PARTY switch to tor on tick \d+: no request', r'script: party: hero 0 .*weapon drawn false']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    if len(re.findall(r'breakable \d+ of 91000 broken at', out)) != 1:
        return 'the gate broke with the Rock Mote'


def net_pair(host_folder, join_folder, env):
    """Two processes on this computer (docs/MULTIPLAYER.md, as scripts/net_check.py starts them): a host playing from
    its levels folder and a joiner from the title screen with its own, in hidden windows over 127.0.0.1, each ending
    itself after its picture (private/shots/p57_join.png 40 s after the joiner starts, its player 2 having walked
    for its first 80 ticks; private/shots/p57_host.png at the host's play tick 3000, some seconds later). Returns both logs, the host's first, and a
    line on whether the joiner's own level files are as they were."""
    import time
    # (Edits on: each side names its own levels folder.)
    env = {k: v for k, v in env.items() if k != 'NEOPETS_NO_EDITS'}
    host_dir, join_dir = os.path.join(LEVELS, host_folder), os.path.join(LEVELS, join_folder)
    own = {f: open(os.path.join(join_dir, f), 'rb').read() for f in sorted(os.listdir(join_dir))}
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    logs = [os.path.join(LEVELS, f'{host_folder}-host.log'), os.path.join(LEVELS, f'{host_folder}-join.log')]
    port = '47857'
    common = dict(env0, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_TRACE_LEVELNET='1', NEOPETS_TRACE_EVENTS='1', NEOPETS_NET_PORT=port, **env)
    procs = []
    try:
        with open(logs[0], 'w') as hf:
            procs.append(subprocess.Popen([exe, '--play', '--pack', '909', '--screenshot', os.path.join('private', 'shots', 'p57_host.png'), '--screenshot-at', '150'],
                                          stdout=hf, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=dict(common, NEOPETS_LEVELS_DIR=host_dir, NEOPETS_NET_HOST='1', NEOPETS_SHOT_TICK='3000', **STILL)))
        end = time.time() + 240
        while time.time() < end and 'net: hosting' not in open(logs[0], encoding='utf-8', errors='replace').read() and procs[0].poll() is None:
            time.sleep(1)
        with open(logs[1], 'w') as jf:
            procs.append(subprocess.Popen([exe, '--play', '--title', '--screenshot', os.path.join('private', 'shots', 'p57_join.png'), '--screenshot-at', '40'],
                                          stdout=jf, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=dict(common, NEOPETS_LEVELS_DIR=join_dir, NEOPETS_NET_JOIN='127.0.0.1:' + port, NEOPETS_NET_WALK='1', NEOPETS_NET_WALK_TICKS='80')))
        for p in procs[::-1]:
            p.wait(timeout=300)
    finally:
        # Only the two started here are ended (other copies of the game may be running).
        for p in procs:
            if p.poll() is None:
                p.kill()
    after = {f: open(os.path.join(join_dir, f), 'rb').read() for f in sorted(os.listdir(join_dir)) if not f.endswith('.log')}
    same = {f: b for f, b in own.items() if not f.endswith('.log')} == after
    text = [open(l, encoding='utf-8', errors='replace').read() for l in logs]
    return text[0] + '\n=====JOINER=====\n' + text[1] + ('\nOWN FILES as they were\n' if same else '\nOWN FILES CHANGED\n')


def coop_edits(out):
    """The host's levels on the joiner (part 57): the joiner gets the host's level files (the same hash both sides,
    the host's worlds, its own world 91000 neither played nor changed) and loads into the host's world 91000; player 2
    walking out of the start's box and into the ring runs events 10 and one of 11 to 14 on the host, set off by player
    2; their actions reach the joiner, whose last view of the level (hidden pieces, the crate moved, the values) is one
    the host had; and two players set `two`."""
    host, sep, join = out.partition('=====JOINER=====')
    if not sep:
        return 'no joiner log'
    if 'panicked' in out:
        return 'a window panicked'
    if 'OWN FILES as they were' not in join:
        return "the joiner's own level files changed"
    h = re.search(r'NETLEVELS host: player 2 holds the level files ([0-9a-f]{16})', host)
    j = re.search(r'NETLEVELS joiner: received the host\'s level files ([0-9a-f]{16}): worlds \[([^\]]*)\]', join)
    if not (h and j):
        return f'the level files did not go across (host {bool(h)}, joiner {bool(j)})'
    if h.group(1) != j.group(1) or j.group(2).split() != ['909', '91000']:
        return f'other level files: host {h.group(1)}, joiner {j.group(1)} with {j.group(2)}'
    if not re.search(r'EVENT 10 of 91000 ran on tick \d+ at [^\n]* by player 2', host):
        return "event 10 (leave the start's box) wasn't set off by player 2 on the host"
    if not re.search(r'EVENT 1[1-4] of 91000 ran on tick \d+ at [^\n]* by player 2', host):
        return 'no ring event set off by player 2 on the host'
    if re.search(r'EVENT \d+ of 91000 ran', join):
        return "the joiner ran the level's events itself"
    for a in ['hide 2', 'move 3 9 2', 'set gate 1', 'show 4', 'set two 1']:
        if f'applied `{a}` in 91000' not in join:
            return f'the joiner never applied `{a}`'
    line = r'LEVELNET (host|joiner) tick \d+ world 91000 players (\d) hidden (\[[^\]]*\]) models \[([^\]]*)\] values (\{[^}]*\}) quests (\[[^\]]*\])'
    hs = [m.groups()[1:] for m in re.finditer(line, host)]
    js = [m.groups()[1:] for m in re.finditer(line, join)]
    if not (hs and js):
        return f'no level lines to compare (host {len(hs)}, joiner {len(js)})'
    last = js[-1]
    if last not in hs:
        return f"the joiner's last view of the level {last} is none the host had (host's last {hs[-1]})"
    if last[0] != '2' or last[1] != '[2]' or '3@6.0,0.0,40.0' not in last[2] or '"gate": 1' not in last[3] or '"two": 1' not in last[3] or '7@' in last[2] or 'decoy' in last[3]:
        return f"the joiner's last view isn't the opened gate with two players: {last}"
    return None


def kit_house_walked(out):
    """The kit house of the user's (part 56): the hero walks in through the door gap at the front and is stopped by
    the back wall (his middle stays at least 0.3 inside its face and he stands still against it); sent east, he is
    stopped by the side wall inside; put outside the west wall and sent east, he is stopped by its outside face; inside
    he stands on the floor's box (stepped up onto it at the door), and he is never on top of a wall."""
    _, f = kit_house()
    if "went through a door to the user's world 91000" not in out:
        return 'never came to the kit house (91000)'
    t = climb_ticks(out)
    def span(a, b):
        return [p for p in t if a <= p[0] < b]
    # (He is put outside on tick 630: the trace's row for it is his place before.)
    walk, side, outside = span(30, 300), span(330, 600), span(631, 900)
    if not walk or not side or not outside:
        return f'the trace has {len(walk)}, {len(side)} and {len(outside)} ticks in the three walks'
    if any(p[2] > 1.0 for p in t if p[0] >= 30):
        high = next(p for p in t if p[0] >= 30 and p[2] > 1.0)
        return f'the hero rose to {high[2]:.2f} on tick {high[0]} (onto a wall or the roof)'
    # In through the door: from in front of the front wall to inside it, between the door's walls.
    if not (walk[0][3] < f['front_out'] and any(p[3] > f['front_out'] + 2 and abs(p[1]) < KIT_GAP / 2 for p in walk)):
        return f"he didn't walk in through the door gap: from {walk[0][1:4]} to {walk[-1][1:4]}"
    deepest = max(p[3] for p in walk)
    if deepest > f['back'] - 0.3:
        return f"he went to z {deepest:.2f}, through the back wall's face at {f['back']:.2f}"
    end = [p[3] for p in walk[-40:]]
    if max(end) - min(end) > 0.05 or deepest - max(end) > 0.3 or f['back'] - deepest > 1.5:
        return f"he wasn't stopped at the back wall (its face at {f['back']:.2f}): his last z {end[0]:.2f} to {end[-1]:.2f}, deepest {deepest:.2f}"
    low = [p for p in walk[-40:] + side if not 0.2 < p[2] < 1.0]
    if low:
        return f"he didn't stand on the floor's box inside: {low[0]}"
    east = max(p[1] for p in side)
    tail = [p[1] for p in side[-40:]]
    if east > f['side_in'] - 0.3 or max(tail) - min(tail) > 0.05 or f['side_in'] - east > 1.5:
        return f"he wasn't stopped by the east wall inside (its face at {f['side_in']:.2f}): to x {east:.2f}, last {tail[0]:.2f} to {tail[-1]:.2f}"
    if not outside[0][1] < -f['side_out'] - 2:
        return f'he was not put outside the west wall: {outside[0][1:4]}'
    reach = max(p[1] for p in outside)
    tail = [p[1] for p in outside[-40:]]
    if reach > -f['side_out'] - 0.3 or max(tail) - min(tail) > 0.05 or -f['side_out'] - reach > 1.5:
        return f"he wasn't stopped by the west wall outside (its face at {-f['side_out']:.2f}): to x {reach:.2f}, last {tail[0]:.2f} to {tail[-1]:.2f}"
    return None


def kits_snapped(out):
    """Building kits in the editor (part 56): the Project's kits are read (the kit world's walls among them, each with
    its picture key and size); a wall 0.6 off another's end snaps to meet it end to end; one far from any stays; one
    turned a quarter by its neighbour's corner snaps corner to corner; a small drag of the snapped wall snaps back to
    the same place, and with kit snapping off the same drag leaves it where it was let go; a wall placed from the
    Project's Walls folder just past wall 2's end is `solid box`, square to the world and snapped end to end with it;
    the file keeps the snapped places."""
    w, t = KIT_WALL[3], KIT_WALL[5]
    if not re.search(rf'script: kit {KIT_PACK} [^:]+: \d+ walls?', out):
        return f"the kits printed don't have world {KIT_PACK}'s walls"
    said = re.findall(r'script: kit: wall (\d+) (?:snapped by (\S+) (\S+) (\S+), now )?at (\S+) (\S+) (\S+) turn (-?[\d.]+)([^\n]*)', out)
    if len(said) != 6:
        return f'{len(said)} kit snap lines, not 6: {said}'
    at = [(int(s[0]), float(s[4]), float(s[5]), float(s[6]), float(s[7]), s[1] != '', s[8]) for s in said]
    # Exact where the snap points meet; to the catalogue's tenths where the kit's own sizes come in.
    near = lambda a, b: abs(a - b) < 0.002
    close = lambda a, b: abs(a - b) < 0.06
    # Wall 2 snapped to wall 1's end.
    if not (at[0][0] == 2 and at[0][5] and close(at[0][1], w) and near(at[0][2], 0) and near(at[0][3], 0)):
        return f"wall 2 didn't snap to (W, 0, 0): {at[0]}"
    if not (at[1][0] == 3 and not at[1][5] and 'near no other' in at[1][6]):
        return f'wall 3 (far off) snapped: {at[1]}'
    # Wall 4 turned a quarter: its end corner on wall 1's corner.
    x4, z4 = -w / 2 + t / 2, -t / 2 - w / 2
    if not (at[2][0] == 4 and near(abs(at[2][4]), 90) and close(at[2][1], x4) and close(at[2][3], z4)):
        return f"wall 4 turned didn't meet wall 1's corner at ({x4}, {z4}): {at[2]}"
    # A small drag snaps back; with snapping off it stays where it was let go.
    if not (at[3][0] == 2 and near(at[3][1], at[0][1]) and near(at[3][3], 0)):
        return f'wall 2 after a small drag is at {at[3]}, not back at (W, 0, 0)'
    if not (at[4][0] == 2 and 'snapping is off' in at[4][6] and abs(at[4][1] - at[0][1]) > 0.05):
        return f'wall 2 dragged with kit snapping off: {at[4]}'
    if not (at[5][0] == 2 and at[5][5] and near(at[5][1], at[0][1])):
        return f"wall 2 didn't snap back once kit snapping was on again: {at[5]}"
    text = open(os.path.join(LEVELS, 'kits', '91001.txt'), encoding='utf-8').read()
    placed = re.findall(rf'^add (\d+) scenery {KIT_PACK} (\d+) (\d+) (\d+) at \S+ \S+ \S+(?: turn (\S+) \S+ \S+)?[^\n]* solid box$', text, re.M)
    new = [p for p in placed if int(p[0]) > 4]
    if len(new) != 1:
        return f'{len(new)} walls placed from the Project, not 1: {placed}'
    if float(new[0][4] or 0) % 90 != 0:
        return f'the placed wall is turned {new[0][4]}, not square to the world'
    # Snapped end to end with wall 2 (the first wall of the kit, about 2.9 long): its end on wall 2's, its middle across
    # within wall 2's thickness (a snap point of its end on one of wall 2's end).
    put = re.search(rf'^add {new[0][0]} scenery [^\n]* at (\S+) \S+ (\S+)', text, re.M)
    first = re.search(rf'add window: [^|\n]*: wall 1 \| wall of [^\n]*about (\S+) x \S+ x (\S+),', out)
    if not put or not first:
        return f"the placed wall's place or the Walls folder's first wall isn't there: {text}"
    long = max(float(first[1]), float(first[2]))
    if not (close(float(put[1]), at[0][1] + w / 2 + long / 2) and abs(float(put[2])) <= t / 2 + 0.01):
        return f"the placed wall isn't snapped to wall 2's end ({at[0][1] + w / 2:.3f}): at {put[1]} {put[2]}, {long} long"
    kept = re.search(rf'^add 2 scenery {KIT_PACK} {KIT_WALL[0]} {KIT_WALL[1]} {KIT_WALL[2]} at (\S+) (\S+) (\S+)', text, re.M)
    if not kept or not (near(float(kept[1]), at[0][1]) and near(float(kept[2]), 0) and near(float(kept[3]), 0)):
        return "the file doesn't keep wall 2 snapped at (W, 0, 0): " + text
    return None


def rocks_lie(out):
    """Report 395 (a rocks and boulders tab): the kits read have rocks; the Project's Rocks folder lists Illusen's
    Glade's, each a rock with its size; the boulder put just past a kit wall's end is a kit rock that doesn't snap, and
    the wall doesn't snap to it."""
    if not re.search(r'script: kit \d+ [^:\n]+: [^\n]*\b\d+ rocks?\b', out):
        return 'no world of the kits printed has rocks'
    if not re.search(r"add window: Illusen's Glade: rock 1 \| rock of [^\n]*about \S+ x \S+ x \S+,", out):
        return "the Rocks folder doesn't list Illusen's Glade's rocks"
    if not re.search(r"script: kit: rock 2 at [^\n]*: rocks don't snap", out):
        return "the boulder isn't a kit rock that doesn't snap: " + '; '.join(re.findall(r'script: kit: [^\n]*', out))
    if not re.search(r'script: kit: wall 1 at [^\n]* is near no other kit piece', out):
        return 'the wall snapped to the boulder: ' + '; '.join(re.findall(r'script: kit: [^\n]*', out))
    return None


def solve_json(out):
    """The JSON lines of `--level-solve --json` (part 73), or a problem."""
    import json
    lines = []
    for l in out.splitlines():
        if l.startswith('{'):
            try:
                lines.append(json.loads(l))
            except ValueError as e:
                return None, f'a line that is not JSON ({e}): {l[:120]}'
    head = next((l for l in lines if 'solve' in l), None)
    if head is None:
        return None, 'no {"solve": ...} line: ' + out[-300:]
    return (head, lines), None


def solve_finished(out):
    got, problem = solve_json(out)
    if problem:
        return problem
    head, lines = got
    findings = [l for l in lines if 'finding' in l]
    if not head['finished'] or head['bound']:
        return f"not finished (bound {head['bound']}): " + '; '.join(f['message'] for f in findings)[:500]
    way = [l['text'] for l in lines if 'step' in l]
    if not way or 'quest "The broken sword" done' not in way[-1]:
        return f'the way through does not end with the quest done: {way[-3:]}'
    for want in ('talk to Sir Aldwin (id 6), choose "Yes": quest "The broken sword" step 1', 'pick up item 40 (id 10)', 'pick up item 43 (id 12)', 'quest "The broken sword" step 2', 'talk to Sir Aldwin (id 6): quest "The broken sword" step 3', 'spawner 20'):
        if not any(want in t for t in way):
            return f'the way through has no "{want}": ' + ' / '.join(way)
    quest = next((l for l in lines if l.get('quest') == 'The broken sword'), None)
    if quest is None or not quest['done'] or quest['reached'] != [1, 2, 3]:
        return f'the quest is not done with steps 1 to 3 reached: {quest}'
    bad = [f for f in findings if f['finding'] in ('step', 'lock', 'flag', 'item', 'way', 'start')]
    if bad:
        return 'findings on a world that can be finished: ' + '; '.join(f['message'] for f in bad)[:500]
    return None


def solve_reports_step(out):
    got, problem = solve_json(out)
    if problem:
        return problem
    head, lines = got
    if head['finished']:
        return 'finished, though the blade picked up no longer counts'
    steps = [l for l in lines if l.get('finding') == 'step']
    if not steps:
        return 'no step finding: ' + '; '.join(l.get('message', '') for l in lines if 'finding' in l)[:500]
    f = steps[0]
    for want in ('quest "The broken sword" can\'t reach step 2', 'event 31 (when) would move it on', '`value pieces >= 3` never holds then', 'value pieces is 0 to 2'):
        if want not in f['message']:
            return f'the step finding has no "{want}": {f["message"]}'
    if f['id'] != 31 or 'event 28' not in f['fix']:
        return f'the fix does not name event 28 (on event 31): {f["id"]} {f["fix"]}'
    return None


def solve_event31_line():
    """The line of the copy's file (after its header) that event 31 is on."""
    lines = SOLVE_BROKEN.split('\n')
    return 2 + lines.index(next(l for l in lines if l.startswith('event 31 ')))


def solve_checked(out):
    m = re.search(r'91001\.txt:(\d+): warning: quest "The broken sword" can\'t reach step 2 ([^\n]*)\n    fix: ([^\n]*)', out)
    if not m:
        return 'no warning for step 2 with its fix on the next line: ' + '; '.join(re.findall(r'warning: [^\n]*', out))[:500]
    if m.group(1) != str(solve_event31_line()):
        return f'the warning is on line {m.group(1)}, not event 31\'s'
    if '(fix:' in m.group(2) or 'event 28' not in m.group(3):
        return f'the fix is not on its own line naming event 28: {m.group(0)}'
    return None


def solve_checked_json(out):
    import json
    found = [json.loads(l) for l in out.splitlines() if l.startswith('{')]
    step = [p for p in found if "can't reach step 2" in p.get('message', '')]
    if not step:
        return 'no problem for step 2: ' + '; '.join(p.get('message', '') for p in found)[:500]
    p = step[0]
    if p.get('level') != 'warning' or p.get('line') != solve_event31_line() or '(fix:' in p['message'] or 'event 28' not in (p.get('fix') or ''):
        return f'the problem is not a warning on event 31\'s line with its fix apart: {p}'
    return None


def balance_json(out):
    """The JSON lines of `--level-balance --json` (part 77): (the head, the fights, the findings, every line), or a
    problem."""
    import json
    lines = []
    for l in out.splitlines():
        if l.startswith('{'):
            try:
                lines.append(json.loads(l))
            except ValueError as e:
                return None, f'a line that is not JSON ({e}): {l[:120]}'
    head = next((l for l in lines if 'balance' in l), None)
    if head is None:
        return None, 'no {"balance": ...} line: ' + out[-300:]
    return (head, [l for l in lines if 'fight' in l], [l for l in lines if 'finding' in l], lines), None


def balance_too_strong(out):
    got, problem = balance_json(out)
    if problem:
        return problem
    head, fights, findings, _ = got
    wave = next((f for f in fights if f['id'] == 2), None)
    if wave is None or wave['fight'] != 'spawner' or wave['verdict'] != 'too strong':
        return f'spawner 2 is not judged too strong: {fights}'
    if 'Wooden Sword (98)' not in wave['kit'] or 'Red Juppie (150)' not in wave['kit'] or not wave['health'] or not wave['damage']:
        return f"the kit it was judged with is not the start's and the sword: {wave}"
    warn = [f for f in findings if f['finding'] == 'fight' and f['id'] == 2]
    if not warn or 'is far too strong for the hero then' not in warn[0]['message'] or '`count`' not in warn[0]['fix']:
        return f'no fight warning on spawner 2 with its fix: {findings}'
    if head['warnings'] != len(findings) or head['fights'] != len(fights):
        return f'the head does not count them: {head}'
    return None


def balance_dear(out):
    got, problem = balance_json(out)
    if problem:
        return problem
    head, fights, findings, lines = got
    shop = [f for f in findings if f['finding'] == 'shop' and f['id'] == 3]
    if not shop or 'costs 5000 NP' not in shop[0]['message'] or 'only 50 NP' not in shop[0]['message'] or 'price 50' not in shop[0]['fix']:
        return f'no shop warning on item piece 3: {findings}'
    price = next((l for l in lines if l.get('price') == 5000), None)
    if price is None or price['when'] is not None or price['money'] != 50:
        return f'the price line does not say it is never paid: {price}'
    return None


def balance_fair(out):
    got, problem = balance_json(out)
    if problem:
        return problem
    head, fights, findings, lines = got
    if findings:
        return 'warnings on the balanced world: ' + '; '.join(f['message'] for f in findings)[:500]
    if len(fights) != 1 or fights[0]['verdict'] != 'fair' or "Squire" not in fights[0]['kit']:
        return f'spawner 5 is not judged with the sword: {fights}'
    price = next((l for l in lines if l.get('price') == 25), None)
    if price is None or not price['when'] or 'after spawner 5' not in price['when']:
        return f'the Juppie is not paid for after the fight: {price}'
    return None


def balance_clock(out):
    """Part 77 with part 75: trial 1 judged against the player bot's time (too short, a warning with a limit to raise
    it to), trial 3 (back to its own gate) not judged, and why."""
    import math
    got, problem = balance_json(out)
    if problem:
        return problem
    head, fights, findings, lines = got
    trials = {l['trial']: l for l in lines if 'trial' in l}
    one, three = trials.get(1), trials.get(3)
    if not one or one['verdict'] != 'too strong' or not isinstance(one.get('bot'), (int, float)) or not 4 < one['bot'] < 30:
        return f'trial 1 is not judged too short against the bot: {one}'
    warn = [f for f in findings if f['finding'] == 'trial' and f['id'] == 1]
    m = re.search(r'`limit` to (\d+) or more', warn[0]['fix']) if warn else None
    # At least 1.25 times the bot's time, rounded up (its time as JSON is not exactly the check's own).
    if not m or not one['bot'] * 1.25 - 0.01 <= int(m.group(1)) <= math.ceil(one['bot'] * 1.25 + 0.01):
        return f"no trial warning on trial 1 with a limit of 1.25 times the bot's {one['bot']} s: {findings}"
    if not three or three['verdict'] != 'not judged' or three.get('bot') is not None or 'own gate' not in three['why']:
        return f'trial 3 is not left unjudged with why: {three}'
    return None


def balance_spawner_line():
    """The line of the hard world's file (after its header) that spawner 2 is on."""
    return 2 + BALANCE_HARD.split('\n').index(next(l for l in BALANCE_HARD.split('\n') if l.startswith('spawner 2 ')))


def balance_checked(out):
    m = re.search(r'91000\.txt:(\d+): warning: spawner 2 \([^\n]*is far too strong for the hero then[^\n]*\n    fix: ([^\n]*)', out)
    if not m:
        return 'no warning for spawner 2 with its fix on the next line: ' + '; '.join(re.findall(r'warning: [^\n]*', out))[:500]
    if m.group(1) != str(balance_spawner_line()) or '`count`' not in m.group(2):
        return f"the warning is not on spawner 2's line with its fix: {m.group(0)}"
    return None


def files_saved_and_opened(out):
    """Part 64: each `file versions` line says the world open, how many versions it has and whether it has changed
    since the last save, in the order the script makes them; the level file ends as the version found (no boxes);
    the copy is named; the Saved versions folder lists the newest first; Your worlds lists both worlds; the game's
    world opened has no version kept (nothing of the user's in it) and the Game worlds folder lists the game's."""
    said = re.findall(r'script: versions of (\d+): (\d+) \| unsaved (\w+)', out)
    want = [('91000', '1', 'no'), ('91000', '1', 'yes'), ('91000', '2', 'no'), ('91000', '2', 'yes'), ('91000', '2', 'no'),
            ('91000', '2', 'yes'), ('91000', '3', 'no'), ('91001', '1', 'no'), ('1023', '0', 'no')]
    if said != want:
        return f'the versions and the changed mark: {said}, not {want}'
    # The versions each `file versions` listed: 91000's last (the seventh) the two saves, then the one as found.
    blocks = [re.findall(r'script: version \d+: (saved|opened) \|', b) for b in out.split('script: versions of ')[1:]]
    if blocks[6] != ['saved', 'saved', 'opened']:
        return f'the last list of versions of 91000: {blocks[6]}'
    level = open(os.path.join(LEVELS, 'files', '91000.txt'), encoding='utf-8').read()
    if re.search(r'^add ', level, re.M) or 'name "Files"' not in level:
        return f"91000's file isn't the world as it was found: {level}"
    folder = os.path.join(LEVELS, 'files', 'versions', '91000')
    kept = sorted(f for f in os.listdir(folder) if f.endswith('.txt')) if os.path.isdir(folder) else []
    if len(kept) != 3 or open(os.path.join(folder, kept[-1]), encoding='utf-8').read() != level:
        return f"the versions kept of 91000 aren't three, the newest the file: {kept}"
    copy = os.path.join(LEVELS, 'files', '91001.txt')
    if not os.path.exists(copy) or 'name "Files copy"' not in open(copy, encoding='utf-8').read():
        return "Save as didn't make 91001, \"Files copy\""
    if os.path.exists(os.path.join(LEVELS, 'files', 'versions', '1023')):
        return 'a version of Meridell Village was kept, with nothing of the user\'s in it'
    listed = re.findall(r'add window: ([^|\n]*) \| ([^\n]*)', out)
    versions = [n for n, d in listed if d.startswith('a version of world 91000')]
    if [v.split()[0] for v in versions] != ['Saved', 'Saved', 'As']:
        return f'the Saved versions folder lists {versions}, not the two saves then the one as found'
    yours = sorted(n.strip() for n, d in listed if d.startswith('your world'))
    if yours != ['Files', 'Files copy']:
        return f'Your worlds lists {yours}'
    games = [d for n, d in listed if d.startswith("the game's world")]
    if len(games) < 20:
        return f"the Game worlds folder lists {len(games)} of the game's worlds"
    return None


LEVEL_OPS_BATCH = [
    {"op": "add", "kind": "character", "id": 1, "character": [910, 3], "at": [2, 0, 4], "name": "Lucy"},
    {"op": "add", "kind": "item", "item": 50, "at": [0, 0, 3]},
    {"op": "add", "line": "point _ at 0 0 -6"},
    {"op": "add_event", "trigger": "talk 1", "once": True, "do": ['say "Lucy" "Hello."', "flag 300 on"]},
    {"op": "add_action", "id": 4, "action": "give 50 1"},
    {"op": "set", "id": 1, "own": True},
    {"op": "set", "id": 1, "field": "stay", "value": 3},
    {"op": "move", "id": 2, "to": [1, 0, 1]},
    {"op": "turn", "id": 1, "yaw": 90},
    {"op": "rename", "id": 2, "name": "Apple"},
    {"op": "add_quest", "name": "Apples", "steps": ["Find the apple", {"text": "Bring it to Lucy", "marker": 1}]},
    {"op": "delete", "id": 3},
]
# The third operation is refused (an event naming a character the world hasn't): none is kept.
LEVEL_OPS_FAILING = {"ops": [
    {"op": "add", "line": "point _ at 9 0 9"},
    {"op": "move", "id": 2, "by": [1, 0, 0]},
    {"op": "add_event", "trigger": "talk 77", "do": "heal"},
    {"op": "rename", "id": 1, "name": "Not kept"},
]}
# Written from outside while the editor is open.
LEVEL_OPS_OUTSIDE = [
    {"op": "add", "kind": "solid box", "at": [0, 0, 8], "size": [4, 2, 6]},
    {"op": "move", "id": 1, "by": [0, 0, 2]},
    {"op": "rename", "id": 1, "name": "Lucy B"},
]


def level_ops_clean(d):
    """The files the level operations' scenario makes, taken away by name."""
    for f in ('91000.txt', '91000.land', '91000.optmp', 'batch1.json', 'batch3.json', 'editor.log', 'level-editor.txt'):
        if os.path.exists(os.path.join(d, f)):
            os.remove(os.path.join(d, f))
    shutil.rmtree(os.path.join(d, 'versions'), ignore_errors=True)
    if os.path.exists(LEVELS + os.sep + 'level_ops-script.txt'):
        os.remove(LEVELS + os.sep + 'level_ops-script.txt')


def level_ops_run(folder, env):
    """Part 67: a world made with --level-new in the scenario's own folder, with a comment added to its file; a batch
    of operations from a file (--level-op) and the file after it; a batch that fails, from standard input, and whether
    the file is byte for byte as it was; then the editor open on the world (EDITOR_SCRIPTS['level_ops']) with a batch
    written from outside while it is open, and the file at the end. Returns all of it, in marked sections; the folder's
    files are taken away again when the check passes (`level_ops_checked`)."""
    import json, time
    d = os.path.join(LEVELS, folder)
    os.makedirs(d, exist_ok=True)
    level_ops_clean(d)
    e = dict(env0, NEOPETS_NO_MOVIES='1', **env)
    out = []

    def tool(tag, args, stdin=None):
        r = subprocess.run([exe] + args, env=e, capture_output=True, text=True, errors='replace', input=stdin, timeout=120)
        out.append(f'[{tag} exit {r.returncode}]\n{r.stdout}{r.stderr}[/{tag}]')
        return r

    world = (tool('new', ['--level-new', 'Ops']).stdout.split() or ['?'])[0]
    file = os.path.join(d, f'{world}.txt')
    if not os.path.exists(file):
        return '\n'.join(out)
    with open(file, 'a', encoding='utf-8', newline='\n') as f:
        f.write('# notes the operations keep\n')
    batch1 = os.path.join(d, 'batch1.json')
    with open(batch1, 'w', encoding='utf-8', newline='\n') as f:
        json.dump(LEVEL_OPS_BATCH, f)
    tool('batch1', ['--level-op', world, batch1])
    out.append('[file1]\n' + open(file, encoding='utf-8').read() + '[/file1]')
    before = open(file, 'rb').read()
    tool('batch2', ['--level-op', world, '-'], stdin=json.dumps(LEVEL_OPS_FAILING))
    out.append('[batch2 file ' + ('same' if open(file, 'rb').read() == before else 'changed') + ']')
    # The editor, in a hidden window; the outside batch when its script says it is ready.
    batch3 = os.path.join(d, 'batch3.json')
    with open(batch3, 'w', encoding='utf-8', newline='\n') as f:
        json.dump(LEVEL_OPS_OUTSIDE, f)
    script = os.path.join(LEVELS, folder + '-script.txt')
    with open(script, 'w', encoding='utf-8', newline='\n') as f:
        f.write(EDITOR_SCRIPTS[folder])
    log = os.path.join(d, 'editor.log')
    with open(log, 'w') as lf:
        p = subprocess.Popen([exe, '--level-script', script], stdout=lf, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=e)
    sent = False
    end = time.time() + 300
    while p.poll() is None and time.time() < end:
        if not sent and 'script: ready for the batch' in open(log, encoding='utf-8', errors='replace').read():
            tool('batch3', ['--level-op', world, batch3])
            sent = True
        time.sleep(0.5)
    if p.poll() is None:
        p.kill()
        out.append('[editor timed out]')
    time.sleep(2)
    out.append('[editor]\n' + open(log, encoding='utf-8', errors='replace').read() + '[/editor]')
    out.append('[file3]\n' + open(file, encoding='utf-8').read() + '[/file3]')
    return '\n'.join(out)


def level_ops_checked(out):
    """Part 67: the first batch's twelve operations each answered ok (the action put at 2, the quest's id 5), its
    summary ok and written with a version kept; the file has each change (Lucy with her name, turned and staying, the
    item moved and named, the event's three actions, the quest's two steps, the point gone) and keeps its comment.
    The failing batch answers ok-but-not-written, the error with its index and fix, not tried; exit 1, the file byte
    for byte as it was. In the editor the outside batch and the script's `op` are one undo step each, and two undos
    take the level back to what the first batch made."""
    import json

    def section(tag):
        m = re.search(r'\[' + tag + r'(?: exit (\d+))?\]\n(.*?)\[/' + tag + r'\]', out, re.S)
        return (m.group(1), m.group(2)) if m else (None, None)

    def answers(text):
        return [json.loads(l) for l in (text or '').splitlines() if l.startswith('{')]

    code, text = section('batch1')
    a = answers(text)
    if code != '0' or len(a) != 13 or not all(x.get('ok') for x in a):
        return f'the first batch (exit {code}): {a or text}'
    if a[4].get('at') != 2 or a[10].get('id') != 5 or a[2].get('id') != 3 or a[1].get('id') != 2:
        return f'the first batch\'s ids and the action\'s place: {a[1]}, {a[2]}, {a[4]}, {a[10]}'
    s = a[-1]
    if not (s.get('summary') and s.get('written') and s.get('version') and s.get('errors') == 0):
        return f'the first batch\'s summary: {s}'
    _, f1 = section('file1')
    want = [r'^name "Ops"$', r'^# notes the operations keep$', r'^add 1 character 910 3 at 2 0 4 turn 90 0 0 .*\bown stay 3$', r'^name 1 "Lucy"$',
            r'^add 2 item 50 at 1 0 1$', r'^name 2 "Apple"$', r'^event 4 talk 1 once do say "Lucy" "Hello\."; flag 300 on; give 50 1$',
            r'^quest 5 "Apples"$', r'^step 5 1 "Find the apple"$', r'^step 5 2 "Bring it to Lucy" marker 1$']
    missing = [w for w in want if not re.search(w, f1 or '', re.M)]
    if missing or re.search(r'^point 3 ', f1 or '', re.M):
        return f'the file after the first batch lacks {missing} (or has point 3): {f1}'
    code, text = section('batch2')
    a = answers(text)
    if code != '1' or len(a) != 5:
        return f'the failing batch (exit {code}): {a or text}'
    if not (a[0].get('ok') and a[0].get('written') is False and a[1].get('written') is False):
        return f'the failing batch\'s first two answers: {a[0]}, {a[1]}'
    if not (a[2].get('op') == 2 and '77' in a[2].get('error', '') and a[2].get('fix') and a[3].get('op') == 3 and 'not tried' in a[3].get('error', '')):
        return f'the failing batch\'s refusal: {a[2]}, {a[3]}'
    if a[4].get('ok') is not False or a[4].get('written') is not False:
        return f'the failing batch\'s summary: {a[4]}'
    if '[batch2 file same]' not in out:
        return 'the failing batch changed the file'
    code, text = section('batch3')
    a = answers(text)
    if code != '0' or not a or not a[-1].get('written'):
        return f'the batch written while the editor was open (exit {code}): {a or text}'
    _, ed = section('editor')
    hist = re.findall(r'script: history undo (\d+) redo (\d+) \| pieces ([\d ]*)', ed or '')
    if len(hist) != 5:
        return f'{len(hist)} history lines, not 5: {hist}'
    undo = [int(h[0]) for h in hist]
    pieces = [h[2].split() for h in hist]
    if undo != [0, 1, 2, 1, 0]:
        return f'the undo steps: {undo}, not 0 1 2 1 0 (each batch one step, each undo taking one back)'
    if pieces[0] != ['1', '2', '4', '5'] or pieces[1] != pieces[0] + ['6'] or pieces[2] != pieces[1] + ['7'] or pieces[3] != pieces[1] or pieces[4] != pieces[0]:
        return f'the pieces as the batches came and went: {pieces}'
    ops = re.findall(r'script: op (\{[^\n]*\})', ed or '')
    if len(ops) != 3 or not json.loads(ops[-1]).get('written'):
        return f'the script\'s op answers: {ops}'
    _, f3 = section('file3')
    if not f3 or re.search(r'^(solid|point) ', f3, re.M) or not re.search(r'^add 1 character 910 3 at 2 0 4 turn 90 0 0 .*own stay 3$', f3, re.M) or 'Lucy B' in f3 or 'hide' in f3:
        return f'the file after the two undos isn\'t the first batch\'s world: {f3}'
    level_ops_clean(os.path.join(LEVELS, 'level_ops'))
    return None


def favourites_and_copies(out):
    """Report 405: the level's own object and scenery piece each have a Model section (their name, world and size) and
    go into Favourites, kept in the settings file; a kit wall of the level's own is a kit piece and its duplicate is
    the user's own, solid by its box; the two picked together make a prefab and a clipboard of two copies where they
    stand; the object's duplicate is a copy, still a favourite; the Favourites folder lists both."""
    said = re.findall(r'script: model: ([^|\n]*) \| from ([^|\n]*) \| size (\S+) (\S+) (\S+) \| kit (\S+) \| favourite (\w+)', out)
    if len(said) != 7:
        return f'{len(said)} Model sections printed, not 7: {said}'
    obj, obj_fav, sc, sc_fav, wall, wall_copy, obj_copy = said
    if not (obj[0] == 'Meridell Village, object 4' and "the level's own" in obj[1] and obj[6] == 'no' and obj_fav[6] == 'yes'):
        return f'object 4 of the level: {obj} then {obj_fav}'
    if not (sc[0] == 'Meridell Village, scenery 0.3274560.2' and "the level's own" in sc[1] and sc[6] == 'no' and sc_fav[6] == 'yes'):
        return f'scenery piece 0.3274560.2 of the level: {sc} then {sc_fav}'
    if not (wall[5] == 'wall' and wall[0].startswith('Meridell Village: wall') and wall_copy[5] == 'wall' and 'a copy' in wall_copy[1]):
        return f"the level's kit wall and its duplicate: {wall} then {wall_copy}"
    if not ('a copy' in obj_copy[1] and obj_copy[6] == 'yes' and float(obj_copy[2]) > 0.5):
        return f"object 4's duplicate: {obj_copy}"
    clip = re.findall(r'script: clip: add \d+ (scenery 1023 0 3274560 2|model 1023 4) at ', out)
    if sorted(clip) != ['model 1023 4', 'scenery 1023 0 3274560 2']:
        return f"the clipboard doesn't have copies of the object and the scenery piece: {clip}"
    prefab = os.path.join(LEVELS, 'r405', 'prefabs', 'Test 405.txt')
    text = open(prefab, encoding='utf-8').read() if os.path.exists(prefab) else ''
    if not ('model 1023 4 at' in text and 'scenery 1023 0 3274560 2 at' in text):
        return f"the prefab doesn't have the two copies: {text}"
    level = open(os.path.join(LEVELS, 'r405', '1023.txt'), encoding='utf-8').read()
    if not re.search(r'^add \d+ scenery 1023 0 3461504 0 at [^\n]* solid box$', level, re.M) or not re.search(r'^add \d+ model 1023 4 at ', level, re.M):
        return f"the duplicates aren't in the level's file (the wall solid by its box): {level}"
    favs = open(os.path.join(LEVELS, 'r405', 'level-editor.txt'), encoding='utf-8').read()
    if 'favourite model 1023 4' not in favs or 'favourite scenery 1023 0 3274560 2' not in favs:
        return f"the favourites aren't kept: {favs}"
    listed = re.findall(r'add window: ([^|\n]*) \|', out)
    if sorted(listed) != ['Meridell Village, object 4', 'Meridell Village, scenery 0.3274560.2']:
        return f'the Favourites folder lists {listed}'
    return None


def cloud_cores(out):
    """Reports 403 and 404: the 1300 clouds' scrolling parts fade to nothing at their foot; their cut cores (which write
    depth) keep only the triangles solid at all three corners, so some cores are cut short, and none is empty."""
    cores = [(int(p), int(n), int(m)) for p, n, m in re.findall(r'scroll core of 1300 part (\d+): (\d+) of (\d+) triangles', out)]
    if not cores:
        return 'no scroll cores of 1300 were traced'
    cut = [c for c in cores if 0 < c[1] < c[2]]
    if not cut:
        return f'no scrolling part of 1300 has its core cut to its solid triangles: {cores[:12]}'
    return None


def treasure_kept(out):
    """The user's dig and pickups across visits: on the first visit everything is put down, the Treasure Map's pickup
    gives dig 1's map (its marker shows), walking into the site digs it (the marker goes, 37 NP drop and are picked
    up, its `dug` event runs), and the map, the potion and one Red Negg are picked up for good; back from the hall
    none of them is put down again, the second Red Negg is kept off by the once-in-an-area rule, and walking into the
    dug site does nothing; after a new game all four are put down again, the map is new and the site digs again."""
    before, quit, after = out.partition('Quit on tick')
    if not quit:
        return 'no Quit'
    arrive = "went through a door to the user's world 91000"
    visits = before.split(arrive)
    if len(visits) != 3:
        return f'2 visits wanted before the new game, not {len(visits) - 1}'
    first, back = visits[1], visits[2]
    for i in (2, 3, 4, 5):
        if not re.search(rf'ADDED item {i} \(\d+\) of 91000 put down', first):
            return f'item {i} not put down on the first visit'
    steps = [r'MAP of dig 1 of world 91000 given on tick \d+\n', r'MARKER of dig 1 of 91000 on', r'DIG 1 of 91000 started',
             r'MARKER of dig 1 of 91000 off', r'DIG 1 of 91000 reward Money\(37\) dropped', r'DIG 1 of 91000 dug', r'EVENT 6 of 91000']
    at = 0
    for p in steps:
        m = re.compile(p).search(first, at)
        if not m:
            return f'no {p} after the one before on the first visit'
        at = m.end()
    if not re.search(r'EVENT 8 of 91000', first):
        return "the dig's 37 NP weren't picked up"
    for i in (2, 3, 4):
        if not re.search(rf'TAKEN item {i} of 91000', first):
            return f'item {i} not kept as taken'
    if re.search(r'TAKEN item 5 ', before):
        return 'the second Red Negg was taken'
    if re.search(r'ADDED item [234] ', back):
        return 'a taken item came back on the second visit'
    if not re.search(r'ADDED item 5 \(174\) of 91000 vetoed', back):
        return 'the second Red Negg was not kept off on the second visit'
    if re.search(r'DIG 1 of 91000 started|MARKER of dig 1 of 91000 on', back):
        return 'the dug site dug again or showed its marker on the second visit'
    if arrive not in after:
        return 'the new game never came to 91000'
    for i in (2, 3, 4, 5):
        if not re.search(rf'ADDED item {i} \(\d+\) of 91000 put down', after):
            return f'item {i} not put down after the new game'
    if not re.search(r'MAP of dig 1 of world 91000 given on tick \d+\n', after) or 'DIG 1 of 91000 started' not in after:
        return "the new game's map or dig didn't come"
    return None


def petpets_kept(out):
    """The user's wild petpet and shrine: the shrine starts with the world and, the hero coming up behind its two
    Mortogs, both flee into its zone and hold (the hold range widened by 5 s on the first rise), so it is won with
    score 2 and its won event runs; fed, the wild petpet eats and joins as kind 0, away and not defeated, its petpet
    events run (`petpet` and `petpet 0` with the tests `petpet 0` and `petpet any`, the `when` test `petpet 0`), the
    `petpet none` test held only before; the live petpet removed, it comes back where it ate and is fed again; and
    after leaving and coming back it is kept off while a petpet of its type is the hero's."""
    out, quit, _ = out.partition('Quit on tick')
    if not quit:
        return 'no Quit'
    before, _, rest = out.partition("went through a door to the user's world 91000")
    if not rest:
        return 'never came to 91000'
    first, _, back = rest.partition("went through a door to the user's world 91000")
    if not back:
        return 'never came back to 91000'
    steps = [r'GAME shrine 4 of 91000 started', r'GAME shrine 4: [12] Mortogs hold \(rise 1, hold 30 to 35 s\)', r'GAME shrine 4 of 91000 won with score 2',
             r'EVENT 9 of 91000']
    at = 0
    for p in steps:
        m = re.compile(p).search(first, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    if re.search(r'GAME shrine 4: 2 Mortogs hold \(rise [23], hold 35 to 40 s\)', first):
        return 'the second rise widened the hold range'
    m = re.search(r'PETPET kind 0 \(type 450\) joined at (\S+ \S+ \S+), added character 1 of 91000 away', first)
    if not m:
        return "the wild petpet (added character 1) didn't join"
    if not re.search(r'wild petpet 450 ate item 150 on tick \d+ and joins with T', first[m.end():]):
        return 'the join was not the game\'s own'
    if not re.search(r'EVENT 7 of 91000', first[:m.start()]):
        return "the petpet none test didn't hold before the join"
    spot = m.group(1)
    after = first[m.end():]
    m = re.compile(r'PETGONE on tick \d+').search(after)
    if not m:
        return 'the live petpet was never removed'
    for e in (5, 6, 8):
        if not re.search(rf'EVENT {e} of 91000', after[:m.start()]):
            return f'event {e} did not run after the join'
    gone = after[m.end():]
    if not re.search(rf'PETPET added character 1 of 91000 comes back at {re.escape(spot)}', gone):
        return f'added character 1 did not come back at {spot}, where it ate'
    if not re.search(r'wild petpet 450 ate item 150 on tick \d+ and joins with T', gone):
        return 'the petpet back was not fed again'
    if re.search(r'EVENT 11 of 91000', out):
        return 'the join was told as a defeat'
    if len(re.findall(r'EVENT 7 of 91000', out)) != 1:
        return 'the petpet none test held with a petpet'
    if not re.search(r'PETPET added character 1 of 91000 kept off: a petpet of its type 450 is the hero', back):
        return 'the wild petpet was put out again while its type was the live petpet'
    return None


def minigames_played(out):
    """Each minigame of the user's from its start to its prize: the wheel's fee taken, a spin won and the go-on prompt
    answered no, paying the 758 copy's 45 NP; the trial's clock up from its gate to the finish (its time shown held);
    the find game's three things found before its clock ran out; the targets down after two blows each; the delivery's
    two items given and taken; and the arena's two waves cleared on the HUD clock, with the prize for under a minute."""
    steps = [r'GAME wheel 2 \(copy 758\) pressed with \d+ NP', r'GAME wheel 2 answered yes', r'GAME wheel 2 stopped at \S+ on cell \d: win \(round 0\)',
             r'GAME wheel 2 answered no', r'GAME wheel 2 paid 45 NP', r'GAME wheel 2 of 91000 won with score 1', r'EVENT 4 of 91000',
             r'GAME trial 20 of 91000 started', r'GAME trial 20 of 91000 won with score \d+', r'EVENT 21 of 91000',
             r'GAME find 40 of 91000 started', r'GAME find 40 of 91000 won with score 3', r'EVENT 46 of 91000',
             r'GAME targets 50 of 91000 started', r'GAME targets 50: target 51 hit \(1 of 2\)', r'GAME targets 50: target 51 hit \(2 of 2\)', r'EVENT 58 of 91000',
             r'GAME targets 50: target 52 hit \(1 of 2\)', r'GAME targets 50: target 52 hit \(2 of 2\)',
             r'GAME targets 50 of 91000 won with score 2', r'EVENT 57 of 91000',
             r'GAME delivery 60 gave 2 of item 51', r'EVENT 65 of 91000', r'GAME delivery 60 of 91000 won with score 2', r'EVENT 66 of 91000',
             r'CLEARED 70 wave 1 of 2', r'CLEARED 70 wave 2 of 2', r'EVENT 72 of 91000']
    at = 0
    for p in steps:
        m = re.compile(p).search(out, at)
        if not m:
            return f'no {p} after the one before'
        at = m.end()
    if re.search(r'GAME \w+ \d+ of 91000 lost', out):
        return 'a game was lost: ' + re.search(r'GAME \w+ \d+ of 91000 lost.*', out).group(0)
    if not re.search(r'timer on tick \d+: \S+ s \(up, limit 120\)', out):
        return "the trial's clock was never seen counting up"
    if not re.search(r'timer on tick \d+: \S+ s \(down, limit 0\)', out):
        return "the find game's clock was never seen counting down"
    return None


def climb_ticks(out):
    """The hero's ticks in a trace: (tick, x, y, z, state, action)."""
    return [(int(m.group(1)), float(m.group(2)), float(m.group(3)), float(m.group(4)), int(m.group(5)), int(m.group(6)))
            for m in re.finditer(r'^\s*(\d+) pos \(\s*(\S+)\s+(\S+)\s+(\S+)\) state +(\d+) phase +-?\d+ action +(\d+)', out, re.M)]


def user_ladder_climbed(out):
    """The ladder of the user's: walking into its front takes hold of it (state 41, about 0.9 in front of its face at 9.5);
    he climbs it rung by rung and off its top (clip 135) onto the box behind it, where he ends standing at its height,
    6, on top of the box (z beyond its front at 10)."""
    t = climb_ticks(out)
    on = [p for p in t if p[4] == 41]
    if not on:
        return 'the hero never took hold of the ladder (state 41)'
    if not all(abs(p[1]) < 0.05 and 8.0 < p[3] < 10.5 for p in on):
        return f'on the ladder off its line: {next(p for p in on if not (abs(p[1]) < 0.05 and 8.0 < p[3] < 10.5))}'
    if not any(p[5] == 135 for p in on):
        return 'he never climbed off its top (clip 135)'
    if max(p[2] for p in on) < 6.0:
        return f'he climbed only to {max(p[2] for p in on):.2f}'
    end = t[-1]
    if on[-1][0] > end[0] - 30 or not (abs(end[2] - 6.0) < 0.01 and 10.0 < end[3] < 14.0 and end[4] in (1, 2, 3)):
        return f'he ended at {end}, not standing on the box top (height 6, z 10 to 14)'
    return None


def user_ledge_shimmied(out):
    """The ledges of the user's: a running jump at the first one's front hangs from it (state 30, his feet 4.75 under
    its top less his height); the stick shimmies him one way along it and then back the other way, past its start onto
    the joined ledge beside it (x beyond 34), still hanging; up pulls him onto that ledge's block, where he stands at
    its height, 5."""
    t = climb_ticks(out)
    hang = [p for p in t if p[4] == 30]
    if not hang:
        return 'the hero never hung from the ledge (state 30)'
    first = t.index(hang[0])
    if t[first - 1][4] not in (7, 8, 9, 10):
        return f'the hang came from state {t[first - 1][4]}, not a jump'
    run = t[first:t.index(hang[-1]) + 1]
    if any(p[4] != 30 for p in run):
        return f'he left the hang on the way: {next(p for p in run if p[4] != 30)}'
    if not all(1.0 < p[2] < 1.5 for p in hang if p[5] in (60, 61, 73)):
        return 'he hung at the wrong height'
    lo = min(p[1] for p in hang)
    hi = max(p[1] for p in hang)
    if lo > 28.0:
        return f'he never shimmied the first way (x only down to {lo:.2f})'
    if hi < 35.0:
        return f'he never shimmied onto the joined ledge (x only up to {hi:.2f})'
    end = t[-1]
    if not (abs(end[2] - 5.0) < 0.05 and 10.0 < end[3] < 14.0 and 34.5 < end[1] < 42.0 and end[4] in (1, 2, 3)):
        return f'he ended at {end}, not on the joined ledge\'s block (height 5)'
    return None


def user_ledge_dropped(out):
    """The ledge of the user's from above: walking slowly off its block's top at the front drops the hero over its
    edge (state 37) into the hang (state 30), 0.475 in front of its face at z 10 and his feet 1.35 up, where he
    stays."""
    t = climb_ticks(out)
    drop = [p for p in t if p[4] == 37]
    if not drop:
        return 'the hero never dropped over the edge (state 37)'
    after = t[t.index(drop[-1]) + 1:]
    if not after or after[0][4] != 30:
        return f'the drop ended in {after[0] if after else None}, not the hang'
    if any(p[4] != 30 for p in after):
        return f'he left the hang: {next(p for p in after if p[4] != 30)}'
    end = t[-1]
    if not (abs(end[2] - 1.35) < 0.05 and abs(end[3] - 9.525) < 0.05):
        return f'he hangs at {end}, not 0.475 in front of the face with his feet 1.35 up'
    return None


def user_wall_climbed(out):
    """The climbing wall of the user's: walking into its front takes hold of it (state 21); the stick climbs it to
    its top edge (his feet above 4), and he climbs over onto its top, where he stands at its height, 8."""
    t = climb_ticks(out)
    on = [p for p in t if p[4] == 21]
    if not on:
        return 'the hero never took hold of the wall (state 21)'
    if max(p[2] for p in on) < 4.0:
        return f'he climbed only to {max(p[2] for p in on):.2f}'
    if not any(p[5] == 59 for p in on):
        return 'he never climbed over its top (clip 59)'
    end = t[-1]
    if not (abs(end[2] - 8.0) < 0.05 and 10.5 < end[3] < 13.5 and end[4] in (1, 2, 3)):
        return f'he ended at {end}, not on the wall\'s top (height 8)'
    return None


def user_line_slid(out):
    """The grab line of the user's: a jump at it takes hold of it (state 28, his feet 1.5 under it); he slides down it
    along its 20 to its end at z 24, lets go there and lands beyond it."""
    t = climb_ticks(out)
    on = [p for p in t if p[4] == 28]
    if not on:
        return 'the hero never took hold of the line (state 28)'
    if not all(abs(p[2] - 1.5) < 0.05 and abs(p[1] - 90.0) < 0.1 for p in on):
        return 'he hung off the line'
    if on[-1][3] - on[0][3] < 15.0 or on[-1][3] > 24.5:
        return f'he slid from z {on[0][3]:.2f} to {on[-1][3]:.2f}, not to its end at 24'
    end = t[-1]
    if not (end[2] == 0.0 and end[3] > 24.0):
        return f'he ended at {end}, not landed beyond the line'
    return None


def user_rope_across(out):
    """The Rope Gun anchor of the user's: with the gun given, the anchor is selected, the rope fired (state 27) reels
    the hero from the near platform across the gap to hang under it (rope phase 4, over the far platform and above
    it); Square lets go (state 7) and he lands on the far platform at its height, 8."""
    if not re.search(r'rope anchor 0 at 120\.0,20\.0,27\.0 selected', out):
        return 'the anchor was never selected'
    hang = re.findall(r'^\s*(\d+) pos \(\s*(\S+)\s+(\S+)\s+(\S+)\) state 27[^\n]*\n\s+rope phase Some\(4\)', out, re.M)
    if not hang:
        return 'the rope never reached its hang (phase 4)'
    if not any(float(z) > 24.0 and float(y) > 10.0 for _, _, y, z in hang):
        return 'the hang was not over the far platform'
    t = climb_ticks(out)
    let_go = [p for p in t if p[0] > int(hang[-1][0]) and p[4] == 7]
    if not let_go:
        return 'he never let go'
    end = t[-1]
    if not (abs(end[2] - 8.0) < 0.01 and 24.0 < end[3] < 32.0):
        return f'he ended at {end}, not on the far platform (height 8, z 24 to 32)'
    return None


def user_ceiling_crossed(out):
    """The climbing ceiling of the user's: a jump under it takes hold of it (state 21, still pose 48, his feet 1.5
    under it less his height); the stick moves him along it hand over hand (clip 46) to near its far side; Square lets go
    and he lands under it."""
    t = climb_ticks(out)
    on = [p for p in t if p[4] == 21]
    if not on or on[0][5] != 48:
        return 'the hero never hung from the ceiling (state 21, pose 48)'
    if not all(abs(p[2] - 1.5) < 0.05 for p in on):
        return 'he hung at the wrong height'
    if not any(p[5] == 46 for p in on) or on[-1][3] - on[0][3] < 2.0:
        return f'he did not move along it (z {on[0][3]:.2f} to {on[-1][3]:.2f})'
    end = t[-1]
    if end[4] == 21 or end[2] != 0.0:
        return f'he ended at {end}, not let go and landed'
    return None


def mover_lines(out):
    """Each MOVERS trace line, or each run of the script's `movers` lines, as one string joined by '; '."""
    lines = [m.group(1) for m in re.finditer(r'MOVERS tick \d+: (.*)', out)]
    if lines:
        return [(int(re.search(r'MOVERS tick (\d+)', m.group(0)).group(1)), m.group(1)) for m in re.finditer(r'MOVERS tick \d+: (.*)', out)]
    runs, cur = [], None
    for m in re.finditer(r'script: (hero at .* riding .*|mover \d+ at .*|animated \d+ .*)', out):
        t = m.group(1)
        if t.startswith('hero at'):
            cur = [t]
            runs.append(cur)
        elif cur is not None:
            cur.append(t)
    return [(k, '; '.join(r)) for k, r in enumerate(runs)]


def mover_rows(out):
    """The hero (place, facing, gap, what he rides), each mover (how far along, its words) with its things' places
    and turns, and each animated model (state, time, place), sample by sample."""
    rows = []
    for tick, text in mover_lines(out):
        parts = text.split('; ')
        h = re.match(r'hero at (\S+) (\S+) (\S+) facing (\S+) (\S+) gap (\S+) riding (\S+)', parts[0])
        if not h:
            continue
        row = {'tick': tick, 'hero': tuple(float(h.group(i)) for i in (1, 2, 3)), 'facing': (float(h.group(4)), float(h.group(5))),
               'gap': float(h.group(6)), 'riding': h.group(7), 'movers': {}, 'things': {}, 'anims': {}}
        for p in parts[1:]:
            mm = re.match(r'mover (\d+) at ([\d.]+)([^,]*)', p)
            if mm:
                row['movers'][mm.group(1)] = (float(mm.group(2)), mm.group(3).split())
                for t in re.finditer(r', (\d+) at (\S+) (\S+) (\S+) turn (\S+) (\S+) (\S+)', p):
                    row['things'][t.group(1)] = tuple(float(t.group(i)) for i in range(2, 8))
            am = re.match(r'animated (\d+) state (\d+) time (\S+)(?: at (\S+) (\S+) (\S+))?', p)
            if am:
                row['anims'][am.group(1)] = (int(am.group(2)), float(am.group(3)), tuple(float(am.group(i)) for i in (4, 5, 6)) if am.group(4) else None)
        rows.append(row)
    return rows


def movers_ridden(out):
    """The hero carried by the user's movers: on the sliding platform his place on it held (to 0.2) while it slides 8
    or more; on the lift his feet on its top (to 0.25) while it rises 5 or more and comes back down; on the turntable
    his distance from its middle held (to 0.2) while it takes him 90 degrees or more round, his facing turned with him;
    on the swinging plank his angle about its pivot the plank's (to 3 degrees) through 20 degrees or more of swing;
    and the gate held shut until the event area under his feet opened it, then walked through."""
    rows = mover_rows(out)
    if not rows:
        return 'no MOVERS lines'
    # The samples he stands on thing t (his ground owner, 0.25 or less above it: a drop is still falling).
    on = lambda t: [r for r in rows if r['riding'] == t and t in r['things'] and r['gap'] <= 0.25]
    spread = lambda v: max(v) - min(v) if v else 0.0
    # The sliding platform.
    s = on('1')
    if len(s) < 10:
        return f'he rode the sliding platform in {len(s)} samples'
    if spread([r['things']['1'][0] for r in s]) < 8:
        return f"the sliding platform moved {spread([r['things']['1'][0] for r in s]):.2f} under him"
    for k in (0, 2):
        d = spread([r['hero'][k] - r['things']['1'][k] for r in s])
        if d > 0.2:
            return f"his place on the sliding platform changed by {d:.2f} along {'xz'[k // 2]}"
    # The lift.
    s = on('3')
    ys = [r['things']['3'][1] for r in s]
    if len(s) < 10 or spread(ys) < 5:
        return f'he rode the lift in {len(s)} samples through {spread(ys):.2f}'
    top = max(range(len(ys)), key=lambda i: ys[i])
    if min(ys[top:]) > 0.5:
        return f'the lift never took him back down (lowest after the top {min(ys[top:]):.2f})'
    bad = [r for r in s if abs(r['hero'][1] - (r['things']['3'][1] + 0.5)) > 0.25]
    if bad:
        return f"his feet were {bad[0]['hero'][1] - bad[0]['things']['3'][1] - 0.5:+.2f} off the lift's top on tick {bad[0]['tick']}"
    # The turntable.
    s = on('5')
    if len(s) < 8:
        return f'he rode the turntable in {len(s)} samples'
    r = [math.hypot(x['hero'][0] - 40, x['hero'][2] - 20) for x in s]
    if spread(r) > 0.2:
        return f'his distance from the turntable middle changed by {spread(r):.2f}'

    def swept(angles):
        total, last = 0.0, angles[0]
        for a in angles[1:]:
            total += (a - last + 180) % 360 - 180
            last = a
        return total
    round_by = swept([math.degrees(math.atan2(x['hero'][2] - 20, x['hero'][0] - 40)) for x in s])
    faced_by = swept([math.degrees(math.atan2(x['facing'][1], x['facing'][0])) for x in s])
    if abs(round_by) < 90:
        return f'the turntable took him {round_by:.0f} degrees round'
    if abs(faced_by - round_by) > 15:
        return f'he went {round_by:.0f} degrees round but his facing turned {faced_by:.0f}'
    # The swinging plank.
    s = on('7')
    if len(s) < 8:
        return f'he rode the swinging plank in {len(s)} samples'
    plank = [math.degrees(math.atan2(x['things']['7'][2] - 20, 6 - x['things']['7'][1])) for x in s]
    hero = [math.degrees(math.atan2(x['hero'][2] - 20, 6 - x['hero'][1])) for x in s]
    if spread(plank) < 20:
        return f'the plank swung {spread(plank):.1f} degrees under him'
    if spread([a - b for a, b in zip(hero, plank)]) > 3:
        return f"his angle about the pivot left the plank's by {spread([a - b for a, b in zip(hero, plank)]):.1f} degrees"
    # The gate.
    if not re.search(r'EVENT 21 of 91000', out):
        return 'the gate area never fired'
    shut = [x for x in rows if '9' in x['things'] and x['things']['9'][1] < 2]
    past = [x for x in shut if x['hero'][2] > 40.3]
    if past:
        return f"he was through the shut gate on tick {past[0]['tick']} at z {past[0]['hero'][2]:.2f}"
    if not [x for x in rows if x['hero'][2] > 44]:
        return f"he never got through the gate (farthest z {max(x['hero'][2] for x in rows):.2f})"
    last = rows[-1]['movers'].get('10')
    if not last or last[0] < 0.999 or 'stopped' not in last[1]:
        return f'the gate ended {last}'
    return None


def clip_ridden(out):
    """An added disc model looping its own clip (the game's object states: loop state 0, its time going round) with
    the hero standing on it: he rides it (the game's carry) through the samples while its clip moves it, his place
    on it along z held to 1."""
    rows = mover_rows(out)
    a = [x for x in rows if '20' in x['anims']]
    if len(a) < 10:
        return f'{len(a)} samples of the animated model'
    if any(x['anims']['20'][0] != 0 for x in a) or len({round(x['anims']['20'][1], 2) for x in a}) < 8:
        return f"the model's clip: {[x['anims']['20'][:2] for x in a[:4]]}"
    ats = [x['anims']['20'][2] for x in a if x['anims']['20'][2]]
    moved = max(math.dist(p, q) for p in ats for q in ats) if ats else 0.0
    if moved < 8:
        return f'the clip moved the model {moved:.2f}'
    riding = [x for x in a if x['riding'] == '20']
    if len(riding) < len(a) - 1:
        return f"he rode the model in {len(riding)} of {len(a)} samples ({[x['riding'] for x in a]})"
    held = [x['hero'][2] - x['anims']['20'][2][2] for x in riding if x['anims']['20'][2]]
    if max(held) - min(held) > 1.0:
        return f'his place on the model along z changed by {max(held) - min(held):.2f}'
    return None


def use_effect_follows(out):
    """Report 389: a Red Juppie's use effect starts at the hero, its emitters follow him as he walks off (each
    sampled place near his own and the last 4 or more units from the first), and it is let go when they end: 12 ticks
    of births, then the ribbon's 1.6 s (SPEC-0034 3.15)."""
    m = re.search(r'USE EFFECT 2000 of item 150 at .* on tick (\d+): object \d+, (\d+) emitters', out)
    if not m:
        return 'the use effect never started'
    if int(m.group(2)) < 2:
        return f'only {m.group(2)} emitters started'
    at = [tuple(map(float, g)) for g in re.findall(r'USE EFFECT object \d+ at the hero \((-?[\d.]+), (-?[\d.]+), (-?[\d.]+)\)', out)]
    if len(at) < 2:
        return f'only {len(at)} places of the effect while it played'
    moved = math.dist((at[0][0], at[0][2]), (at[-1][0], at[-1][2]))
    if moved < 4.0:
        return f'the effect moved only {moved:.1f} while the hero walked'
    end = re.search(r'USE EFFECT object \d+ ended on tick (\d+)', out)
    if not end:
        return 'the effect was never let go'
    if not 100 <= int(end.group(1)) - int(m.group(1)) <= 115:
        return f'it ended {int(end.group(1)) - int(m.group(1))} ticks after it started'
    return None


def story_told(out):
    """The `story` script's eleven looks at what part 50 shows: on entering, the message, L1's and L2's prompts
    waiting behind R1's and R2's, the red clock and the bar on enemy 5 with its name and full health; at the plain
    sign the game's Examine prompt (R1's waiting) and Square showing its words in the text box, then closing it; the
    signpost's board given the user's words and its Examine; the book station's Read Book, its book 5 opened and
    closed; the press area's words, Square running its event (a message, the Square and Cross prompts); and the box
    that takes the message, the bar, two prompts and the clock away."""
    blocks, cur, done = [], None, True
    for m in re.finditer(r'script: story (.*)', out):
        t = m.group(1).rstrip()
        if done and t != 'text box open':
            cur = []
            blocks.append(cur)
        cur.append(t)
        done = t.startswith('books:') or t == 'text box open'
    if len(blocks) != 11:
        return f'the script printed {len(blocks)} story blocks, not 11'
    def want(k, *pats, none=()):
        text = '\n'.join(blocks[k])
        for p in pats:
            if not re.search(p, text, re.M):
                return f'look {k + 1} has no {p}: {blocks[k]}'
        for p in none:
            if re.search(p, text, re.M):
                return f'look {k + 1} still has {p}: {blocks[k]}'
        return None
    checks = [
        (0, [r'^prompt l1 "Guard" \(\d+ ticks left\), waiting$', r'^prompt l2 "Map", waiting$', r'^prompt r1 "Jump"$', r'^prompt r2 "Items" \(\d+ ticks left\)$',
             r'^message "The story begins"', r'^bar on 5 named "Field Boss"$', r'^clock colour \[255, 80, 80, 128\]$', r"^books: \d+ of the game's, the user's \[5\]; pending -1"], []),
        (1, [r'^square caption "Examine"$', r'^prompt r1 "Jump", waiting$'], []),
        (2, [r'^text box open$'], []),
        (3, [], [r'^text box open$']),
        (4, [r'^square caption "Examine"$'], [r'^text box open$']),
        (5, [r'^square caption "Read Book"$', r"the user's \[5\]; pending 5 cursor -1$"], []),
        (6, [r"pending 5 cursor 5$"], []),
        (7, [r"cursor -1$"], []),
        (8, [r'^square caption "Ring the bell"$'], []),
        (9, [r'^message "Ding!"', r'^prompt square "Shout"$', r'^prompt cross "Run"$', r'^square caption "Shout"$', r'^prompt r1 "Jump", waiting$'], [r'^prompt r2']),
        (10, [r'^prompt r1 "Jump"$', r'^prompt cross "Run"$', r'^prompt l2 "Map", waiting$'],
         [r'^message', r'^bar on', r'^monster bar', r'^clock colour', r'^prompt l1', r'^prompt square']),
    ]
    for k, pats, none in checks:
        problem = want(k, *pats, none=none)
        if problem:
            return problem
    m = re.search(r'^monster bar "Field Boss" on added 5 hp (\d+) frame (\d+) fill (\d+) t \d+$', '\n'.join(blocks[0]), re.M)
    if not m or int(m.group(1)) <= 0 or m.group(2) != m.group(3):
        return f"the monster bar wasn't on enemy 5 at full health: {blocks[0]}"
    for p in [r'SIGN 2 read on tick \d+: Welcome to the field', r'USER SIGN 4 of world 91000 on Near\(1023, .*board at .*To the book', r'PRESS 7 on tick \d+', r'EVENT 7 of 91000 ran', r'EVENT 8 of 91000 ran']:
        if not re.search(p, out):
            return f'no {p}'
    return None


def puzzles_solved(out):
    """The puzzle pieces of the user's: the shut gate stops the hero walking at it (his z stays under 23.5 before the
    first push); Square at the block's back and the stick push it 1 at a time (SPEC-0048 L = 0.5 S) until its room
    refuses the push past z 14, where it presses the plate; the hero's swing flips the hit switch on; two Square
    presses at the statue turn it from 270 to 360, on (SPEC-0041 1353's test vector), the hero held through each
    turn; the gate, all its switches on, opens (its event runs), and the hero walks through it into the area past
    it, whose tests (gate open, switches on, statue facing 0) hold."""
    pos = [(int(m.group(1)), float(m.group(2)), float(m.group(3)), float(m.group(4))) for m in re.finditer(r'^\s*(\d+) pos \(\s*(\S+)\s+(\S+)\s+(\S+)\)', out, re.M)]
    pushes = [(int(m.group(1)), [float(v) for v in m.group(2).split(',')]) for m in re.finditer(r'block \d+ push toward \S+ for \d+ ticks on tick (\d+) from \[([^\]]*)\]', out)]
    if not pos:
        return 'no pos lines'
    if not pushes:
        return 'the block was never pushed'
    before = [p for p in pos if 20 <= p[0] < pushes[0][0] and abs(p[1]) < 3]
    if not before or max(p[3] for p in before) > 23.5 or max(p[3] for p in before) < 21:
        return f"walking at the shut gate he got to z {max((p[3] for p in before), default=0):.2f} (it should stop him short of 23.5)"
    ends = [round(v[2], 2) for _, v in pushes]
    if ends != [10.0, 11.0, 12.0, 13.0]:
        return f'the pushes started from z {ends} (10 to 13, the room refusing the push past 14)'
    for line, what in [(r'PUZZLE plate 3 pressed on tick', 'the block never pressed the plate'),
                       (r'PUZZLE hitswitch 4 struck: on on tick', 'the swing never flipped the hit switch'),
                       (r'PUZZLE statue 5 turned to 315 on tick \d+ \(on false\)', 'the first press did not turn the statue to 315'),
                       (r'PUZZLE statue 5 turned to 360 on tick \d+ \(on true\)', 'the second press did not turn the statue to 360, on'),
                       (r'PUZZLE gate 6 open on tick', 'the gate never got all the way open'),
                       (r'EVENT 9 of 91000 ran on tick', "the gate's switched event never ran"),
                       (r'EVENT 10 of 91000 ran on tick \d+ at (?:Some\()?\[[-\d.]+, [-\d.]+, (2[89]|3\d)\.', 'the area past the gate never ran')]:
        if not re.search(line, out):
            return what
    if len(re.findall(r'PUZZLE statue 5 turned by Square', out)) != 2:
        return f"the statue was turned by {len(re.findall(r'PUZZLE statue 5 turned by Square', out))} presses (2 wanted)"
    end = pos[-1]
    if end[3] < 28:
        return f'he ended at {end}, not through the gate (z beyond 28)'
    return None


def hero_track(out):
    """The hero's positions in a NEOPETS_TRACE_GOD run."""
    return [tuple(float(v) for v in m.groups()) for m in re.finditer(r'^\s*\d+ pos \(\s*(\S+)\s+(\S+)\s+(\S+)\)', out, re.M)]


def stops_short_of(z):
    def test(out):
        track = hero_track(out)
        if not track:
            return 'no hero positions'
        far = max(p[2] for p in track)
        return None if z - 2.0 < far < z else f'walked to z {far:.2f}, not stopped just short of {z}'
    return test


def climbs_to(y):
    def test(out):
        track = hero_track(out)
        if not track:
            return 'no hero positions'
        top = max(p[1] for p in track)
        return None if abs(top - y) < 0.25 else f'highest point {top:.2f}, not {y}'
    return test


# name, spec, ticks, pack, extra arguments, environment, test.
def scene(name, spec, ticks, pack, start, flags, env, *steps, free=True):
    """A cutscene: its steps come in this order ('c7' camera 7, 'l17' line 17, 'm4' the hero moved to locator 4, 'w' and 'W43' the
    hero or an entity walking, 'b' the screen faded out, 'f54' flag 54 set, else a pattern) and the hero is free at the end."""
    def test(out):
        at = 0
        for s in steps:
            n = s[1:]
            p = (rf'camera Some\(\({n}, ' if s[0] == 'c' and n.isdigit() else rf'LevelMsg line {n} on' if s[0] == 'l' and n.isdigit() else rf'hero moved to locator {n} of' if s[0] == 'm' and n.isdigit()
                 else r'hero walk true' if s == 'w' else rf'entity walks \[{n}\]' if s[0] == 'W' and n.isdigit() else r'fade to 128' if s == 'b' else rf'flags on \[[^\]]*\b{n}\b' if s[0] == 'f' and n.isdigit() else s)
            m = re.compile(p).search(out, at)
            if not m:
                return f'no {s} after the steps before it'
            # A step may be on the line of the one before it.
            at = m.start() + 1 if p.startswith(('hero walk', 'entity')) else m.end()
        last = re.findall(r'scene on tick (\d+): (camera .*)', out)
        if free and not (last and re.match(r'camera None fade to 0 bars 0 held false hero walk false', last[-1][1])):
            return f'the hero is not free at the end: {last[-1:]}'
        return None
    args = (['--start', start] if start else []) + [a for f in flags for a in ('--flag', str(f))]
    more = env.pop('args', [])
    return name, spec, ticks, pack, args + more, dict({'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, **{'NEOPETS_' + k: v for k, v in env.items()}), test


STILL = {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}

SCENARIOS = [
    # Parts 65 and 66: the level tools' answers as JSON Lines, and the MCP server over its pipes (each with its own
    # levels folder, its catalogue read from the disc there the first time).
    ("level tools json", "part 65: --json on --level-catalog, --level-check and --level-script; --level-schema", 0, 0, ['--py', 'json'], {'NEOPETS_LEVELS_DIR': os.path.abspath(os.path.join(LEVELS, 'json'))}, None),
    ("mcp server", "part 66: neopets-app --mcp: initialize, tools/list, world_new, check, world_write good and bad, part 67's world_change good and refused, picture; part 71's names_unnamed, name_set, names_find and name_clear; part 73's solve, and check with the solver's finding; part 69's picture_grid, picture_piece, a pair (before) and contact_sheet on names_unnamed's tile; part 68's world_query, its world kept and loaded again when its file changes; part 70's live tools with no game open; part 76's text_fit (a long say, a prompt's brackets), fonts and check's text-fit warning with its fix; part 75's playtest stuck on that quest with why and its picture (the quest written again); part 77's balance; part 81's quest_read, quest_write and a refused quest_write; part 74's world_reach, then with its picture; part 79's world_place (a ring round the tall box, each lamp got to; not written; no wall near, refused) and world_change with a place (a lamp against the box); part 78's world_test (tests written and run, one failing; a line that can't be read refused) and report (its sections, files, grid and reach pictures; no world refused); part 80's template_list, template_make (the fetch quest made and finished) and two refused; part 84's notes_read and notes_write (a list with a change refused, then written and read back); part 82's talk_write, talk_read (with the character's sheet) and a refused talk_write; part 83's world_layout (dry, a place laid out in a new world with the catalogue's kit, every plot reached; a step it doesn't take and a disc world refused); part 85's world_propose (nothing written), proposal_read, world_change with propose (the proposal replaced), proposal_clear, and a proposal that wouldn't go in refused; part 104's world_interior (dry, made, a second door sent into it, a door there isn't and an into a world that isn't an interior refused, the interior's check); part 124's quest_write and quest_read across three worlds joined by doors (worlds), one with a mistake in one world's part refused with every file as it was, and campaign with no campaign refused; part 102's world_copy (an editable copy of Meridell Village, its file's base 1023 script) and script_info (the chase start's flags, Heermedjet), a copy of a world of the user's and the script of a flat world refused; part 125's game_quests (the summary, side quests only, a side that isn't true or false refused) and template_make with worlds (the errand over part 124's village and farm, finished; a template of pieces over worlds and world with worlds refused); part 126's world_style (Meridell Village measured, then read back, then its picture with its buildings marked), world_dress on the laid-out world (dry, then as a proposal, cleared; nothing written), world_looks with its marked picture, a disc world refused for dressing and a user's world for a style; part 86's quest_map of the three worlds (no problems, its picture as an image), narrowed to a flag one of their events tests and nothing sets (the problem with its operation), the operation made and the map clean, a quest there isn't and campaign with no campaign refused", 0, 0, ['--py', 'mcp'], {'NEOPETS_LEVELS_DIR': os.path.abspath(os.path.join(LEVELS, 'mcp'))}, None),
    ("live link", "part 70: the MCP server and the open game over the live link: off (no game, then the game open with File > AI live link turned off), on (live_state, live_select with frame, live_picture, live_play from a point, live_read of a flag, a value and a quest step, live_stop), a wrong key and no key refused, --level-live (no game, a bad request, a select, a picture to a file), and the game gone", 0, 0, ['--py', 'live'], {'NEOPETS_LEVELS_DIR': os.path.abspath(os.path.join(LEVELS, 'live'))}, None),
    ('brendel rests at his centroid', 'SPEC-0056 TV-0056-R228a', 2600, 1066, ['--start', '-640,660,40'], {'NEOPETS_TRACE_FACING': 'Brendel'}, brendel),
    ('farm road spore monster grows nothing', 'SPEC-0064 Seed spawn step 8', 1500, 934, [], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_PLACE': '30:-1266,977,60'}, count(r'summoned key 619', 0)),
    ('rope gun from the farm plane', 'SPEC-0058 goal 354', 1500, 1217, ['--flag', '6', '--flag', '278', '--start', '5.5,45,-3'], {'NEOPETS_TRACE_PUSH': '5.5,52', 'NEOPETS_TRACE_GOD': '1'}, has(r'Held items at the end: .*\(36, 1\)')),
    ('father repairs the pump after the pliers', 'SPEC-0045 question 29', 1200, 909, ['--flag', '110', '--flag', '114', '--flag', '116', '--flag', '618'], {'NEOPETS_TRACE_FACING': 'Hubert', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_SETFLAG': '500:117'}, has(r'FACING \d+ \S+ \S+ \S+ clip 110')),
    ('a lock chest gives its item', 'R-0234', 200, 947, [], {'NEOPETS_TRACE_CHEST': '60:1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'picked up item 55')),
    ('a sealed chest gives its item', 'R-0234', 200, 947, [], {'NEOPETS_TRACE_CHEST': '60:0', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'picked up map 23')),
    ('no cloud wall before the flags (world 696)', 'SPEC-0042 696 Init; SPEC-0034 section 6', 420, 696, ['--start', '-286.86,670.9,45.2'], {'NEOPETS_TRACE_PLACED': '696:0-16', 'NEOPETS_TRACE_GOD': '1'}, has(r'PLACED tick 400 world 696: 0 active')),
    ('no cloud wall after walking in from 1066', 'SPEC-0042 696 Init; SPEC-0034 section 6', 420, 1066, [], {'NEOPETS_TRACE_PLACED': '696:0-16', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '100:-286.86,670.9,60'}, has(r'PLACED tick 400 world 696: 0 active')),
    ('Heermedjet stays through the chase-start scene, in place and playing his clips: the district zones leave his slot alone until the scene returns it (report 189)', 'SPEC-0045 1023 trigger 17 (the slot-swap thread, question 27); this build holds the borrowed slot', 2700, 1023, ['--start', '-218.7,609.5,21.8'], {'NEOPETS_TRACE_BIND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'Heermedjet \[mode 0 id 4[19] at -6,594\]'), has(r'region 1032 for slot 1 of 1023 on tick 2\d{3}'))),
    ('the chase jingle plays when the chase starts after the Meerca scene, not at its beginning (the user report after 189)', 'SPEC-0045 1023 trigger 17 step 2 (SetGameState(127) after the scene); SPEC-0009 progress-flag stingers', 2700, 1023, ['--start', '-218.7,609.5,21.8'], {'NEOPETS_TRACE_GOD': '1'}, both(has(r'stingers \[18\] on tick 2\d{3}'), lacks(r'stingers \[18\] on tick \d{1,3}\b'))),
    ('catching the thief brings the Old Knight: the zone reload puts region 1040 in place of 1039 (report 192)', 'SPEC-0045 1023 chase thread k = 8 (the zone reload with zone 2)', 300, 1023, ['--flag', '7', '--flag', '127', '--flag', '128', '--flag', '129', '--flag', '130', '--flag', '131', '--flag', '132', '--flag', '133', '--flag', '134', '--flag', '135', '--start', '412,618.7,27.5'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_MOVIES': '0'}, both(has(r'flags on \[136\]'), has(r'region 1040 for slot 0 of 1023 on tick \d+: \["Old Knight"'))),
    ('standing still, Tor plays a long idle after 10 to 12 seconds and then a fidget (the user report: no idle animations)', 'SPEC-0033 Hero idle picker', 1800, 1023, [], {'NEOPETS_TRACE_HEROCLIP': '30', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'HEROCLIP (6[0-9]{2}|7[0-9]{2}) state 1 action 1(5[89]|6[01]) '), has(r'HEROCLIP \d+ state 1 action 1(0[7-9]|1[01]) '))),
    ('a sword swing at a townsfolk character hits nothing (report 198: Shanra took hits and flashed)', 'SPEC-0036 Hittable predicate, test 1 (the townsfolk flag)', 230, 1023, ['--flag', '1', '--flag', '7', '--flag', '16', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '110', '--flag', '111', '--flag', '112', '--flag', '113', '--flag', '114', '--flag', '115', '--flag', '116', '--flag', '117', '--flag', '118', '--flag', '119', '--flag', '120', '--flag', '121', '--flag', '122', '--flag', '123', '--flag', '127', '--flag', '128', '--flag', '129', '--flag', '130', '--flag', '131', '--flag', '132', '--flag', '133', '--flag', '134', '--flag', '135', '--flag', '136', '--flag', '137', '--flag', '380', '--flag', '381', '--flag', '706', '--flag', '707', '--give', '98', '--start', '175.75,374.39'], {'NEOPETS_TRACE_DOWN': '6', 'NEOPETS_TRACE_NOTALK': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_HEROCLIP': '10', 'NEOPETS_TRACE_FACE_NAME': 'Shanra@20', 'NEOPETS_TRACE_ATTACK': '100,130,160,190'}, both(has(r'HEROCLIP \d+ state 13 action 1[0-9] '), lacks(r'hit Shanra'))),
    ('the sword pieces lying in the village carry their item effect (report 200: no sparkles)', 'SPEC-0034 3.15 Item effect mapping, Use in play', 60, 1023, ['--flag', '1', '--flag', '7', '--flag', '16', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '110', '--flag', '111', '--flag', '112', '--flag', '113', '--flag', '114', '--flag', '115', '--flag', '116', '--flag', '117', '--flag', '118', '--flag', '119', '--flag', '120', '--flag', '121', '--flag', '122', '--flag', '123', '--flag', '127', '--flag', '128', '--flag', '129', '--flag', '130', '--flag', '131', '--flag', '132', '--flag', '133', '--flag', '134', '--flag', '135', '--flag', '136', '--flag', '137', '--flag', '380', '--flag', '381', '--flag', '706', '--flag', '707', '--start', '-7.24,537.06'], {'NEOPETS_TRACE_ITEMFX': '1', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'ITEMFX tick \d+: item 41 of pack 1023 slot \d+ effect 792 .* definition found true'), has(r'ITEMFX tick \d+: item 43 of pack 1023 slot \d+ effect 792 '))),
    ('the Meerca resumes his chase along the road', 'SPEC-0045 chase thread, question 27', 1500, 1023, ['--flag', '127', '--flag', '128', '--start', '-5,490,40'], {'NEOPETS_TRACE_FACING': 'Meerouladen', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '500:30,424,40'}, has(r'WALKSTATE 1400 .*mesh Some\(Some\(6\)\)')),
    ('flag poles stop the hero', 'SPEC-0018 Contact pass; R-0238', 200, 696, ['--start', '-535,615,44'], {'NEOPETS_TRACE_PUSH': '-526.6,623', 'NEOPETS_TRACE_GOD': '1'}, clear_of_pole),
    ('the hero walks onto the 1066 bridge', 'R-0237', 300, 1066, ['--flag', '17', '--start', '-652,685,44'], {'NEOPETS_TRACE_PUSH': '-705,745', 'NEOPETS_TRACE_GOD': '1'}, has(r'28\d pos \( -69\d')),
    ('a wild petpet eats and joins', 'SPEC-0047 Acquisition', 500, 1066, ['--start', '-759.5,545.5,40'], {'NEOPETS_TRACE_WILD': '100', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_GIVE': '5:150:5'}, has(r'joins with T')),
    ('Tor stands at his place at the pump', 'SPEC-0045 909 routine 11; R-0239', 300, 909, ['--flag', '1', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '110', '--flag', '111'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GIVE': '5:6:1', 'NEOPETS_TRACE_PLACE': '60:-1949.41,1054.5,48', 'NEOPETS_TRACE_SQUARE': '100,101'}, has(r'28\d pos \(-1949\.\d+\s+45\.\d+\s+1055\.3')),
    ('a chest body survives the hero landing on it', 'SPEC-0048 Lock chests, Set-up', 300, 947, [], {'NEOPETS_TRACE_CHESTDROP': '60:1', 'NEOPETS_TRACE_GOD': '1'}, has(r'CHESTBODY 270: Some\(3\)')),
    ('the cloud wall shows once Act 2 starts', 'SPEC-0034 section 6, R-0235', 120, 696, ['--flag', '220', '--start', '-286.86,670.9,45.2'], {'NEOPETS_TRACE_PLACED': '696:0-16', 'NEOPETS_TRACE_GOD': '1'}, has(r'PLACED tick 100 world 696: 17 active')),
    ('carrying a Miamouse goes where the stick says', 'SPEC-0033 Behavior 18', 700, 1163, ['--flag', '156'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_CATCH': '100', 'NEOPETS_TRACE_SQUARE': '102,103,104,105,106,107,108,109,110,111,112', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PUSH': '-80,70'}, has(r'CATCH 600: hero -(79|80)\.\d,(69|70)\.\d state 57')),
    ('800 basin ladder on object 0 climbs after the finale', 'SPEC-0028 7.2', 320, 800, ['--start', '472.33,2366.11,297', '--flag', '55'], {'NEOPETS_TRACE_TOWARD': '1:469.65,2361.9', 'NEOPETS_TRACE_STICK': '20:1,0', 'NEOPETS_TRACE_CLIMB': '1'}, has(r'300 pos \(\s+4[67]\d\.\d+\s+305\.')),
    ('a ladder mounts from the floor and climbs', 'SPEC-0033 Behavior 13', 220, 1171, ['--start', '-374.98,3.12,-9.79'], {'NEOPETS_TRACE_CLIMB': '1'}, has(r'200 pos \( -375\.\d+\s+0\.\d+.* state 41')),
    ('stairs that rise past a box top are walked, not jumped', 'SPEC-0018 Box push, R-0242; build choice R-0244', 200, 1056, ['--start', '-1,373,29'], {'NEOPETS_TRACE_PUSH': '-8,352', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'200 pos \(\s+-6\.\d+\s+3[23]\.')),
    ('a door into a room puts the camera level behind the hero', 'SPEC-0027 Placement after a load', 400, 1152, ['--start', '79.09,-47,-127.79'], {'NEOPETS_TRACE_EYE': '5', 'NEOPETS_TRACE_PUSH': '79,-70'}, has(r'EYE 15 pack 1152 hero 77\.80.* eye 77\.80,-124\.61,-33\.20 .* polar \[10\.0, 1\.57\d+, 0\.0\]')),
    ('a plain 1098 arrival camera is clipped inside the hall and held there while the hero stands', 'SPEC-0027 Occlusion clip, Eye frozen against a remembered wall; R-0256', 200, 1098, [], {'NEOPETS_TRACE_EYE': '10', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'EYE 0 pack 1098 hero \S+ state \d+ facing 0\.00,1\.00 eye [-\d.]+,-12\d\.\d+,-10[0-3]\.'), has(r'EYE 190 pack 1098 hero \S+ state \d+ facing 0\.00,1\.00 eye [-\d.]+,-12\d\.\d+,-10[0-3]\.'))),
    ('the 956 lift carries the hero from the bottom to the top', 'SPEC-0043 956 Lift, R-0259', 420, 956, ['--flag', '211', '--flag', '208', '--flag', '209', '--flag', '210', '--flag', '623', '--start', '-703.7,-825,8'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'400 pos \(\s+-703\.\d+\s+6[6-9]\.\d+\s+-824\.\d+\) state  1 phase  0 action\s+\d+ gap\s+0\.0')),
    ('a jump after the 956 lift ride comes back down', 'SPEC-0043 956 Lift, R-0259', 560, 956, ['--flag', '211', '--flag', '208', '--flag', '209', '--flag', '210', '--flag', '623', '--start', '-703.7,-825,8'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_CROSS': '450'}, has(r'559 pos \(\s+-703\.\d+\s+6[6-9]\.\d+\s+-824\.\d+\) state  1 ')),
    ('the 1174 stump of fallen tile 43 is caught from a standing jump and climbed', 'SPEC-0044 1174 Climbing the fallen pillar, SPEC-0033 13b, R-0263', 360, 1174, ['--start', '12.4,17.5,-128.1'], {'NEOPETS_DEV_FIRE': '5:43', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_PUSH': '0,17.5', 'NEOPETS_TRACE_CROSS': '255'}, both(has(r'26[3-9] pos \(\s+11\.7\d+\s+-126\.68\d\s+17\.\d+\) state 30'), has(r'35\d pos \(\s+[6-8]\.\d+\s+-12[12]\.\d+\s+1[78]\.\d+\) state  3'))),
    ('1174: the fade pieces of tile 43 start at alpha 246, 67 ticks after the hit', 'SPEC-0044 1174 Tile fade colour call', 120, 1174, [], {'NEOPETS_DEV_FIRE': '5:43', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_OBJCOLOUR': '1'}, both(has(r'object colour 1174:122 = \[128, 128, 128, 246\] on tick 7[0-3]'), has(r'object colour 1174:130 = \[128, 128, 128, 229\]'))),
    ('1174: the broken barrier fades from 1.5 s to 2.5 s after the second hit', 'SPEC-0044 1174 Two-hit object', 300, 1174, [], {'NEOPETS_DEV_FIRE': '5:5;80:5', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_OBJCOLOUR': '1'}, both(has(r'object colour 1174:15 = \[128, 128, 128, 127\]'), has(r'object colour 1174:16 = \[128, 128, 128, 25\]'))),
    ('all three 1174 sisters follow into section 1 after its checkpoint', 'SPEC-0011 Movement goals, R-0262', 1660, 1174, ['--start', '0,40,-127'], {'NEOPETS_TRACE_SISTERS': '1', 'NEOPETS_TRACE_PUSH': '0,75', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1'}, sisters_follow),
    ('leaving 1156 lands at 1098 locator 3 and stays out while standing in the door zone', 'SPEC-0006 Doors, R-0257', 700, 1098, ['--start', '88.1,-61,-121'], {'NEOPETS_TRACE_PUSH': '88,-75', 'NEOPETS_TRACE_PUSH_PACK': '1098', 'NEOPETS_TRACE_TOWARD': '250:89,-60', 'NEOPETS_TRACE_STICK': '250:-;330:0,0'}, one_return_to_1098),
    ('arriving in 1098 by the 1152 door puts the eye in front of the hero', 'SPEC-0027 Arrival through a scripted door, R-0243', 300, 1152, ['--start', '79.09,-47,-127.79'], {'NEOPETS_TRACE_EYE': '10', 'NEOPETS_TRACE_PUSH': '79,-140'}, has(r'EYE \d+ pack 1098 hero \S+ state \d+ facing 0\.00,-1\.00 eye [\d.]+,-12[345]\.\d+,-6[1-7]\.')),
    ('a closed lever gate stops the hero', 'SPEC-0028 Character versus moving placed objects; SPEC-0042 1171', 200, 1171, ['--start', '9.6,34,-0.61'], {'NEOPETS_TRACE_PUSH': '9.6,60', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'200 pos \(\s+[\d.]+\s+-0\.\d+\s+42\.\d')),
    ('the lever opens the gate', 'SPEC-0042 1171 lever L5', 500, 1171, ['--start', '16,58,-1'], {'NEOPETS_TRACE_SQUARE': '2,4,6,8,10,12', 'NEOPETS_TRACE_PUSH': '9.6,30', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'500 pos \(\s+[\d.]+\s+-0\.\d+\s+(29|30|31)\.')),
    ('the 800 Chieftain walks off the rim into the basin after stage B', 'SPEC-0014 phase 1, SPEC-0041 800 stage B, R-0253', 700, 800, ['--start', '480,2380,297'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_DEV_WORD': '5:1:1', 'NEOPETS_DEV_KILL_ENTITY': '10:10,11', 'NEOPETS_TRACE_CHARS': '60'}, has(r'Ixi Chieftan \[class 11 hp 300/300 ixi \w+(\([^)]*\))? at \d\d\d,29[5-7]\.\d,')),
    ('a 1091 wall button moves the pillars to the stage 1 layout', 'SPEC-0044 1091 Stage puzzle, R-0269', 420, 1091, [], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_DEV_FIRE': '60:68:1', 'NEOPETS_TRACE_WORDS': '1091:100,101,110'}, has(r'WORDS tick 360 pack 1091: \[1, 0, 8333\]')),
    ('a pack 816 breakable blast breaks its neighbour 5.2 away on the 10th tick', 'SPEC-0048 Break routes, blast chain', 60, 816, [], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_SMASH': '20:0', 'NEOPETS_TRACE_BREAK': '1'}, has(r'breakable 1 of 816 broken at .* on tick 30 ')),
    ('the shell petpet hides when hit and launches a hero jumping at it', 'SPEC-0047 Class 20 State 1, SPEC-0040 the character push rule, R-0245', 540, 1056, ['--give', '99', '--start', '73.5,709,23'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_FACE': '2:76,709;90:76,709;159:76,709', 'NEOPETS_TRACE_ATTACK': '100,101', 'NEOPETS_TRACE_PUSH': '76,709', 'NEOPETS_TRACE_CROSS': '162,215,268,321,374,427,480'}, has(r'class 20 creature \d+ launched the hero')),
    ('the shield lesson launcher fires at the hero (its first shot after the line-3 box, which now opens at once: story goal 60)', 'SPEC-0044 1056 shield lesson; SPEC-0006 Locator lookup', 200, 1056, ['--give', '106', '--give', '99', '--start', '-20.5,423.9,19.5', '--flag', '22', '--flag', '23', '--flag', '24', '--flag', '26', '--flag', '180', '--flag', '185', '--flag', '187', '--flag', '188'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_MOTE_AT': '50:1:160', 'NEOPETS_TRACE_WORDS': '1056:12', 'NEOPETS_TRACE_WORDS_EVERY': '1'}, has(r'WORDS tick 15\d pack 1056: \[1\] shots 1 at \[\[-')),
    ('a fire shield reflects the lesson fireball and ends the lesson', 'SPEC-0029 Behavior 9 rule 2; SPEC-0044 1056 shield lesson; build choice R-0246', 400, 1056, ['--give', '106', '--give', '99', '--start', '-20.5,423.9,19.5', '--flag', '22', '--flag', '23', '--flag', '24', '--flag', '26', '--flag', '180', '--flag', '185', '--flag', '187', '--flag', '188'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_MOTE_AT': '50:1:160', 'NEOPETS_TRACE_FACE': '160:-54,421.5', 'NEOPETS_TRACE_GUARD': '162'}, has(r'flags on \[190')),
    ('the hero rides the 822 moving platform', 'SPEC-0018 riding (ground attach carry)', 400, 822, ['--flag', '621', '--start', '-206.7,2340.5,226'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '20:-207,2340,0,232'}, has(r'400 pos \(\s+-2\d\d\.\d+\s+2[23]\d\.\d+\s+\d+\.\d+\) state  1')),
    ('a named save state saves and loads the hero back', 'this build (save states)', 260, 800, ['--start', '480,2380,297', '--flag', '55'], {'NEOPETS_STATES_DIR': 'target/states-scenario', 'NEOPETS_TRACE_STATE': 'save:test@60'}, has(r'save state on tick 60: ready true Ok\("s\d+(-\d+)?"\) at \[489\.07')),
    ('L2 held while the hero walks keeps him facing ahead and he side-steps (the report on LT)', 'SPEC-0033 Behavior 1A the L2 route, Behavior 4', 200, 800, ['--start', '480,2380,297', '--flag', '55'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_L2': '120', 'NEOPETS_TRACE_STICK': '30:1,0;130:0,1'}, both(has(r' 119 pos .* state  3 .*action   3 '), both(has(r' 121 pos .* state 32 .*action   3 '), has(r' 140 pos .* state 32 .*action 152 ')))),
    ('a save state goes on a memory card for an emulator', 'this build (test tool); SPEC-0025 card files, World keys', 260, 800, ['--start', '480,2380,297', '--flag', '55'], {'NEOPETS_STATES_DIR': 'target/states-scenario', 'NEOPETS_CARD_FILE': 'target/states-scenario/card.ps2', 'NEOPETS_TRACE_STATE': 'card:test@60'}, both(has(r'state on a card on tick 60: Ok'), on_card('target/states-scenario/card.ps2', (489.07, 296.27, 2382.05)))),
    ('a save state goes on save 3 of the card and leaves save 1 as it was', 'this build (test tool)', 260, 800, ['--start', '480,2380,297', '--flag', '55'], {'NEOPETS_STATES_DIR': 'target/states-scenario', 'NEOPETS_CARD_FILE': 'target/states-scenario/card.ps2', 'NEOPETS_TRACE_STATE': 'card:test@60,card:test>3@240'}, both(on_card('target/states-scenario/card.ps2', (489.07, 296.27, 2382.05)), both(has(r'state on a card on tick 240: Ok'), lambda out: on_card('target/states-scenario/card.ps2', tuple(map(float, re.search(r'on tick 240: Ok.*? at \[(-?[\d.]+), (-?[\d.]+), (-?[\d.]+)\]', out).groups())), 3)(out)))),
    ('a save state made indoors goes on the card at the place outside', 'this build (test tool); SPEC-0025 key C is not read', 400, 722, ['--start', '2624.8,-1015.3'], {'NEOPETS_TRACE_SQUARE': '20', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_STATES_DIR': 'target/states-scenario', 'NEOPETS_CARD_FILE': 'target/states-scenario/card2.ps2', 'NEOPETS_TRACE_STATE': 'card:test@390'}, both(has(r'state on a card on tick 390: Ok\(.*world 752 .*outside Some'), on_card('target/states-scenario/card2.ps2', (2624.8, 114.53, -1015.3)))),
    ('sound records match the spec', 'SPEC-0031 types 4 and 5', 1, 909, [], {'NEOPETS_TRACE_CUE_RECORDS': '1'}, has(r'CUE RECORDS type 4 81, type 5 24')),
    # Co-op (docs/MULTIPLAYER.md; this build's feature, not the original's).
    ('co-op: player 2 goes down and is revived beside player 1', 'this build (co-op rules)', 160, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_HP': '0', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'COOP 30 p2 .* down Some'), has(r'COOP 150 p2 .* hp [1-9]\d* down None'))),
    ('co-op: player 2 drinks from its own quick panel', 'this build (co-op panels)', 200, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_HP': '40', 'NEOPETS_COOP_DRINK': '1', 'NEOPETS_TRACE_GIVE': '2:140:1,2:141:1,2:142:1,2:143:1,2:144:1,2:145:1,2:146:1,2:147:1,2:148:1,2:149:1,2:150:1,2:151:1,2:152:1,2:153:1,2:154:1,2:155:1,2:156:1,2:157:1,2:158:1,2:159:1'}, has(r'used item 150 on tick \d+: hp 80')),
    ('co-op: player 2 takes both players into the barn and out', 'this build (co-op doors)', 330, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_DOOR': '0@60;0@250', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'COOP 70 door: world 909 .*Some\(13\)'), both(has(r'COOP 2[0-4]0 door: world 951'), has(r'COOP (2[6-9]|3[0-2])0 door: world 909')))),
    ('co-op: player 2 moves talk boxes on', 'this build (co-op talk boxes)', 60, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_BOX': '1', 'NEOPETS_TRACE_COOPBOX': '1'}, has(r'COOPBOX tick \d+: .*dialogue false')),
    ('co-op: player 2 mounts the 1171 ladder and climbs', 'this build (co-op climbing; SPEC-0033 Behavior 13)', 200, 1171, ['--start', '-370,3.12,-9.79'], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_CLIMB': '1', 'NEOPETS_COOP_AT': '-374.98,3.12,-9.79@100', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'COOP 110 p2 at .* state 41 ladder true'), has(r'COOP 180 p2 at \(-374\.98, -[0-7]\.\d+, 3\.12\) state 41'))),
    ('co-op: a story switch changes player 1 only (player 2 stays Tor)', 'this build (co-op hero switch: every player switches on its own; SPEC-0053 3.2)', 200, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_SWITCH': '100'}, has(r'COOP 180 heroes: player 1 hero 1, player 2 hero Some\(0\) hp Some\(\(150, 150\)\)')),
    ('co-op: player 2 opens a lock chest (player 1 brought over for the scene)', 'this build (co-op Square uses; SPEC-0048 Lock chests)', 300, 947, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_CHEST': '1@60', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'picked up item 55')),
    ('co-op: player 2 pulls the 1171 lever and the gate opens', 'this build (co-op Square uses; SPEC-0042 1171 lever L5)', 500, 1171, ['--start', '9.6,34,-0.61'], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_AT': '16,58,-1@20', 'NEOPETS_COOP_SQUARE': '40', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_PUSH': '9.6,30'}, has(r'500 pos \(\s+[\d.]+\s+-0\.\d+\s+(29|30|31)\.')),
    ("co-op: player 2's item screen heals player 2, not player 1", 'this build (co-op item screen)', 120, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_HP': '40', 'NEOPETS_TRACE_HP': '60', 'NEOPETS_COOP_MENUUSE': '100:146', 'NEOPETS_TRACE_GIVE': '2:146:1'}, has(r'COOPMENU 100: .* p1 hp 60 p2 hp Some\(140\)')),
    ("co-op: player 2's fire shield reflects the lesson fireball and ends the lesson", 'this build (co-op guard; SPEC-0029 Behavior 9 rule 2; SPEC-0044 1056 shield lesson)', 400, 1056, ['--give', '106', '--give', '99', '--start', '-12,423.9,19.5', '--flag', '22', '--flag', '23', '--flag', '24', '--flag', '26', '--flag', '180', '--flag', '185', '--flag', '187', '--flag', '188'], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_TOR': '1', 'NEOPETS_COOP_GUARD': '1', 'NEOPETS_COOP_AT': '-20.5,423.9,19.5@161', 'NEOPETS_TRACE_COOPSHOT': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_MOTE_AT': '50:1:160', 'NEOPETS_TRACE_FACE': '160:-54,421.5'}, both(has(r'player 2 reflected a shot'), has(r'flags on \[190'))),
    ('co-op: player 2 on the 864 lava comes back beside player 1', 'this build (co-op deadly ground; SPEC-0055 8A)', 100, 864, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_DEADLY': '60', 'NEOPETS_TRACE_PLACE': '30:-640,1940,60', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'player 2 fell onto deadly ground on tick 6\d: back beside player 1, hp 145')),
    ('co-op: player 2 comes beside player 1 when the lever scene ends', 'this build (co-op scenes); SPEC-0042 1171 Lever handlers (the lever and gate clips waited)', 400, 1171, ['--start', '16,56,-1'], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_AT': '16,78,-1@80', 'NEOPETS_TRACE_SQUARE': '40,41', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'COOP 200 p2 at \(16\.00, -0\.86, 78\.00\)'), has(r'COOP 400 p2 at \(1\d\.\d+, -0\.\d+, (5\d|6[0-4])\.'))),
    ('co-op: player 2 grabs the 1394 cube and pushes it', 'this build (co-op Square rows; SPEC-0033 Behavior 4A.2)', 180, 1394, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_CLIMB': '1', 'NEOPETS_COOP_AT': '-86.9,-1220.5,-2.8@20', 'NEOPETS_COOP_SQUARE': '40', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'COOP 40 square: p2 caption Some\(Some\(10\)\)'), has(r'COOP 180 p2 at \(-9[1-4]\.\d+, -2\.8\d, -1220\.\d+\) state 18'))),
    ('co-op: player 2 jumps off the 1171 ladder with Square, and with the stick still held catches it again', 'this build (co-op Square rows; SPEC-0022 the ladder row)', 180, 1171, ['--start', '-370,3.12,-9.79'], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_CLIMB': '104', 'NEOPETS_COOP_AT': '-374.98,3.12,-9.79@100', 'NEOPETS_COOP_SQUARE': '106', 'NEOPETS_TRACE_STAND': '1'}, both(has(r'COOP 140 p2 at .* state 10 ladder false'), has(r'COOP 180 p2 at .* state 41 ladder true'))),
    ('co-op: player 2 rides the 822 moving platform beside player 1', 'this build (co-op riding; SPEC-0018 riding)', 400, 822, ['--flag', '621', '--start', '-206.7,2340.5,226'], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '20:-207,2340,0,232', 'NEOPETS_COOP_AT': '-204,2340,232@22'}, has(r'COOP 400 p2 at \(-20\d\.\d+, 22[2-4]\.\d+, 234\d\.\d+\) state 1')),
    ('co-op: with player 2 down, player 1 falling ends the game', 'this build (co-op rules)', 300, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_HP': '0', 'NEOPETS_COOP_HURT1': '60', 'NEOPETS_TRACE_STAND': '1'}, has(r'COOP 300 downs: p1 None state 16 .* page Some')),
    ('co-op: with Stay together off player 2 walks more than 60 units away', 'this build (co-op Stay together option)', 1500, 934, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_APART': '1', 'NEOPETS_COOP_CLIMB': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'COOP 1500 p2 \(-1(1[7-9]|2\d)\d\.\d')),
    ('co-op: player 2 stepping into the next area comes back beside player 1 (report 142)', 'this build (co-op rules; user report 142)', 60, 1066, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_APART': '1', 'NEOPETS_COOP_AT': '-286.86,670.9,50@30', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'COOP 50 p2 at \(-74\d\.\d+, 4\d\.\d+, 83\d\.\d+\)')),
    ('co-op: a second Tor guards with a shield', 'this build (co-op guard)', 100, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_TOR': '1', 'NEOPETS_COOP_GUARD': '1', 'NEOPETS_TRACE_GIVE': '2:106:1'}, has(r'COOP 90 p2 .* state 20 clip 63')),
    ('a Bogshot house floor plays wooden footsteps, not metal grate (report 156)', 'SPEC-0031 Footsteps (the surface word at +0x40)', 120, 745, ['--start', '-0.5,-2.4'], {'NEOPETS_TRACE_PUSH': '3,7', 'NEOPETS_TRACE_NOAUTO': '1'}, both(has(r'"347:25 at'), lacks(r'"347:24 at'))),
    ('the wooden stepping platforms on the way to the 735 serpent arena are drawn (report 158)', 'SPEC-0044 735 Init (objects 50 to 54 and 12 on); SPEC-0016 Arena build guide, Approach', 6, 735, ['--start', '3679.9,-669.2,114'], {'NEOPETS_TRACE_OBJS': '5,50-54', 'NEOPETS_TRACE_NOAUTO': '1'}, both(has(r'obj 50: drawn at Some'), has(r'obj 54: drawn at Some'))),
    ('house 752 in pack 722 can be entered, not left at once (report 163)', 'SPEC-0006 Make current step 11: every make-current clears the door-confirm flag (R-0287)', 400, 722, ['--start', '2624.8,-1015.3'], {'NEOPETS_TRACE_SQUARE': '20', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1'}, both(has(r'entered interior 752'), lacks(r'left the interior'))),
    ('the hero stands on the hidden shell petpet and is thrown up when it pops out (report 164)', 'SPEC-0047 Class 20 Shell shapes (the floor face 1.5 above it) and the launch; R-0288', 560, 1056, ['--give', '99', '--start', '73.5,709,23'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_FACE': '2:76,709;90:76,709;159:76,709', 'NEOPETS_TRACE_STICK': '2:1,0;80:0,0', 'NEOPETS_TRACE_ATTACK': '100,101', 'NEOPETS_TRACE_PLACE': '240:76,709,0,26'}, both(has(r'  320 pos \(\s+76\.000\s+24\.4\d+\s+709\.000\) state  1'), has(r'pos \(\s+76\.000\s+3[3-9]\.\d+\s+709\.000\) state  7'))),
    ('walking forward on the 1066 bridge keeps the camera behind the hero, never flipped in front (report 168)', 'SPEC-0027 Recentre pass, the two blocked tests (the line test is the segment query alone)', 320, 1066, ['--start', '-700.6,755.8,50', '--look', '-690,748'], {'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_EYE': '1', 'NEOPETS_TRACE_STICK': '120:0.7,0;128:0,0;170:0.7,0;178:0,0;220:0.7,0;228:0,0;270:0.7,0;278:0,0'}, both(has(r'EYE 61 .* recentre \(2, 0\)'), lacks(r'recentre \(\d, 1\)'))),
    ('Hubert faces the pump while he repairs it, wherever Tor stood to hand over the pliers (report 169)', 'SPEC-0045 question 29, flag-117 scene A; build choice R-0291 (the walk to locator 16 orients)', 900, 909, ['--flag', '110', '--flag', '114', '--give', '34'], {'NEOPETS_TRACE_FACING': 'Hubert', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_PLACE': '320:-1953.6,1068.0,50', 'NEOPETS_TRACE_FACE': '321:-1953.75,1064.13', 'NEOPETS_TRACE_SQUARE': '340,370,400,430,460,490,520,550'}, has(r'FACING 620 \S+ \S+ -?1?\d\.\d clip 110 ')),
    ('the sword pickup pose plays through, not restarted by the box (report 170)', 'SPEC-0040 Behavior 22 (the consumer runs only in the talking state); SPEC-0021 Item showcase', 300, 951, ['--flag', '1', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '110', '--flag', '111', '--flag', '112', '--flag', '113', '--flag', '114', '--flag', '115', '--flag', '116', '--flag', '117', '--flag', '118', '--flag', '119', '--flag', '120', '--flag', '706', '--flag', '707', '--give', '15', '--start', '-14.97,-20.5'], {'NEOPETS_TRACE_HEROCLIP': '10', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_FACE': '2:-15,-24.8', 'NEOPETS_TRACE_SQUARE': '30'}, has(r'HEROCLIP 250 state 51 action 164 progress 0\.[3-9]')),
    ('the new sword is in the hand of Tor through its showcase and after it, not on his back (report 179)', 'SPEC-0021 Full-showcase task; SPEC-0040 Behavior 29 (a talk clears the flags, the showcase box does not)', 300, 951, ['--flag', '1', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '110', '--flag', '111', '--flag', '112', '--flag', '113', '--flag', '114', '--flag', '115', '--flag', '116', '--flag', '117', '--flag', '118', '--flag', '119', '--flag', '120', '--flag', '706', '--flag', '707', '--give', '15', '--start', '-14.97,-20.5'], {'NEOPETS_TRACE_HEROCLIP': '10', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_FACE': '2:-15,-24.8', 'NEOPETS_TRACE_SQUARE': '30'}, both(has(r'HEROCLIP 250 state 51 action 164 progress \S+ drawn true'), has(r'HEROCLIP 290 state 1 action \d+ progress \S+ drawn true'))),
    ('a flying Crokabek keeps one wing voice while it moves (report 171)', 'SPEC-0031 Cue playback rule 6 (the same-voice test), Keep-alive animation cue', 1501, 1066, ['--flag', '1', '--flag', '16', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '110', '--flag', '111', '--flag', '112', '--flag', '113', '--flag', '114', '--flag', '115', '--flag', '116', '--flag', '117', '--flag', '118', '--flag', '119', '--flag', '120', '--flag', '121', '--flag', '122', '--flag', '123', '--flag', '706', '--flag', '707', '--start', '-757.6,808.6'], {'NEOPETS_TRACE_CREATURE_SOUNDS': '2', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'CREATURE VOICES tick 1500: \d+ playing, [1-9]?\d started')),
    ('turning the camera on the 1066 bridge, it is not put back behind the hero meanwhile (Camera turning: Free)', 'this build (Camera turning option); SPEC-0027 Walls and the stuck timers', 400, 1066, ['--start', '-700.6,755.8,50'], {'NEOPETS_TRACE_EYE': '1', 'NEOPETS_TRACE_CAMSTICK': '10:255,128', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, lacks(r'EYE [1-3]\d\d .* recentre \([12],')),
    ('no golden haze in the Meridell houses 1148 and 1136 (reports 173 and 174)', 'SPEC-0046 step 10 (the atmosphere overlay); report 134 choice widened to every ungated gold', 130, 1148, [], {'NEOPETS_TRACE_ATMOS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'ATMOS out tick 120: .*b: \[255\.0, 204\.0, 0\.0, 6\.0\].* overlay false')),
    ('the Switch hero key switches heroes on its own, without guard and run', 'this build (Switch hero input); SPEC-0053 3.8 c', 200, 696, ['--flag', '220'], {'NEOPETS_TRACE_SWITCHKEY': '60', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'switch to hero 1 accepted on tick 60')),
    ('an aimed shot of Roberta goes to the ground where the reticle is, not to a far point under it', 'this build (aimed shots meet the view line first hit); SPEC-0036 Right-stick aim mode', 340, 696, ['--flag', '220', '--give', '111'], {'NEOPETS_TRACE_SWITCHKEY': '60', 'NEOPETS_TRACE_MOUSE': '230:0,0.05;240:0,0.5', 'NEOPETS_TRACE_AIM': '99999', 'NEOPETS_TRACE_ATTACK': '300', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'aimed shot tick \d+: from .* to \[-308\.[0-9]+, 4[56]\.[0-9]+, 72[6-9]\.')),
    ('the mouse moved up starts the aim of Roberta, her reticle comes up', 'SPEC-0036 Right-stick aim mode; this build mouse look', 260, 696, ['--flag', '220'], {'NEOPETS_TRACE_SWITCHKEY': '60', 'NEOPETS_TRACE_MOUSE': '230:0,0.05', 'NEOPETS_TRACE_AIM': '99999', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'aim view tick 23\d: mode 0 -> 1')),
    ('co-op: with Players bump on, player 2 put on player 1 is moved off it (report 175)', 'this build (co-op Players bump option)', 121, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_BUMP': '1', 'NEOPETS_COOP_AT': '-1852.8,1137.46,40.5@30', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, players_apart(120, 2.3)),
    ('co-op: with Players bump on, player 2 walking into a standing player 1 is stopped and player 1 does not move (report 175)', 'this build (co-op Players bump option; the user: the other player is not pushed)', 61, 909, [], {'NEOPETS_COOP': '1', 'NEOPETS_COOP_BUMP': '1', 'NEOPETS_COOP_AT': '-1852.8,1143.46,40.5@30', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(players_apart(60, 2.3), has(r'COOP 60 p2 \(.*\| p1 \(-1852\.8, 40\.5, 1137\.5\)'))),
    ('a camera turned on the 909 lookout goes through its posts at full distance, never stuck (report 172)', 'this build (Camera turning option, Free: through walls); SPEC-0027 Walls and the stuck timers', 300, 909, ['--flag', '107', '--start', '-1928.2,1050.52,61.65', '--look', '-1926,1041'], {'NEOPETS_TRACE_EYE': '1', 'NEOPETS_TRACE_CAMSTICK': '60:255,128', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, has(r'EYE 200 .* polar \[9\.[5-9]\d*, .* recentre \(0, 0\)')),
    ('Square pressed again during the fade of the 1335 bed starts no second rest scene, and the rest completes (story goal 129)', 'SPEC-0030 section 3 (a trigger callback starts only when its thread handle is empty); SPEC-0043 1335 Rest scene detail', 300, 1335, ['--flag', '235', '--start', '-208.5,-170.9,15.3'], {'NEOPETS_TRACE_SQUARE': '60,75,90,105', 'NEOPETS_TRACE_NOAUTO': '1'}, has(r'flags on \[92, 236\]')),
    ("bug report 434: with no sword, Circle held in a jump starts no plunge and leaves the weapon put away",
     "SPEC-0033 Behavior 1A, Attack press without a weapon (R-0132): the weapon test guards every air attack", 260, 934, [],
     {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_CROSS': '100', 'NEOPETS_TRACE_CIRCLE_HOLD': '95-180'},
     both(has(r'weapon None, .*weapon drawn false'), lacks(r'(?m)^ *1[0-9][0-9] pos .* phase  8 '))),
    ("bug report 434, the other way: with the sword, Circle held in a jump plunges and draws it",
     "SPEC-0033 Behavior 50 Air attacks, Tor's plunge (states 7 to 11)", 260, 934, ['--give', '98'],
     {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_CROSS': '100', 'NEOPETS_TRACE_CIRCLE_HOLD': '95-180'},
     both(has(r'(?m)^ *1[0-9][0-9] pos .* phase  8 '), has(r'weapon drawn true'))),
    ('the speedrun timer splits a quest when its last stage flag is set', 'this build' + "'" + 's own speedrun timer (not in the original game)', 200, 909, [], {'NEOPETS_TRACE_SPEEDRUN': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_SETFLAG': '60:108,90:109,120:110'}, both(has(r'SPEEDRUN tick 121: split "Herding Whinnies" at 0:02\.01'), count(r'split "Herding Whinnies"', 1))),
    ('the speedrun timer splits the Black Knight when his six weak points are gone (his health stays)', 'this build' + "'" + 's own speedrun timer (not in the original game)', 300, 989, ['--flag', '249', '--flag', '250', '--flag', '68', '--flag', '251', '--flag', '296', '--flag', '297'], {'NEOPETS_TRACE_SPEEDRUN': '1', 'NEOPETS_BOSS_DEFEAT': '120', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'SPEEDRUN tick 121: split "Black Knight"'), count(r'split "Black Knight"', 1))),
    ('the zipline post legs, which lean, block the hero (reports 203 and 204: he walked through the post)', 'SPEC-0018 Cylinders (kind 3) against the hero, Finite cylinder tests (general branch; the push is this build choice)', 80, 1066, ['--start', '-646.5,752.0'], {'NEOPETS_TRACE_PUSH': '-630,752.0', 'NEOPETS_TRACE_GOD': '1'}, lacks(r'pos \( *-64[12]\.\d+ +\d+\.\d+ +75[12]\.')),
    ('the tavern bar counter blocks the hero from the room side (report 207)', 'SPEC-0018 Character frame test, the two-sided mode (type 6); G-001', 120, 1150, ['--start', '-1.5,7.0'], {'NEOPETS_TRACE_PUSH': '5.7,-0.4', 'NEOPETS_TRACE_GOD': '1'}, has(r'(?m)^ +120 pos \( +-?0\.\d+ ')),
    ('the tavern booth wall keeps the hero out of the gap behind it (reports 208 and 209: stuck forever)', 'SPEC-0018 Character frame test, the two-sided mode (type 6); G-001', 150, 1150, ['--start', '-16,9'], {'NEOPETS_TRACE_PUSH': '-22.5,10.5', 'NEOPETS_TRACE_GOD': '1'}, has(r'(?m)^ +150 pos \( +-19\.\d+ ')),
    ('the smith stands up again after the sword trade talk (report 210)', 'this build choice (R-0295); SPEC-0040 Behavior 22, SPEC-0056 Greeting', 900, 1133, ['--flag', '138', '--give', '40', '--give', '41', '--give', '42', '--give', '43', '--start', '1.33,-9.38'], {'NEOPETS_TRACE_FACING': 'Rognus', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOTALK': '1', 'NEOPETS_TRACE_SQUARE': '60'}, both(has(r'FACING \d+ \S+ \S+ \S+ clip 66 '), has(r'FACING 89\d \S+ \S+ \S+ clip 0 '))),
    ('the Cogham villagers run round their tree with an Ixi Spearman behind them (reports 220 and 221)', 'SPEC-0056 Walk speed and movement type; SPEC-0045 842 slot thread (movement type 2); SPEC-0029 2b step 1', 1501, 842, ['--flag', '53', '--flag', '197', '--start', '171,1430'], {'NEOPETS_TRACE_PATROL': '30', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1'}, rose_runs),
    ('the scene after the Cogham raid plays its animations and lines, sets 54 and 198 and puts the fires out (reports 222 and 223)', 'SPEC-0045 842 AI-kill thread, stage props', 1101, 842, ['--flag', '53', '--flag', '197'], {'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACED': '842:6-54', 'NEOPETS_DEV_KILL_ENTITY': '100:0,1,2,4,6,8,9'}, both(both(has(r'PLACED tick 900 world 842: 49 active'), has(r'PLACED tick 1000 world 842: 0 active')), both(has(r'action 73\) on Ixi Spearman'), has(r'flags on \[54, 198\]')))),
    ('the opening scene of the Cogham raid shows the fires its own camera looks at (reports 225 and 226)', 'SPEC-0034 3.16 and section 6; SPEC-0060 Behavior 4; SPEC-0045 842 trigger 1', 1001, 842, ['--flag', '33', '--start', '171,1430'], {'NEOPETS_DEV_FIRE': '60:1:1', 'NEOPETS_TRACE_PLACED': '842:6-54', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(both(has(r'PLACED tick 300 world 842: 49 active, 14 of 14 '), has(r'PLACED tick 800 world 842: 49 active, 23 of 23 ')), has(r'PLACED tick 1000 world 842: 49 active, 22 of 25 .*cull Some\(10000\.0\)'))),
    ('the raiders of Cogham come in by the hero, six at a time, and Giovanni starts at his own place (report 227)', 'SPEC-0006 Character activation, Per tick, streaming block; SPEC-0045 842 slot thread (keep true)', 60, 842, ['--flag', '53', '--flag', '197', '--start', '171,1430'], {'NEOPETS_TRACE_BIND': '1', 'NEOPETS_TRACE_PLACE': '20:110,1660,140', **STILL}, both(both(count(r'stream 842 slot 0 tick 1: ', 6), count(r'stream 842 slot 0 tick \d+: Giovanni', 1)), has(r'stream 842 slot 0 tick 21: Giovanni the Explorer \(entity Some\(7\)\) at \(82\.9, 1645\.5\), 6 bound of 14'))),
    ('Rose runs with her Ixi Spearman in at the same time when Cogham is walked into from the road (report 228)', 'SPEC-0045 842 slot thread (movement type 2); this build choice R-0303 (the first fill)', 1101, 851, ['--flag', '33', '--start', '250,1257'], {'NEOPETS_TRACE_BIND': '1', 'NEOPETS_TRACE_PATROL': '30', 'NEOPETS_TRACE_PLACE': '60:197,1277,120;160:174,1300,120;400:174,1349,120;700:186,1395,120', **STILL}, both(rose_runs, has(r'stream 842 slot 0 tick (\d+): Ixi Spearman \(entity Some\(4\)\)[^\n]*\n[^\n]*stream 842 slot 0 tick \1: Rose '))),
    ('Rose still runs when the hero comes back from the far side of Cogham', 'this build choice R-0303 (the movement type kept over a release)', 901, 842, ['--flag', '53', '--flag', '197', '--start', '171,1430'], {'NEOPETS_TRACE_BIND': '1', 'NEOPETS_TRACE_PATROL': '30', 'NEOPETS_TRACE_PLACE': '60:60,1740,140;160:171,1430,140', **STILL}, both(count(r'stream 842 slot 0 tick \d+: Rose ', 2), rose_runs)),
    ('Rose runs round her tree with no detours (report 230)', 'SPEC-0018 Incremental locate (probe form); SPEC-0029 2a step 4; this build choice R-0304', 3000, 842, ['--flag', '53', '--flag', '197', '--start', '171,1430'], {'NEOPETS_TRACE_PATROL': '10', **STILL}, rose_laps),
    ('the Ixi march goes quiet on Quit and on loading another save (reports 229 and 231)', 'this build choice: a new game cuts off what the old one left playing', 900, 842, ['--flag', '53', '--flag', '197', '--start', '171,1430'], {'NEOPETS_TRACE_VOICES': '1', 'NEOPETS_TRACE_QUIT': '400', **STILL}, quiet_after_quit),
    ('the meadow of 717 and the ledge of 1130 are solid ground, the path strips of 934 are layers (report 233)', 'SPEC-0003 TEST', 1, 717, [], {'NEOPETS_TRACE_CORES': '717,934,1130'}, both(both(has(r'CORE 717 part 0: .* [1-9]\d* ground at'), has(r'CORE 1130 part 30: .* [1-9]\d* ground at')), both(has(r'CORE 934 part 440: .* 0 ground'), has(r'CORE 934 part 437: .* 0 ground')))),
    ('the Cogham mayor takes the eye patch: the whole scene plays and ends', 'SPEC-0045 842 trigger 2, first scene; R-0255 (the Red Negg)', 1900, 842, ['--flag', '53', '--flag', '54', '--flag', '55', '--flag', '199', '--give', '9', '--start', '190,1690'], {'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'stat-up item 174'), has(r'flags on \[56, 198, 201\] off \[\] on tick 1\d\d\d'))),
    ('the Cogham thanks scene shows the villagers it moves and gives the cloak', 'SPEC-0045 842 trigger 2, second scene; this build choice R-0297 (set 5)', 1900, 842, ['--flag', '53', '--flag', '54', '--flag', '55', '--flag', '56', '--flag', '57', '--flag', '58', '--flag', '199', '--flag', '286', '--start', '190,1690'], {'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, both(both(has(r'region 848 for slot 0'), has(r'entity walks \[(?=[^]]*35)(?=[^]]*36)(?=[^]]*37)(?=[^]]*38)(?=[^]]*39)[^]]*40')), both(has(r'Held items at the end: \[\(126, 1\)\]'), has(r'flags on \[59\] off \[\] on tick 1\d\d\d')))),
    scene('the 1397 statue puzzle: four levers, the lift and flag 700', 'SPEC-0041 1397', 3400, 1397, '441,-37,-2', (), {'TRACE_SQUARE': '30,270,510,780,1020,1290,1560', 'TRACE_PLACE': '750:590,-37,-2;1260:589,37,-2;1530:620,0,0'}, 'c7', 'c7', 'c8', 'f700'),
    scene('a 1397 statue lever: the hero at it, its camera and control back', 'SPEC-0041 1397', 700, 1397, '441,37,-2', (), {'TRACE_SQUARE': '30,60'}, 'm81', 'c7'),
    scene('the 1394 opening: cameras 9, 10 and 12, lines 2 to 5, both heroes', 'SPEC-0041 1394 S4 to S6, the intro', 1400, 1394, ' -44,-1190,20', (), {}, 'b', 'c9', 'c10', 'l2', 'l3', 'c12', 'l4', 'l5', 'm0'),
    scene('the 1394 respawn fades and puts the hero back', 'SPEC-0041 1394 S11', 400, 1394, ' -43,-1673,7', (), {}, 'b', 'm9'),
    scene('the 1398 trap: its camera, then control back, then the stage 4 pass', 'SPEC-0041 1398', 440, 1398, ' -44,1044,20', (), {'DEV_FIRE': '200:34:0:16'}, 'c10', r'camera None fade to 0 bars 0 held false', 'b', 'c7', free=False),
    scene('the 1246 entrance: the walk in, the bars and camera 4', 'SPEC-0041 1246', 600, 1246, '868,-2147,6', (), {}, 'b', 'w', 'm11', 'c4', 'b'),
    scene('the 986 floor gives way: camera 7, the fall and locator 11', 'SPEC-0041 986 T2 and T3', 400, 986, '912,-16,143', (), {'DEV_FIRE': '20:2:1'}, 'c7', 'm11'),
    scene('the 986 lever of trigger 7 takes Square, the walk and camera 6', 'SPEC-0041 986 T7', 700, 986, '934,43,105', (), {'TRACE_SQUARE': '30'}, 'w', 'c6'),
    scene('1411: the hero sees the Darkest Faerie (lines 64 and 65)', 'SPEC-0045 1411 trigger 18', 400, 1411, ' -54,129,146', (), {}, 'b', 'c6', 'l64', 'l65', 'c7', 'c8', 'b'),
    scene('1411: Altador gives his sword (line 66) and the hero walks to it', 'SPEC-0045 1411 trigger 17', 600, 1411, ' -75,42', (335,), {}, 'c13', 'w', 'l66'),
    ('1257: the stick pushed down during the Gelert Assassin scene does not put the camera in the hero (report 234)', 'this build choice R-0305 (SPEC-0027 follow step 1)', 1200, 1257, ['--start', '1654,-1830,140'], {'NEOPETS_TRACE_EYE': '1', 'NEOPETS_TRACE_CAMSTICK': '70:128,255;600:128,128', **STILL}, camera_back),
    scene('1248: the stone eye turns to the hero and the scene ends (reports 235 and 236)', 'SPEC-0039 1248 trigger 4, SPEC-0030 row 179', 400, 1248, '-29.59,121.10,5', (), {}, 'c11', r'camera None fade to 0 bars 0 held false'),
    ('947: Tor has a swing trail and the Spyders, rolling or not, have none (report 237)', 'SPEC-0034 3.8', 4000, 947, ['--give', '100'], {'NEOPETS_TRACE_DUEL': '900', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_TRAILS': '1', 'NEOPETS_TRACE_ATTACKS': '1'}, own_trails()),
    ('1247: a plate held by a block opens its door in one scene, whoever steps on and off it (report 238)', 'SPEC-0041 1247 CB2 to CB6', 1100, 1247, ['--start', '-14,25,3'], {'NEOPETS_TRACE_EYE': '1', 'NEOPETS_TRACE_SLIDE': '100:0:-12,34.1', 'NEOPETS_TRACE_PLACE': '700:-12,34.1;800:-14,25', **STILL}, scene_starts(1)),
    ('1247: the Death Knight stays hidden until the hero is at his coffin (reports 239 and 240)', 'SPEC-0041 1247 CB7', 600, 1247, ['--start', '-130,-20,17'], {'NEOPETS_TRACE_FACING': 'Death Knight', 'NEOPETS_TRACE_PLACE': '60:-135,-60,17;90:-136,-80,17;120:-136,-95,17;150:-136,-106,17;700:-134.8,-124.8,17', 'NEOPETS_TRACE_GOD': '1', **STILL}, knight_waits),
    ('1247: the Death Knight has the swing trail of his clip list (report 241)', 'SPEC-0034 1.1 and 3.8', 1500, 1247, ['--give', '100', '--start', '-135.0,-137.6,17'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_TRAILS': '1', 'NEOPETS_TRACE_ATTACKS': '1', 'NEOPETS_TRACE_PRESSES': '10,70', **STILL}, own_trails('Death Knight')),
    ('1247: the Death Knight blocks and dodges, and a dodge runs its length (report 242)', 'SPEC-0038 Defence, SPEC-0029 Layout 2', 1500, 1247, ['--give', '100', '--start', '-135.0,-137.6,17'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_DEFENCE': '1', 'NEOPETS_TRACE_FACING': 'Death Knight', 'NEOPETS_TRACE_FACE_NAME': 'Death Knight@90', 'NEOPETS_TRACE_PRESSES': '10,70', **STILL}, knight_dodges),
    ('1249: the closed gate stops the archers behind it (reports 243 to 245)', 'SPEC-0029 Behavior 9 World collision', 2000, 1249, ['--give', '100', '--start', '287,104,-15'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_SHOT_STOPS': '1', 'NEOPETS_TRACE_PLACE': '20:289,107,-15;60:306,91,-15;100:317,135,-15;140:333,119,-15;400:270,70,-15;700:250,49.5,-15'}, shut_out),
    ('1249: the plate scene looks at the door it opens (report 246)', 'SPEC-0041 1249 CB2 to CB5, SPEC-0027', 110, 1249, ['--start', '194.8,25.2,-15'], {'NEOPETS_TRACE_EYE': '1', **STILL}, looks_at(250.0, -21.0, -35.0)),
    ('Roberta guarding with a shield shows her shield effect, and it ends with the guard (report 247)', "SPEC-0034 3.7 Roberta's shield effect", 400, 696, ['--flag', '220', '--give', '176'], {'NEOPETS_TRACE_SWITCHKEY': '60', 'NEOPETS_TRACE_GUARD': '150-300', 'NEOPETS_TRACE_FX': '1', **STILL}, shield_shows),
    ('co-op difficulty: two players on Auto give Gnarfas +85% health and +10% hits; Normal mid-fight keeps his share', 'this build (optional co-op difficulty scaling; neopets_sim::difficulty)', 2600, 985, ['--give', '98', '--give', '106'], {'NEOPETS_COOP': '1', 'NEOPETS_DIFFICULTY': 'auto', 'NEOPETS_TRACE_DIFFICULTY': '1', 'NEOPETS_TRACE_DIFFICULTY_AT': '2000:normal', 'NEOPETS_TRACE_HP': '9999', 'NEOPETS_TRACE_BOSS': '2', 'NEOPETS_TRACE_AUTO': '2'}, coop_difficulty),
    ('the Werelupe King shows in the monster health bar when hit (report 250)', 'SPEC-0023 10.1 (the take-hit arms the bar); SPEC-0019 Hurt side', 900, 1246, ['--seed', '2'], {'NEOPETS_TRACE_BOSS': '7', 'NEOPETS_TRACE_BARS': '1', 'NEOPETS_TRACE_PLACE': '700:737,-2134,10', 'NEOPETS_TRACE_FACE': '701:737,-2128', 'NEOPETS_TRACE_PRESSES': '10,40,70,100', **STILL}, king_bar),
    ("a Minion Wizard dodging Roberta's shots stays on her target list (report 252)", 'SPEC-0053 3.9 Target scan; SPEC-0040 Behavior 20 item 1 (not the hittable predicate)', 900, 1230, ['--flag', '19', '--flag', '220', '--give', '111'], {'NEOPETS_TRACE_SWITCHKEY': '60', 'NEOPETS_TRACE_PLACE': '120:10,-45,42', 'NEOPETS_TRACE_FACE': '121:12,-60', 'NEOPETS_TRACE_PRESSES': '0,20,40,60,80,100', 'NEOPETS_TRACE_LOCKWHY': 'Minion Wizard', **STILL}, dodger_listed),
    ('Tor walking into Otto the Old Miner by his rocks does not push him (report 253)', 'SPEC-0040 Behavior 11 (a townsfolk candidate cancels the latch selection)', 710, 822, ['--flag', '216', '--flag', '57', '--start', '-287.15,2280.33,206.42'], {'NEOPETS_TRACE_FACING': 'Otto', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_TOWARD': '60:-281.6,2276.3', 'NEOPETS_TRACE_STICK': '60:1,0'}, otto_still),
    ('Otto the Old Miner takes the colour override in the occupied mines (report 254)', 'SPEC-0040 Behavior 26 item 5; SPEC-0022 Variant key check; SPEC-0004 3a', 60, 822, ['--flag', '216', '--flag', '57', '--start', '-287.15,2280.33,206.42'], {'NEOPETS_TRACE_SKIN': '1', 'NEOPETS_TRACE_RIG': '1', **STILL}, otto_violet),
    ('934: the Crokabeks have the swing trails of their clip lists (report 237)', 'SPEC-0034 1.1 and 3.8', 6000, 934, ['--give', '100'], {'NEOPETS_TRACE_DUEL': '900', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_TRAILS': '1', 'NEOPETS_TRACE_ATTACKS': '1'}, own_trails('Crokabek')),
    scene('790: the arrival fades, shows camera 4 and the hero walks in', 'SPEC-0041 790 trigger 0', 500, 790, '2252,-855,63', (), {}, 'b', 'c4', 'w'),
    scene('950: the ring camera at the start of the fight', 'SPEC-0041 950 trigger 0', 300, 950, ' -17,-5,19', (), {}, 'c4'),
    scene('1257: the Gelert Assassin scene plays to its end (lines 17 to 19, six cameras)', 'SPEC-0041 1257 trigger 0', 1200, 1257, '1654,-1830,140', (), {}, 'b', 'm4', 'c4', 'l17', 'l18', 'c5', 'c6', 'c8', 'c7', 'W0', 'l19', 'c5'),
    scene('1078: a plate opens its doors under camera 11', 'SPEC-0041 1078 triggers 3 to 8', 300, 1078, ' -412,-666,1', (), {}, 'c11'),
    scene('800: the Ixi Chieftain scene plays its lines 0 to 6 and cameras 6 to 13', 'SPEC-0041 800 trigger 1', 900, 800, '452,2360,307', (), {}, 'b', 'c6', 'c13', 'l0', 'c11', 'l1', 'c10', 'c8', 'l2', 'c9', 'l3', 'l4', 'l5', 'l6', 'c11', 'c7', free=False),
    scene('864: the story exit: Jurgin walks up, line 3, then pack 822', 'SPEC-0044 864 trigger 22', 1700, 864, ' -899,2150', (1, 55, 107, 108, 109, 117, 123, 285, 286, 287, 293, 706), {'DEV_FIRE': '60:22:1'}, 'm55', 'c16', 'W43', 'l3', 'c17', 'b', r'slot 50 \(pack 822\)'),
    scene('735: the first short scene (item 5)', 'SPEC-0044 735 triggers 4 and 5', 600, 735, '3168,-190,113', (), {'args': ['--give', '5']}, 'b', 'c11', 'm6'),
    scene('735: the second short scene (item 4)', 'SPEC-0044 735 triggers 4 and 5', 700, 735, '3480,-934,117', (), {'args': ['--give', '4']}, 'b', 'c12', 'c13'),
    scene('1098: King Skarl receives the hero (lines 43 to 45, cameras 25 to 29)', 'SPEC-0045 1098 trigger 5', 800, 1098, '0,105,-126', (), {'DEV_FIRE': '20:5:1'}, 'b', 'm82', 'c25', 'l43', 'c28', 'c26', 'l44', 'c27', 'c29', 'l45'),
    scene('1248: a lamp trigger shows its eye and its two doors', 'SPEC-0039 1248 triggers 16 to 18', 400, 1248, ' -97,0,-1', (), {'DEV_FIRE': '20:16:0'}, 'c8', 'c7', 'c5'),
    scene('1392: the fall in, then a gate lever with its camera', 'SPEC-0041 1392 triggers 0 and 25', 1300, 1392, ' -18.6,-218.5', (), {'TRACE_PLACE': '700:-18.6,-218.5', 'TRACE_SQUARE': '730,760'}, 'c10', 'm0', 'm16', 'c4'),
    scene('985: the hero is warned that Gnarfas is fire aligned', 'SPEC-0041 985 CB1', 1100, 985, '', (), {}, 'm9', 'm10', 'l14'),
    scene('893: Korvin speaks when the hero comes near', 'SPEC-0044 893 trigger 4', 200, 893, '1072,1043,67', (494,), {}, 'l3'),
    scene('777: a library book shows camera 6 and its line', 'SPEC-0044 777 library', 600, 777, ' -139,-126,52', (), {'TRACE_SQUARE': '30,60'}, 'c6', 'l237'),
    scene('1096: a lever takes Square, the walk and all its clips', 'SPEC-0041 1096 CB1', 1000, 1096, '459,-615,-1554', (), {'TRACE_SQUARE': '30,60,300'}, 'm10', 'w'),
    # Live changes: something the hero does changes the place there and then (the user's question after the burning house).
    ('home: only Father is in while Tor has no potatoes', 'SPEC-0041 951 thread step 2', 110, 951, ['--flag', '119', '--flag', '120'], {'NEOPETS_TRACE_CHARS': '100', **STILL}, both(has(r'char Hubert.* deactivated false'), has(r'char Patricia.* deactivated true'))),
    ('home: opening the chest brings Mother and Sister in', 'SPEC-0041 951 Update step 1', 110, 951, ['--flag', '119', '--flag', '120', '--give', '15'], {'NEOPETS_TRACE_CHEST': '30:0', 'NEOPETS_TRACE_CHARS': '100', **STILL}, both(has(r'char Patricia.* deactivated false'), has(r'char Lucy.* deactivated false'))),
    ('758: the race village loads its people zone by zone', 'SPEC-0006 Asset-swap tables (module 758)', 60, 758, ['--start', '2269,95,93'], STILL, has(r'region 768 for slot')),
    ('758: a zone of two volumes loads its people once', 'SPEC-0030 row 261', 60, 758, ['--start', '1864,-11,93'], STILL, both(has(r'region 760 for slot 0'), lacks(r'region 760 for slot 1'))),
    ('1230: the swamp road has its people after the Werelupe quest (flag 20)', 'SPEC-0039 1230 thread 1', 10, 1230, ['--flag', '20'], STILL, has(r'region 1235 for slot 0')),
    ('1421: the hall has its resident', 'SPEC-0041 1421 Init', 60, 1421, ['--flag', '102'], STILL, has(r'region 1422 for slot 0')),
    ('1423: the fruitery has its keeper', 'SPEC-0041 1423 Init', 60, 1423, ['--flag', '106'], STILL, has(r'region 1424 for slot 0')),
    ('1017: in the opening scene the guildsmen face Guildmaster Marl as they speak (reports 296 to 298)', "SPEC-0044 1017 thread K2 (each speaker's AI conversation target); SPEC-0030 row 123; SPEC-0022 Conversations rule 4", 2400, 1017, ['--flag', '85'], dict(STILL, NEOPETS_TRACE_TALKFACE='1'), guild_faces_marl),
    ('1017: a guild member speaks', 'SPEC-0043 1017 proximity routines', 200, 1017, ['--flag', '85', '--flag', '297', '--start', '5.3,-12'], {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PUSH': '5.3,-19.1', 'NEOPETS_TRACE_SQUARE': '60,70,80'}, has(r'LevelMsg line 28 on')),
    ('777: the three captive guards hold animation 53', 'SPEC-0045 777 thread 12', 300, 777, ['--flag', '592'], {'NEOPETS_TRACE_FACING': 'Burhold', **STILL}, has(r'FACING 299 .* clip 53 ')),
    ('991: a sign is read with Square', 'SPEC-0045 991 sign routine', 120, 991, ['--start', '1159,-246,59'], {'NEOPETS_TRACE_SQUARE': '30,60', **STILL}, has(r'LevelMsg line 3 on')),
    ('224: Ixi pushed into walls and houses slide along them', 'SPEC-0056 Wall confinement, Navigation step', 6000, 842, ['--seed', '14', '--flag', '1'], {'NEOPETS_TRACE_STUCK': 'Ixi', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_DUEL': '1500'}, ixi_keep_moving),
    ('1096: the tower base door stands open after the Draik', 'SPEC-0041 1096 CB11', 110, 1096, ['--flag', '45'], {'NEOPETS_TRACE_OBJS': '100,1-1', **STILL}, has(r'obj 1: .*anim Some\(\(8, ')),
    ('864: the exit doors stand open after the fight (58)', 'SPEC-0044 864 Init', 110, 864, ['--flag', '58'], {'NEOPETS_TRACE_OBJS': '100,93-94', **STILL}, both(has(r'obj 93: .*anim Some\(\(8, '), has(r'obj 94: .*anim Some\(\(8, '))),
    ('1056: the yard objects stand there', 'SPEC-0044 1056 thread A', 110, 1056, ['--flag', '22'], {'NEOPETS_TRACE_OBJS': '100,1-10', **STILL}, both(has(r'obj 5: drawn at Some'), has(r'obj 10: drawn at Some'))),
    scene('822: the Mines gate opens before the hero walks in', 'SPEC-0041 822 CB3', 400, 822, ' -120,2141,242', (1, 55, 56, 57, 621), {'TRACE_PLACE': '20:-120,2141'}, 'w', r'slot 60 \(pack 864\)', free=False),
    ('after the lift into 864 the hero walks off it and stays in 864 (reports 256 and 257)', 'SPEC-0044 864 activate-world arrival (the trigger 24 latch cleared after the waited walk) and trigger 24', 1300, 822, ['--start', '-120,2141,242', '--flag', '1', '--flag', '55', '--flag', '56', '--flag', '57', '--flag', '621'], dict(STILL, NEOPETS_TRACE_PLACE='20:-120,2141'), both(has(r'hero moved to locator 3 of 864'), lacks(r'slot 50 \(pack 822\)'))),
    ('864: the minecarts start evenly spaced and lap in 5.0 s per cart (reports 258, R-0308)', 'SPEC-0044 864 Init thread 2 (R-0308: rate L / (5.0 x n), cart j at j x L / n)', 2, 864, ['--start', '-638.98,1884.68,51.9'], dict(STILL, NEOPETS_TRACE_OBJLOC='0-14:1000'), both(has(r'obj 1: \(state, time, speed\) Some\(\(0, 3\.75, 0\.75\)\)'), both(has(r'obj 8: \(state, time, speed\) Some\(\(0, 8\.0, 0\.4\)\)'), has(r'obj 10: \(state, time, speed\) Some\(\(0, 1\.666666\d*, 0\.3333333\d*\)\)')))),
    ('864: the cart sound follows its cart (report 259)', 'SPEC-0030 rows 26 and 223 (the emitter pointer); SPEC-0031 Per-frame voice update', 400, 864, ['--start', '-638.98,1884.68,51.9'], dict(STILL, NEOPETS_TRACE_CARTSOUND='60'), cart_voices),
    ("864: a bucket pair stands half a loop apart (report 260)", 'SPEC-0044 864 Init thread 3 (R-0308 (c): the second of each pair at half its clip)', 2, 864, ['--start', '-638.98,1884.68,51.9'], dict(STILL, NEOPETS_TRACE_OBJLOC='95-110:1000'), bucket_pair),
    ('864: Mayor Jurgin rides the lift floor down in the exit scene (report 261)', 'SPEC-0040 item 6b; SPEC-0018 (the platform carry); SPEC-0044 864 trigger 22', 700, 864, ['--start', ' -899,2150', '--flag', '1', '--flag', '55', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '117', '--flag', '123', '--flag', '285', '--flag', '286', '--flag', '287', '--flag', '293', '--flag', '706'], dict(STILL, NEOPETS_DEV_FIRE='60:22:1', NEOPETS_TRACE_CHARS='every:40'), jurgin_rides),
    ('after the 864 exit scene the hero lands on top of the 822 lift and stays in 822 (report 263)', 'SPEC-0041 822 CB2 (value 50: MoveHero 6, the walk to point 8) and CB3; SPEC-0030 row 156 (the probe off for this call is a build choice, R-0309)', 1600, 864, ['--start', ' -899,2150', '--flag', '1', '--flag', '55', '--flag', '107', '--flag', '108', '--flag', '109', '--flag', '117', '--flag', '123', '--flag', '285', '--flag', '286', '--flag', '287', '--flag', '293', '--flag', '706'], dict(STILL, NEOPETS_DEV_FIRE='60:22:1'), both(has(r'hero moved to locator 6 of 822'), has(r'1599 pos \(\s+-1(29|30)\.\d+\s+23[89]\.\d+\s+2153\.'))),
    ('1184: after movie 40 the hero is in 1220 at its locator 25 (reports 269 to 272)', 'SPEC-0042 1184 E7 (SetReturnTransition 131, movie 40); SPEC-0026 steps 2 and 6 (the return transition made current at entry record 0); SPEC-0030 row 146', 120, 1184, ['--flag', '220', '--start', '-907.7,-159.7,84.3'], dict(STILL, NEOPETS_TRACE_MOVIES='1'), both(has(r'transition 1220 made current at entry record 0'), has(r'hero moved to locator 25 of 1220'))),
    ('1225: after one hit the vine door still stops the hero (report 267)', 'SPEC-0018 Breakable cylinders against characters (list B, kinds 4 and 7 to the box response); SPEC-0048 Breakable entry (type-4 flags 0x21) and Switch groups', 250, 1225, ['--flag', '220', '--give', '111', '--start', '-960.5,-113.7,50'], dict(STILL, NEOPETS_TRACE_SWITCHKEY='60', NEOPETS_TRACE_PLACE='120:-960.5,-113.7,50;235:-968.5,-118.9,50', NEOPETS_TRACE_FACE='121:-968.5,-118.9', NEOPETS_TRACE_PRESSES='40'), both(has(r'breakable 25 of 1225 broken on tick'), has(r'240 pos \(\s+-972\.\d+\s+\S+\s+-121\.'))),
    ('1225: after two hits the vine door lets the hero through (report 267)', 'SPEC-0048 Switch groups (pack 1225 chain 25 to 27: the last stage has no volume)', 250, 1225, ['--flag', '220', '--give', '111', '--start', '-960.5,-113.7,50'], dict(STILL, NEOPETS_TRACE_SWITCHKEY='60', NEOPETS_TRACE_PLACE='120:-960.5,-113.7,50;235:-968.5,-118.9,50', NEOPETS_TRACE_FACE='121:-968.5,-118.9', NEOPETS_TRACE_PRESSES='40,80'), both(has(r'breakable 26 of 1225 broken on tick'), has(r'249 pos \(\s+-968\.\d+\s+\S+\s+-119\.'))),
    # Level flag 1 starts stage 1; in play the scene after the hero defeats the Tentacle sets it. It is set here on
    # tick 1010 because the automatic player's kill of the Tentacle depended on the shared random stream (it stopped
    # happening after the 2026-12-14 enemy audit changed the enemies' draws).
    ('1217: the Act 3 Juppie uses the stage-1 fruit, and unhurt in the dazed loop starts the stage again (report 274)', 'SPEC-0015 Stages (the stage-complete marker counts locator uses; the executor sets back when the fraction is above the threshold)', 2300, 1217, ['--seed', '4'], {'NEOPETS_TRACE_BOSS': '5', 'NEOPETS_TRACE_AUTO': '2', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_LEVEL': '1@1010', 'NEOPETS_DEV_BOSS_ATTACK': 'slam@1100'}, both(has(r'Juppie Slam\(1\) -> Slam\(6\) \(stage 1, hp 400\)'), has(r'Juppie Free -> Hub \{ played: false \} \(stage 0, hp 400\)'))),
    ('956: C (R2, also the attack button) fires the Rope Gun with a sword in hand (report 278)', 'SPEC-0036 Attack routine details (aim exit first: R2 held, aim mode on and an anchor selected go to state 27); SPEC-0033 Behavior 51', 500, 956, ['--flag', '220', '--flag', '248', '--flag', '64', '--give', '36', '--give', '98'], {'NEOPETS_TRACE_ROPE': '2@200', 'NEOPETS_TRACE_PRESSES': '85', **STILL}, rope_with_sword),
    ("706: a save with flag 248 and Illusen's Charm, for the next check (report 290)", 'SPEC-0025 Saving', 30, 706, ['--flag', '248', '--give', '14', '--save-test'], {'NEOPETS_TRACE_SAVE_SLOT': '3', **STILL}, has(r'Saved slot 0: keys')),
    ('706: loading it, 706' + "'" + 's Init sees the charm and arms no "we might need Illusen' + "'" + 's Charm" trigger (report 290)', 'SPEC-0025 Loading (steps 7 and 8 before the posted world loads complete); SPEC-0039 706 Init item 3', 30, 909, [], {'NEOPETS_SAVE_FILE': 'private/saves/trace.bin', 'NEOPETS_LOAD_SLOT': '4', **STILL}, charm_trigger_off),
    ('986: when the trapdoor floor gives way the petpet does not stay on the floor above the hero (report 299)', 'SPEC-0047 G6 Ledges (no edge guard) and Walls, Class 34 state 3 (the bumped recovery); SPEC-0018 Petpet frame-record wall pass; SPEC-0042 986 triggers 2 and 3', 620, 986, ['--start', '912,-16,143'], {'NEOPETS_TRACE_PET': '2090,30000', 'NEOPETS_TRACE_PLACE': '20:900,-13,150', 'NEOPETS_DEV_FIRE': '120:2:1', 'NEOPETS_TRACE_PETSTEP': '1', **STILL}, petpet_follows_down),
    ("956: the Rope Gun is drawn in the hand, and the hang at the rope's end offers Let go (reports 286 and 287)", 'SPEC-0046 Held items step 3 (item 36, resource 575); SPEC-0022 Square chooser (state 27, rope phase 4: label 20); SPEC-0033 State 27 Let go', 700, 956, ['--flag', '220', '--flag', '248', '--flag', '64', '--give', '36', '--give', '98'], {'NEOPETS_TRACE_ROPE': '2@200', 'NEOPETS_TRACE_SQUARE': '560', **STILL}, rope_let_go),
    ('985: walking straight at the south-west sealing wall, the hero is held in front of it (report 279)', 'SPEC-0018 Zero-radius contact of a character (one-face test, wall branch); SPEC-0013 1 and 3 (wall SW, gate 2); SPEC-0041 985 CB4 (mask 3)', 1100, 985, [], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_WARP': '900:-640.4,-572,130', 'NEOPETS_TRACE_WALKTO': '905:-645.5,-590'}, sw_wall_holds),
    ('985: sword swings in the Gelert Assassin' + "'" + 's shadow slip do nothing (report 281)', 'SPEC-0013 Hero actions (sword swing; not hittable: no effect), 4.13, G4 state F', 4000, 985, ['--give', '98'], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_GELERT': '1', 'NEOPETS_TRACE_NEARBOSS': '3', 'NEOPETS_TRACE_ATTACK': ','.join(str(t) for t in range(900, 4000, 15))}, gelert_slip_untouched),
    # The light arc is asked for with the developer Boss attack switch: it was his own random pick at hp 380, which
    # the 2026-12-14 enemy audit's new random draws changed.
    ('985: the light arc' + "'" + 's beam hits a hero standing in its path (reports 280 and 282)', 'SPEC-0013 4.8 Light arc (balls, then the beam of radius 1.0); SPEC-0034 19.2', 2600, 985, [], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_BOSSHP': '900:380', 'NEOPETS_DEV_BOSS_ATTACK': 'light arc@1700'}, arc_beam_hits),
    ('985: the Gelert Assassin' + "'" + 's heal aura stops when healing ends (reports 284 and 285)', 'SPEC-0013 4.9 Heal aura (428 from animation 32 until phase 2 or 3)', 3700, 985, ['--seed', '3'], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_GELERT': '1', 'NEOPETS_TRACE_BOSSHP': '900:250'}, heal_aura_stops),
    ('985: the Gelert Assassin dodging Roberta' + "'" + 's shots stays on walk mesh 0 and on the floor (reports 276 and 277)', 'SPEC-0041 985 H15 (CB6: walk mesh 0 for entities 0 to 4 while level state 0 is set and 284 is clear); SPEC-0056 confinement', 3000, 985, [], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_ROBERTA': '1', 'NEOPETS_TRACE_AUTO': '2', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_GELERT': '1', 'NEOPETS_TRACE_ATTACK': ','.join(str(t) for t in range(900, 3000, 15))}, gelert_on_floor),
    ('822: the Dark Ixi by the rocks are held to their closest navmesh, not to mesh 17 (report 255)', 'SPEC-0041 822 Update (the navmesh step); SPEC-0030 row 122; SPEC-0018 Edge cases (the degenerate triangle)', 900, 822, ['--flag', '1', '--flag', '55', '--flag', '56', '--flag', '57', '--flag', '621', '--start', '-265.1,2247.0,213.7'], dict(STILL, NEOPETS_TRACE_ENEMYMESH='30'), ixi_meshes),
    ("a Dark Ixi Spearman's missile block bounces Roberta's shots (report 255)", 'SPEC-0038 Missile defence (outer 8 sets base state 20); SPEC-0036 Quick shot meets a guarding target', 1500, 822, ['--flag', '1', '--flag', '55', '--flag', '56', '--flag', '57', '--flag', '621', '--flag', '220', '--give', '111'], dict(STILL, NEOPETS_TRACE_DEFENCE='1', NEOPETS_TRACE_SHOTBOUNCE='1', NEOPETS_TRACE_SWITCHKEY='60', NEOPETS_TRACE_PLACE='120:-128,2058,140', NEOPETS_TRACE_FACE='121:-142,2063', NEOPETS_TRACE_PRESSES='0,20,40,60,80,100'), both(has(r'defence: Dark Ixi Spearman enters outer 8'), has(r'SHOTBOUNCE a quick shot bounced off Dark Ixi Spearman'))),
    ('986: walking along the walkway at the vine wall, the hero is held in front of it (reports 301 and 302)', 'SPEC-0018 Hero object walls (type-10 panels, the wall branch); SPEC-0040 14A item 1', 160, 986, ['--start', '966.4,240.8,160'], {'NEOPETS_TRACE_WALKTO': '30:990,240.8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1'}, vine_wall_holds),
    ('986: Roberta' + "'" + 's spin glow ends with the spin (reports 275 and 310)', 'SPEC-0034 3.17 (the spin glow 242 at T on every pass of sub-states 6 and 7); SPEC-0036 Timed glow (the same driver stops its leap glow when the sub-state ends)', 600, 986, [], {'NEOPETS_TRACE_GIVE': '10:111:1', 'NEOPETS_TRACE_USE': '20:111', 'NEOPETS_TRACE_ROBERTA': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_FX': '1', 'NEOPETS_TRACE_SPAWNERS': '1', 'NEOPETS_TRACE_STICK': '200:0.7,-0.7;204:0.7,0.7;208:-0.7,0.7;212:-0.7,-0.7;216:0.7,-0.7;222:0,0', 'NEOPETS_TRACE_ATTACK': '219,232,248,264,280'}, spin_glow_ends),
    ('986: back from the Black Knight' + "'" + 's arena, 705 (the keep gate' + "'" + 's transition) is still resident (report 314)', 'SPEC-0006 Exterior replacement (the script calls release E only; T stays); SPEC-0012 Exit (705 streamed into T in the arena)', 1500, 989, [], {'NEOPETS_TRACE_BOSS': '4', 'NEOPETS_BOSS_DEFEAT': '120', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1'}, keeps_705_back_in_986),
    ('1122: a landed thorn shot leaves a drawn thorn hazard (effect 467)', 'SPEC-0011 Thorn hits (G-021)', 600, 1122, [], {'NEOPETS_TRACE_BOSS': '10', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_BOSSHP': '200:100'}, has(r'thorn hazard \d: effect 467 at .*definition found')),
    ('1428: the duel orbs fly as effect 1119', 'SPEC-0029 Behavior 19 Orb visuals (G-193); SPEC-0041 1428 Init (flag 322; the duel starts at the boss-room return)', 200, 1428, ['--flag', '322'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_MOVIES': '1'}, has(r'orb flight effect 1119 \(duel slot \d\), definition found')),
    ("bug report 410: in Queen Fyora's chamber nothing fights before movie 55; the Darkest Faerie comes in with the boss-room return", 'SPEC-0041 1428 Init (with flag 322 the activation filter admits every ordinal but 1; with it clear none) and the boss-room return (ActivateEntity 1 after movie 55)', 300, 1428, ['--flag', '322'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_MOVIES': '1'}, fyora_waits_for_the_scene),
    ("bug report 412: Queen Fyora's sub-part family (skeleton 0, no table) is bound, so her face and dress joints skin the right bones", 'SPEC-0005 Lookup miss (no table: clip 0 of that family) and Families (skin bone order main, sub-part, face; the rig check: the three counts fill the mesh skeleton)', 120, 1428, ['--flag', '322'], {'NEOPETS_TRACE_RIG': '1', 'NEOPETS_TRACE_MOVIES': '1', 'NEOPETS_TRACE_GOD': '1'}, fyora_rig_whole),
    ("bug report 411: after the boss-room return Queen Fyora and the Darkest Faerie are free and duel", 'SPEC-0041 1428 steps 7 and 8 (both MoveEntity calls pass CTL 1); SPEC-0030 row 112 (CTL 1: base state 1, free)', 700, 1428, ['--flag', '322'], {'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_MOVIES': '1'}, duel_runs_free),
    ('990: its door 0 back to 986 after the Black Knight; 986' + "'" + 's cells stream 705 back in (reports 326 and 327)', 'SPEC-0006 Exterior replacement, Doors and Pending step (R-0315: the cell value is one byte, so 986' + "'" + 's cells name world 17, pack 705)', 250, 990, ['--flag', '298', '--trace-to', 'door'], {'NEOPETS_TRACE_OTHER': '705', 'NEOPETS_TRACE_DOOR': '0', 'NEOPETS_TRACE_GOD': '1'}, keeps_705_through_990s_door),
    ('1171: a hit on the ladder drops the hero to the floor (reports 322 to 324)', 'SPEC-0036 Taking a hit and A knock in a hold state (the hero update clears the no-gravity word every tick)', 160, 1171, ['--start', '-374.98,3.12,-9.79'], {'NEOPETS_TRACE_CLIMB': '1', 'NEOPETS_TRACE_HURT': '120:5'}, both(has(r'  120 pos \( -374\.\d+\s+-4\.\d+.* state 41'), has(r'  140 pos \( -374\.\d+\s+-9\.\d+.* state 17'))),
    ('880: the key-20 bushes by the bridge are cut by the sword (report 321)', 'SPEC-0060 Placement step 1 (the snapped centre gates the bush logic); Behavior 6 Weapon', 200, 880, ['--start', '1343.25,-654.51,84.57', '--look', '1344.5,-650'], {'NEOPETS_TRACE_GIVE': '5:101:1', 'NEOPETS_TRACE_USE': '8:101', 'NEOPETS_TRACE_PRESSES': '40,80,120'}, has(r'bush cut at 134\d\.\d,-64\d\.\d')),
    ('1129: the sewer water, risen more than 2.3 over the hero on the kind-7 floor, kills both heroes (report 331)', 'SPEC-0057 7A rule 3 and SPEC-0055 section 9 (the deep overlay kill); SPEC-0042 1077 thread B (OverRideSecondaryHeight from platform 24); SPEC-0018 Linked overlay', 60, 1129, ['--start', '-1110.94,527.37,-9.80'], {}, both(has(r'deep overlay kill on tick 2: reference -5\.\d+, hero y -9\.7'), has(r'\n\s+3 pos \(.* state 16 '))),
    ('1129: on the walkway above the sewer water the hero lives through its fall and rise', 'SPEC-0057 7A rule 3 (only a ground entry with a linked overlay takes the test)', 1300, 1129, ['--start', '-1128.32,518.5,-1.66'], {'NEOPETS_TRACE_STAND': '1'}, both(lacks(r'deep overlay kill'), has(r'\n\s+1299 pos \(-1128\.\d+\s+-1\.66'))),
    ('990: item 148, which the skeletons drop, has no registered model, so it draws nothing (report 325)', 'SPEC-0021 Item model registry and World-item slot (items 148 to 157 never draw)', 3, 990, [], {'NEOPETS_TRACE_ITEM_MODELS': '1'}, has(r'ITEM MODELS 990: no model for \[.*"148 \(no name\)"')),
    ("956: the Rope Gun's hang leaves the hero beside the post under the anchor (report 305)", 'SPEC-0033 State 27 phases 3 and 4 (the reel along the rope axis; the hang pulls the muzzle to the end lowered by 2.5)', 500, 956, ['--flag', '220', '--flag', '248', '--flag', '64', '--give', '36', '--give', '98'], {'NEOPETS_TRACE_ROPE': '2@200', **STILL}, rope_ends_by_the_anchor),
    scene('956: at the lift top without the rope gun the hero says what is missing', 'SPEC-0043 956 trigger 10', 300, 956, ' -721,-834,4', (248,), {}, 'l64'),
    ('880: a hit while wearing the Tattered Cloak takes it off: one-shot 0xB1, white fade, swap, idle (report 332)', 'SPEC-0021 Tattered Cloak, removal sequence (the hit reaction starts it)', 220, 880, [], {'NEOPETS_TRACE_CLOAK': '1', 'NEOPETS_TRACE_HURT': '120:5', 'NEOPETS_TRACE_CLIMB': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, both(both(has(r'cloak removal started on tick 121'), has(r'\n\s+121 pos \(.* state 51 .*action 177')), has(r'cloak removal done on tick 163'))),
    ('880: a sword attack while cloaked swings and keeps the cloak on', "this build's choice (the user's request; the original's state 13 starts the removal, SPEC-0021 check 83)", 200, 880, ['--give', '98'], {'NEOPETS_TRACE_CLOAK': '1', 'NEOPETS_TRACE_ATTACK': '100', 'NEOPETS_TRACE_CLIMB': '1', **STILL}, both(lacks(r'cloak removal'), has(r'\n\s+101 pos \(.* state 13 '))),
    ('880: a hit while charging a cloaked attack takes the cloak off (the hold skips the hit reaction)', "this build's choice (the user's request: the cloak comes off only when hit, and on every unblocked hit); SPEC-0021 Tattered Cloak, removal sequence", 200, 880, ['--give', '98'], {'NEOPETS_TRACE_CLOAK': '1', 'NEOPETS_TRACE_ATTACK_HOLD': '100-140', 'NEOPETS_TRACE_HURT': '110:5', 'NEOPETS_TRACE_CLIMB': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, both(both(has(r'\n\s+110 pos \(.* state 13 .*action +22 '), has(r'cloak removal started on tick 111')), has(r'cloak removal done on tick 153'))),
    ('880: the L1 guard while cloaked raises the shield and keeps the cloak on', "this build's choice (the user's request; the original lets the guard and shield draw only without the cloak, SPEC-0021)", 160, 880, ['--give', '98', '--give', '106'], {'NEOPETS_TRACE_CLOAK': '1', 'NEOPETS_TRACE_GUARD': '100-140', 'NEOPETS_TRACE_CLIMB': '1', **STILL}, both(lacks(r'cloak removal'), has(r'\n\s+101 pos \(.* state 20 '))),
    ("956: the Rope Gun while cloaked keeps the cloak on and still reaches the hang (report 333)", "this build's choice (report 333): the rope gun, entered from the attack step, starts no removal and its cloak let-go is off", 500, 956, ['--flag', '220', '--flag', '248', '--flag', '64', '--give', '36', '--give', '98'], {'NEOPETS_TRACE_CLOAK': '1', 'NEOPETS_TRACE_ROPE': '2@200', **STILL}, both(lacks(r'cloak removal'), rope_ends_by_the_anchor)),
    ('985: the light arc' + "'" + 's lightning 4009 stays on him for the whole loop (reports 337 and 339) and its own effect 426 runs on the balls (R-0322)', "this build's choice (reports 337 and 339; R-0320 (a) and (b)): 4009 held on him for the loop phase; SPEC-0013 L1 (426's glow, beam and trail spawners), 4.8 (loop up to 200 ticks)", 2700, 985, ['--seed', '1'], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_BOSSHP': '900:380', 'NEOPETS_DEV_BOSS_ATTACK': 'light arc@1700', 'NEOPETS_TRACE_PLACE': '1902:-590,-563'}, both(has(r'light arc effects 4009 on him and 426 on both balls from tick 1901'), has(r'light arc effects 4009 and 426 stopped on tick 2101'))),
    ('985: standing in the lightning around the Gelert Assassin during the light arc hurts (report 339)', "this build's choice (report 339): an aura of radius 3.0 around him at arc height joins the balls and the beam; SPEC-0013 4.8 (20 damage, once per arc)", 2700, 985, ['--seed', '1'], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_BOSSHP': '900:380', 'NEOPETS_DEV_BOSS_ATTACK': 'light arc@1700', 'NEOPETS_TRACE_PLACE': '1902:-590,-563;1954:-620.6,-575.6'}, has(r'hero took 20 \(the Gelert Assassin\) on tick 195[5-8]')),
    ('985: a hole in the arena floor (zone 17) neither releases nor freezes the Gelert Assassin, who keeps his HP (report 338)', "this build's choice (report 338): a boss no script holds ignores the cell gate of SPEC-0006 (Cell flag; streaming step 1); the 280-unit release stands", 2200, 985, ['--seed', '1'], {'NEOPETS_TRACE_BIND': '1', 'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_BOSSHP': '900:380', 'NEOPETS_TRACE_PLACE': '1500:-608,-506;1700:-623.6,-524'}, both(both(lacks(r'released Gelert Assassin'), has(r'released Illusen')), has(r'Gelert Assassin \w+(\(\d\))? -> \w+.* \(hp 380, pattern \d\) on tick 1[6-9]\d\d'))),
    ("985: the rainbow dash's sparkles, effect 429, run on him from the dash's first tick to the first tick of its end clip (R-0310 (b))", 'SPEC-0013 4.8 Rainbow sparkles (429 from the tick that builds the visiting order; detached on the first tick of animation 45)', 1300, 985, ['--seed', '1'], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_DEV_BOSS_ATTACK': 'rainbow@600', 'NEOPETS_TRACE_GOD': '1', **STILL}, rainbow_sparkles),
    ("985: a boss attack asked while the script still holds the Gelert Assassin waits for him, then starts the light arc", "this build's own developer tool (the developer menu's Boss attack row, NEOPETS_DEV_BOSS_ATTACK); SPEC-0013 4.8 (the light arc)", 1300, 985, ['--seed', '1'], {'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_DEV_BOSS_ATTACK': 'light arc@600', **STILL}, both(has(r'developer boss attack on tick 600: Gelert Assassin: Slip: light arc next \(when free\)'), has(r'Gelert Assassin Wait -> Slip\(0, LightArc\) .* on tick 789'))),
    ("985: a boss attack goes to Gnarfas, who fights, not the Werelupe King the script holds; a whip asked mid-whip starts a tick after that whip ends", "this build's own developer tool (the developer menu's Boss attack row, NEOPETS_DEV_BOSS_ATTACK); SPEC-0029 (Gnarfas's whip)", 900, 985, [], {'NEOPETS_TRACE_BOSS': '2', 'NEOPETS_DEV_BOSS_ATTACK': 'whip@600,whip@650', **STILL}, both(has(r'developer boss attack on tick 600: Gnarfas: Whip next'), whip_after_whip)),
    ("1096: the Undead Draik refuses an attack its stage lacks; a claw asked mid-claw starts a tick after that claw ends, and runs whole", "this build's own developer tool (the developer menu's Boss attack row, NEOPETS_DEV_BOSS_ATTACK); SPEC-0013 6.3 (the stage lists); the held tick lets the claw's clip restart", 1000, 1096, [], {'NEOPETS_TRACE_BOSS': '9', 'NEOPETS_DEV_BOSS_ATTACK': 'bite@690,claw@700,claw@740', **STILL}, both(has(r'tick 690: Undead Draik has no Bite in this stage'), claw_after_claw)),
    ("1217: the Act 1 Juppie Monster has no spit to ask for", "this build's own developer tool (the developer menu's Boss attack row, NEOPETS_DEV_BOSS_ATTACK); SPEC-0013 (the spit is Act 3's)", 600, 1217, [], {'NEOPETS_TRACE_BOSS': '0', 'NEOPETS_DEV_BOSS_ATTACK': 'spit@500,slam@550', **STILL}, both(has(r'tick 500: Juppie Monster has no Spit in this fight \(Act 3 only\)'), has(r'tick 550: Juppie Monster: Head slam next'))),
    # Stage 1 starts from level flag 1 set on tick 1010, as in the stage-1 fruit check above.
    ("1217: the Act 3 Juppie Monster's spit asked in the hub waits for stage 1", "this build's own developer tool (the developer menu's Boss attack row, NEOPETS_DEV_BOSS_ATTACK); SPEC-0013 (the Juppie's free step)", 1300, 1217, ['--seed', '4'], {'NEOPETS_TRACE_BOSS': '5', 'NEOPETS_TRACE_AUTO': '2', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_DEV_BOSS_ATTACK': 'spit@900', 'NEOPETS_TRACE_LEVEL': '1@1010'}, both(has(r'tick 900: Juppie Monster: Spit next'), has(r'Juppie Free -> Spit\(0\) \(stage 1, .* on tick 1170'))),
    ("1122: a boss attack asks all three Faerie Sisters", "this build's own developer tool (the developer menu's Boss attack row, NEOPETS_DEV_BOSS_ATTACK); SPEC-0011 (the special shot)", 1000, 1122, [], {'NEOPETS_TRACE_BOSS': '10', 'NEOPETS_DEV_BOSS_ATTACK': 'special@900', **STILL}, both(has(r'tick 900: \w+ \(3\): Special shot next'), has(r'\w+ \w+ -> Special \{ fired: false \} .* on tick 90\d'))),
    scene('1129: a lever walks the hero up, shows camera 7 and returns', 'SPEC-0042 1077 lever 22', 900, 1129, ' -548,504,5', (), {'TRACE_SQUARE': '30,60'}, 'w', 'b', 'c7', 'b', free=False),
    scene('735: the Assassin of the first scene comes in after the hero has walked up', 'SPEC-0044 735 sequence S1', 600, 735, '3228,-600,109', (), {'TRACE_CHARS': '90'}, 'b', 'm21', r'entity Some\(74\) .* deactivated true', 'c7', 'c8', free=False),
    # The developer menu's Spawn a Whinny (NEOPETS_DEV_SPAWN_WHINNY: the row's call on that tick).
    ("691: the developer menu's Spawn a Whinny puts the farm's Whinny on the road, and it can be ridden (the user's request)", "this build's own developer tool and Whinny riding mod (not in the original game); SPEC-0029 Behavior 5 for the routine it runs", 300, 691, [], {'NEOPETS_DEV_SPAWN_WHINNY': '10', 'NEOPETS_WHINNY_RIDING': '1', 'NEOPETS_TRACE_WHINNYRIDE': '1', 'NEOPETS_DEV_WHINNY': '100', 'NEOPETS_TRACE_SQUARE': '102', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STICK': '120:87.5,0', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'entities of region 910 in slot 251: \[\("", None\)\]'), has(r'WHINNYRIDE on tick 10[2-9]: Whinny \d+ at .* home mesh Some'))),
    ("909: a spawned Whinny is not one of the herd, so the round-up still counts the farm's three (flag 108)", "SPEC-0049 item 6 (the group of three); this build's developer tool", 2200, 909, ['--trace-to', 'herd', '--seed', '4'], {'NEOPETS_DEV_SPAWN_WHINNY': '60', 'NEOPETS_TRACE_GOD': '1'}, both(has(r'entities of region 910 in slot 251'), has(r'flags on \[108\] off \[\] on tick'))),
    # A window run ('--window'): a hidden window, New Game from the title (Enter at 10 and 13 s),
    # no movies, the scene line every 60 ticks; Square through Lucy's two lines, then the stick.
    # The level editor (this build's own feature, the user's request of 2026-12-08).
    ("reed field: a box the level editor saved stops the hero walking into it", "this build's own level editor (docs/LEVEL-EDITOR.md; not in the original game)", 300, 909, [], {'NEOPETS_REED_FIELD': '1', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'box'), 'NEOPETS_TRACE_PUSH': '0,40', 'NEOPETS_TRACE_GOD': '1'}, stops_short_of(11.0)),
    ("reed field: the hero walks up a ramp the level editor saved", "this build's own level editor (docs/LEVEL-EDITOR.md; not in the original game)", 300, 909, [], {'NEOPETS_REED_FIELD': '1', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'ramp'), 'NEOPETS_TRACE_PUSH': '0,40', 'NEOPETS_TRACE_GOD': '1'}, climbs_to(2.0)),
    ("909: the level editor's saved scenery edits are drawn when the world loads (a piece taken out, one moved)", "this build's own level editor (docs/LEVEL-EDITOR.md; not in the original game)", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_editor.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'scenery')}, has(r'scene of 909 drawn with 2 scenery edits \(1 hidden\): 488 parts, 487 on disc')),
    # Play as (this build's own mod, the user's request of 2026-12-11): Tor drawn as Lucy or Papa Hubert.
    ("909: Play as Lucy loads her record from region 914, sizes her sword and shield to her, and draws her as the hero (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0006 kind-3 records, SPEC-0005 families", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_lucy.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_PLAY_AS': 'lucy', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS Lucy: record Lucy of region 914, scale set 11, 52 bones, 11 parts, size 0\.5\d\d of Tor'), has(r'hero model built: hero 0 .*, as the Play as stand-in'))),
    ("909: Play as Papa Hubert loads his record from region 926 and draws him as the hero (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0006 kind-3 records, SPEC-0005 families", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_hubert.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_PLAY_AS': 'hubert', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS Papa Hubert: record Hubert of region 926, scale set 12, 50 bones'), has(r'hero model built: hero 0 .*, as the Play as stand-in'))),
    ("909: Play as King Skarl loads his record from region 1105, on Tor's skeleton (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0006 kind-3 records, SPEC-0005 families", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_skarl.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_PLAY_AS': 'skarl', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS King Skarl: record King Skarl of region 1105, scale set 5, 54 bones'), has(r'hero model built: hero 0 .*, as the Play as stand-in'))),
    ("909: Play as the Black Knight loads him from region 989 on his own skeleton, with his sword (attachment slot 0) and his own moves (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0012 States, Locomotion clips and Rendered sword", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_knight.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_PLAY_AS': 'knight', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS Black Knight: record Black Knight of region 989, scale set 0, 44 bones, 18 parts, .*attachment slots \[0\]'), both(has(r'PLAY AS Black Knight actions: 0:1\.33 .* 15:1\.87 .* 27:0\.53 '), has(r'hero model built: hero 0 .*, as the Play as stand-in')))),
    ("909: Play as Vanity loads the Faerie Sister from region 1123 on her own skeleton (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0011 States", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_vanity.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_PLAY_AS': 'vanity', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS Vanity: record Vanity of region 1123, scale set 0, 57 bones'), has(r'hero model built: hero 0 .*, as the Play as stand-in'))),
    ("909: Play as for Roberta: Lucy takes Roberta's own pose on her bones, sized to her, and is drawn as hero 1 (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0005 Hero animation data (Roberta's main skeleton, header 498, has Tor's joints)", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_rob_lucy.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_DEV': 'roberta', 'NEOPETS_PLAY_AS_ROBERTA': 'lucy', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS Lucy for Roberta: record Lucy of region 914, scale set 11, 52 bones, 11 parts, size 0\.6\d\d of Roberta'), both(has(r'PLAY AS Lucy for Roberta: takes her own pose on its bones'), has(r'hero model built: hero 1 .*, as the Play as stand-in')))),
    ("909: Play as for Roberta: the Darkest Faerie plays her own standing pose for Roberta's idle (Play as mod)", "this build's own mod (play/play_as.rs; not in the original game); SPEC-0054 Attacks", 0, 909, ['--window', '--pack', '909', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_play_as_rob_darkest.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_DEV': 'roberta', 'NEOPETS_PLAY_AS_ROBERTA': 'darkest', 'NEOPETS_TRACE_PLAY_AS': '1'}, both(has(r'PLAY AS Darkest Faerie for Roberta: record Darkest Faerie of region 1432, scale set 0, 53 bones'), both(has(r'PLAY AS hero 1 action 0 \(Idle\) plays 6'), has(r'hero model built: hero 1 .*, as the Play as stand-in')))),
    ("909: a New Game from the title opens Lucy's talk box after the intro movies, and Tor walks once it ends (report 355)", 'SPEC-0026 (the movie step runs at the end of the pass that queued it); SPEC-0045 909 Update (the flag-107 talk)', 0, 909, ['--window', '--title', '--screenshot-at', '30', '--screenshot', os.path.join('private', 'shots', 'scen_355.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_PRESS': 'Enter@10,Enter@13', 'NEOPETS_TRACE_SCENE': '60', 'NEOPETS_DEV_SCRIPT': '1', 'NEOPETS_TRACE_SQUARE': '200,320,440,560,680', 'NEOPETS_TRACE_STICK': '800:87.5,0'}, both(has(r'SCENE tick 120 world 909 .*bars 1\.00->1\.00 cut false dialogue true '), has(r'SCENE tick 960 world 909 .*hero state [34] .*held false .*dialogue false '))),
    ("1096: the Undead Draik's fire and ice breaths each show a charge glow through the windup and then a flame (report 378)", "SPEC-0029 6.5 Beam drawing and Vector B (the charge effect from the windup's second tick) and R-0356 (effects 436 to 438, 441, 445 and 446)", 2300, 1096, [], {'NEOPETS_TRACE_BOSS': '9', 'NEOPETS_DEV_BOSS_ATTACK': 'fire breath@600,ice breath@1300', **STILL}, both(both(has(r'Undead Draik fire charge glow lit on tick'), has(r'Undead Draik fire breath flame lit')), both(has(r'Undead Draik ice charge glow lit on tick'), has(r'Undead Draik ice breath flame lit')))),
    ("1096: the Undead Draik's wind hazard carries its dust whirlwind from its spawn until its life runs out (report 386)", "SPEC-0029 6.6 Hazard appearance (effects 115 and 116); the stage switch is this build's diagnostic", 1800, 1096, [], {'NEOPETS_TRACE_BOSS': '9', 'NEOPETS_TRACE_DRAIK_STAGE': '3', 'NEOPETS_DEV_BOSS_ATTACK': 'wind@600', **STILL}, both(has(r'Undead Draik wind hazard 1 drawn at'), has(r'Undead Draik wind hazard 1 gone on tick'))),
    ("1184: a Red Juppie's use effect follows the hero as he walks off, then ends (report 389)", "SPEC-0021 Use-request gate 1a (the use effect at the hero's position); that it then goes with him is this build's reading of the user's report and pictures", 600, 1184, ['--give', '150'], {'NEOPETS_TRACE_HP': '50', 'NEOPETS_TRACE_USE': '60:150', 'NEOPETS_TRACE_USEFX': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STICK': '62:1,0;200:0,0'}, use_effect_follows),
    ("1184: a Red Juppie used from the quick panel plays its red ribbon round the hero (report 388)", "SPEC-0021 Use-request gate 1a (the use effect); key 2000 (R-0357, answered), one of the red ribbons in the user's pictures of the original", 120, 1184, ['--give', '150'], {'NEOPETS_TRACE_HP': '50', 'NEOPETS_TRACE_USE': '60:150', 'NEOPETS_TRACE_USEFX': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'USE EFFECT 2000 of item 150 at')),
    ("1184: a Purple Juppie used from the quick panel plays one blue ribbon round the hero, not three colours (report 401)", "SPEC-0021 Use-request gate 1a (the use effect); key 2003 (R-0357, answered), the blue ribbon in the user's pictures of the original (reports 388 and 401)", 120, 1184, ['--give', '149'], {'NEOPETS_TRACE_MP': '20', 'NEOPETS_TRACE_USE': '60:149', 'NEOPETS_TRACE_USEFX': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, has(r'USE EFFECT 2003 of item 149 at')),
    ("bug reports 413 and 414: Fyora's Tower's switch columns add their glow, bolt and sparkles in display space, faint as in the original, not as bright solid columns", 'SPEC-0034 4.7 (the colour scale (2r, 2g, 2b, a), As = texel x vertex x scale alpha, the blend of each leaf: here Cs x As + Cd) and SPEC-0003 Effect model particles; the GS adds on display-space bytes and clamps the modulated colour (public GS documentation); the dark reference standing in for the destination is this build\'s', 0, 1428, ['--window', '--pack', '1428', '--flag', '322', '--flag', '328', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_414.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_FX': '1', 'NEOPETS_TRACE_FXMODELS': '1', 'NEOPETS_FREECAM': '-28.58,11.21,-326.62,-1.497,0.033'}, switch_columns_add_faintly),
    ("1300: the clouds' scrolling parts write depth only where all three corners are solid, so their faded feet show what lies behind them and not a dark band (reports 403 and 404)", 'SPEC-0003 TEST (a fragment at or above 120 of 128 writes depth) and SPEC-0046 Frame order; the cut by triangle is this build\'s, as its depth prepass sees no vertex alpha', 0, 1300, ['--window', '--pack', '1300', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'scen_cloud.png')], {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_SCROLLCORE': '1'}, cloud_cores),
    ("1023: a world of the user's on Meridell Village's land brings one guardsman, who walks his own round, and none of the village's others (roadmap part 26)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 26; not in the original game)", 1500, 1023, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'land'), 'NEOPETS_TRACE_FACING': 'Guardsman', **STILL}, land_guard_walks),
    ("reed field: a conversation of the level editor's: the stick picks from a list of three, Circle answers the game's question, and each line's actions run (roadmap part 27)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 27; the two-choice prompt is SPEC-0022 G7's, the list is this build's own)", 800, 909, [], {'NEOPETS_REED_FIELD': '1', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'talk'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_NOTALK': '1', 'NEOPETS_TRACE_NOBOX': '1', 'NEOPETS_TRACE_SQUARE': '60,240,400', 'NEOPETS_TRACE_STICK': '150:-87.5,0;160:0,0', 'NEOPETS_TRACE_ATTACK': '560', **STILL}, talk_picks),
    ("Strafe lock-on mod: holding L2 locks the skeleton nearest the middle of the view, the hero strafes round it facing it with the camera behind him, a quick second press moves to the next, and it drops when killed", "this build's own mod (neopets-sim lock_on.rs; play.rs lock_on_step; SPEC-0040 Behavior 20's candidate test, SPEC-0033 Behavior 4 item 9's strafe)", 1100, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'lockon'), 'NEOPETS_LOCK_ON': '1', 'NEOPETS_TRACE_LOCKON': '1', 'NEOPETS_TRACE_L2': '200-500,530-700,800-900', 'NEOPETS_TRACE_STICK': '260:0,0.7;480:0,0', 'NEOPETS_TRACE_KILL': '860', **STILL}, lock_on_held),
    ("Strafe lock-on mod: the lock drops when the enemy is more than 35 away", "this build's own mod (neopets-sim lock_on.rs KEEP_RANGE)", 400, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'lockon'), 'NEOPETS_LOCK_ON': '1', 'NEOPETS_TRACE_LOCKON': '1', 'NEOPETS_TRACE_L2': '200-300', 'NEOPETS_TRACE_PLACE': '250:0,-45', **STILL}, lock_on_far),
    ("Strafe lock-on mod: the attack swings at the locked enemy while L2 holds the lock (user report 444)", "this build's own mod (play.rs attack_may_start; the game's strafe takes no attack, SPEC-0036's states 1 to 6)", 650, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'lockon'), 'NEOPETS_LOCK_ON': '1', 'NEOPETS_TRACE_LOCKON': '1', 'NEOPETS_TRACE_L2': '200-600', 'NEOPETS_TRACE_STICK': '260:0.7,0;400:0,0', 'NEOPETS_TRACE_ATTACK': '300,350,450,500', 'NEOPETS_TRACE_GIVE': '5:98:1', **STILL}, lock_on_attack),
    ("bug report 445: in the Arena District (1350) a Minion Magician that wakes facing the town wall stops at it, not flying through to fight from behind it",
     "this build's own (contact::flyer_walls; the original holds a flyer only by its flying mesh, SPEC-0056, and 1350 has none); the decloak travel, SPEC-0064",
     700, 1350, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'r445'), 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1',
                     'NEOPETS_TRACE_PLACE': '5:84.0,-525.7;200:88.3,-535.5', 'NEOPETS_TRACE_CHARS': 'every:10', 'NEOPETS_TRACE_FLY': '1'}, magician_wall),
    ("Strafe lock-on mod off: the same presses lock nothing", "this build's own mod, off by default", 1100, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'lockon'), 'NEOPETS_TRACE_LOCKON': '1', 'NEOPETS_TRACE_L2': '200-500,530-700,800-900,1000-1080', 'NEOPETS_TRACE_STICK': '260:0,0.7;480:0,0', **STILL}, lock_on_off),
    ("an arena of the user's: three waves of spawned skeletons, cleared in turn with their drops, and gone for good after the hero leaves and comes back (roadmap part 28)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 28; the enemies are the game's own characters, summoned into agro as SPEC-0029 Behavior 31's start)", 900, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'waves'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_KILL': ','.join(str(t) for t in range(150, 800, 25)), **STILL}, waves_cleared),
    ("1023: the racetrack's way in is the house's wooden door, with no flowers along its path and no signpost (reports 367, 368 and 377)", "this build's own Whinny races mod (play/race.rs; not in the original game)", 20, 1023, [], {'NEOPETS_WHINNY_RACES': '1', 'NEOPETS_TRACE_EDITS': '1'}, both(has(r'level edits of 1023: .*scenery near of 1066 3\b'), both(has(r'level edits of 1023: .*scenery piece of 1023 11\b'), lacks(r'level edits of 1023: .*scenery near of 934')))),
    # The racetrack is no disc world, so a trace can't start in it: the hero starts at the way in's door in Meridell
    # and Square takes him through.
    ("a shop of the user's: potions bought at twice their price, refused without enough NeoPoints, a stock of two sold out, its bought events, and shut once its keeper fell (roadmap part 30)", "SPEC-0050 sections 3, 5 and 8 (the Buy prompt, the price multiplier, take or copy); the shop box, stock and keeper are this build's own level editor (docs/EDITOR-ROADMAP.md part 30)", 700, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'shop'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_BUY': '1', 'NEOPETS_TRACE_SQUARE': '200,260,460,520,640', 'NEOPETS_TRACE_KILL': '580', **STILL}, shop_sells),
    ("a cutscene of the user's: the bars, fades, a camera looking at a character, a walk, a named animation, a shake and a hand-keyed track looking at another, each when the runner lets it (roadmap part 31)", "SPEC-0052 (fades, the bars, camera tracks), SPEC-0027 (scripted cameras, shake) and SPEC-0030 (walks); the timeline, looks at added things and hand-keyed tracks are this build's own level editor (docs/EDITOR-ROADMAP.md part 31)", 1200, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'cutscene'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_EYE': '1', **STILL}, cutscene_runs),
    ("editor terrain: each brush sculpts where it is held, a rock stands on the raised ground, a stroke undone and done again, the ground read back from its land file, and the hero stopped by a slope too steep and walking up a gentle one (roadmap part 32)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 32; Unity's Paint Terrain tools, not the game's); the slope limit is SPEC-0033 Behavior 50's walkable ground", 0, 91000, ['--level-script', 'terrain'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'terrain')}, terrain_sculpted),
    ("editor timeline: an event's actions as keys in time, the preview's camera, bars and walk at a time, and a key moved (roadmap part 31)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 31; Unity's Timeline, not the game's)", 0, 91000, ['--level-script', 'timeline'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'timeline')}, timeline_moves),
    ("ground textures of the user's: the texture brush paints a layer of a floor look and one of a disc world's ground texture over it with a soft edge between them, erases, undoes and takes them away with the floor's look, a paint takes another world's texture, and all are read back from the files (roadmap part 40)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 40; Unity's Paint Texture, not the game's); the textures are the disc worlds' material groups' (SPEC-0003 textures, SPEC-0004 scene leaves' groups)", 0, 91000, ['--level-script', 'grounds'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'grounds')}, grounds_painted),
    ("editor plants: the brush fills its circle to its density and no more, erasing takes them and their piece away, and the world's file keeps what is painted (roadmap part 36)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 36; Unity's Paint Trees, with the game's own plants, SPEC-0060)", 0, 91000, ['--level-script', 'plants'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'plants')}, plants_painted),
    ("skies, lights and water of the user's: a world with a disc world's sky (its dome and its haze's colour), its own sun and ambient lighting the hero (slots 0 and 1) and the ground, flowing water, and a light zone the hero takes his light from while inside it (roadmap part 52)", "SPEC-0046 Sky domes (the dome by the area's row; the end-of-frame haze over the sky), Character lights and Light slots and the lit draw (slots 0 and 1, the 5 percent ease), Level water (UV mode 2 scroll, SPEC-0003); the sun on the ground, the light zone and the flow are this build's own level editor (docs/EDITOR-ROADMAP.md part 52)", 0, 91000, ['--level-script', 'skies'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'skies'), 'NEOPETS_TRACE_LIGHTS': '1'}, skies_lit),
    ("effects of the user's: a running fire in the editor's view and in play, an off one, an event that stops it, starts the other and plays a once burst, and one that starts it again and moves it to a point (roadmap part 38)", "SPEC-0034 sections 6 and 2.2 (the placed records' objects, started again when their emitters run out; the definitions), SPEC-0030 section 2 rows 5 and 6 (StopEffect, StartEffect); the effect piece and its actions are this build's own level editor (docs/EDITOR-ROADMAP.md part 38)", 0, 91000, ['--level-script', 'effects'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'effects')}, effects_traced),
    ("navigation mesh of the user's: a walled maze's meshes made from its solids, a hill and a ramp onto a box, the route round the walls, and Lucy walking it through both gaps, over the hill, never in a wall, then up the ramp onto the box (roadmap part 42)", "the mesh is this build's own, made from the user's pieces (docs/EDITOR-ROADMAP.md part 42); the walking on it is SPEC-0056 (navigation step, route table, confinement) and SPEC-0018 (the mesh's form)", 0, 91000, ['--level-script', 'navmesh'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'navmesh')}, navmesh_walked),
    ("music and sounds of the user's: the world's music, a music zone's and a silent one's as the hero is put in them, an event's music for a while and the world's back, stingers by the game's rules, sounds from the main bank and another, a loop on and off, and a point's own loop stopped and brought back (roadmap part 41)", "SPEC-0009 (music rows, the bank fades and stop rows, stingers: one at a time, stinger 4's 40 s); SPEC-0031 (sound slots, keep-alive voices, KillSound); the music zones, the music and loop actions and the banks named are this build's own level editor (docs/EDITOR-ROADMAP.md part 41)", 1800, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'music'), 'NEOPETS_TRACE_MUSIC': '1', 'NEOPETS_TRACE_VOICES': '1', 'NEOPETS_TRACE_PLACE': '500:0,40;800:0,80;1100:0,0;1300:0,-40;1450:0,0', **STILL}, music_traced),
    ("editor sound list: sounds named and kept, the Sounds folder's tiles with the names, one named from its search box, one played with its bank read from the disc, an event's sound actions shown with the names, and a music zone's settings (roadmap part 41)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 41; the sounds are SPEC-0031's sound blocks, the names the user's own)", 0, 91000, ['--level-script', 'sounds'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'sounds')}, sounds_named),
    ("editor groups and layers: the Hierarchy's groups as a tree, rows dragged into and out of them, eye and lock (the hidden skeleton still there in play), a search by words, a group made, deleted, taken away and renamed in place, with undo, the solids' layer hidden, a group folded, and the file's group and editor lines (roadmap part 43)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 43; Unity's Hierarchy parents, visibility, picking and search, and its Layers menu; nothing of it is the game's)", 0, 91000, ['--level-script', 'groups'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'groups')}, groups_checked),
    ("editor asset browser: a search in every folder, Solid and World filters, the Recent folder kept in the settings file, a tile dragged in with its ghost, and Stamp placing copies (roadmap part 44)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 44; Unity's Project search, not the game's)", 0, 91000, ['--level-script', 'browser'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'browser')}, browser_checked),
    ("quests of the user's: a three-step quest from its start to its reward, each step's rewards as it is passed and the quest's at the end, the journal's rows and the map's markers, a side quest beside it, the flag browser's lists and notes, and a quest made in the editor (roadmap part 49)", "this build's own quests (docs/EDITOR-ROADMAP.md part 49), shown in the game's journal and map pages as SPEC-0035 section 14.3 and SPEC-0051 section 2 show the game's own (row kinds, marker kinds); the flags' glosses are SPEC-0049's quest rows read from the disc", 0, 91000, ['--level-script', 'quests'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'quests'), 'NEOPETS_TRACE_EVENTS': '1'}, quests_traced),
    ("a campaign of the user's: its world's map picture taken in play and its map page with its icons, then the title's New Game choosing it and starting in its first world at its point with its flag, value, items and Neopoints, an area exit walked into to its second world's point, and the credits rolled with its lines first (roadmap part 51)", "SPEC-0051 sections 1 and 4 (the map page: its picture, marker and icons), SPEC-0035 section 5 (the title's New Game), SPEC-0006 Doors (the door trip's fades), SPEC-0026 (the credits roll); the campaign, its file, the map picture taken by the app and the area exits are this build's own (docs/EDITOR-ROADMAP.md part 51)", 0, 91000, ['--level-script', 'campaign'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'campaign')}, campaign_played),
    ("editor play-test: Play here and from a point, the panel's watch and log, an event fired by hand, a click on its God, fly, and Reset level (roadmap part 37)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 37; Unity's Play mode with a debug panel)", 0, 91000, ['--level-script', 'playtest'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'playtest')}, playtest_checked),
    ("reed field: the trunk of a pine the level editor painted stops the hero (roadmap part 36)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 36); the trunk is SPEC-0018 Tree trunks' for a key-4 tree (SPEC-0060)", 300, 909, [], {'NEOPETS_REED_FIELD': '1', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'trees'), 'NEOPETS_TRACE_PUSH': '0,40', 'NEOPETS_TRACE_GOD': '1'}, stops_short_of(13.4)),
    # Seed 2: with seed 1 a reed beside it drops something on the same tick, and the trace keeps a tick's last drop only.
    ("reed field: a coin bush the level editor painted is cut by a sword swing and drops (roadmap part 36)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 36); the cut and its drop are SPEC-0060 Behavior 4's for a key-33 bush", 200, 909, ['--seed', '2'], {'NEOPETS_REED_FIELD': '1', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'bush'), 'NEOPETS_TRACE_GIVE': '5:101:1', 'NEOPETS_TRACE_USE': '8:101', 'NEOPETS_TRACE_PRESSES': '40,80,120', **STILL}, has(r'bush cut at -?0\.0,5\.0: drop \[\d')),
    ("editor prefabs: pieces copied as text and pasted into another world, a prefab saved and placed there, each copy's talk, walk and go naming its own pieces, a box cut and pasted elsewhere, and the world exported to one file and brought in again as a new world (roadmap part 33)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 33; Unity's copy and paste, prefabs and exported packages, not the game's)", 0, 91000, ['--level-script', 'prefab'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'prefab')}, prefab_pasted),
    ("hazards of the user's: spikes every half second, a poison cloud once, a vent's bursts, lava's death and the respawn at the checkpoint, a kill that stands the hero on a point a second later, a died event that spares him, and a swinging log (roadmap part 34)", "SPEC-0057 Behavior 1A (the trigger callbacks' runs), 5A and 5B (vents and timed hazards), SPEC-0055 sections 5 and 8A (the death callback, deadly ground and its respawn), SPEC-0036 (statuses); the hazard piece, cycle and swing are this build's own level editor (docs/EDITOR-ROADMAP.md part 34)", 1500, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'hazard'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'}, hazards_hurt),
    ("script logic of the user's: two meanwhile lanes beside the main actions, a repeat, ifs on hp hero, hero, time, near, movie and chance with an else, leave areas walked out of but not left by a drop, a guard entering an area, a hit area struck once an attack, and the game's numbers in a text (roadmap part 35)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 35); `hero` tests SPEC-0053's active hero, `movie` SPEC-0026's played words (HasMoviePlayed), `hit` the hero's melee window (SPEC-0036 Hit detection), shots and Mote powers", 900, 909, ['--give', '100'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'logic'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_ATTACK': '300,420,540,660'}, script_logic),
    ("editor grid: drags with Snap on land on the grid, a quarter turn, several picked set at once, lined up, spaced out, copied in a row and measured (roadmap part 29)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 29; Unity's grid snapping and Align, not the game's)", 0, 91000, ['--level-script', 'grid'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'grid')}, grid_arranged),
    # The racetrack a player with no copy of their own gets is the shipped one (play/racetrack.txt, the user's edit of
    # 2026-12-12, with its model of 1096); "path snow 2" is the finish line and the Crokabek Shoot's line.
    ("racetrack: the shipped racetrack (the user's edit) loads with a white finish line across the track, every rock a whole boulder, and the way out the house's door (reports 369, 370, 371 and 385)", "this build's own Whinny races mod (play/race.rs; not in the original game)", 600, 1023, ['--start', '279,323.8,40'], {'NEOPETS_WHINNY_RACES': '1', 'NEOPETS_TRACE_EDITS': '1', 'NEOPETS_TRACE_SQUARE': '120,180,240', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'crokabek'), **STILL}, both(both(has(r'level edits of 92000: .*model of 1096 1\b'), has(r'level edits of 92000: .*path snow 2\b')), both(has(r'level edits of 92000: .*scenery near of 934 \d{3}'), both(has(r'level edits of 92000: .*scenery piece of 1023 11\b'), lacks(r'level edits of 92000: .*scenery piece of (?!1023 11\b)'))))),
    ("racetrack: the user's own copy of it, saved by the editor once its pieces changed, is the racetrack the game loads, not the mod's (report 396)", "this build's own Whinny races mod (play/race.rs) and level editor (level_editor.rs racetrack_edits)", 600, 1023, ['--start', '279,323.8,40'], {'NEOPETS_WHINNY_RACES': '1', 'NEOPETS_TRACE_EDITS': '1', 'NEOPETS_TRACE_SQUARE': '120,180,240', 'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'racetrack'), **STILL}, both(has(r'level edits of 92000: character 1, other 1, path dirt 1, path snow 1\s*\n'), lacks(r'level edits of 92000: .*scenery'))),
    ("racetrack: the Crokabek Shoot refuses Tor alone and Roberta without her wand, then Tor hands over, her shots at the sight hit enough of round 1's ten Crokabeks and Swamp Crokabeks to go on, and Triangle stops with Tor back and the score's NP paid (the user's request)", "this build's own minigame in the Whinny races mod (play/gallery.rs, neopets-sim gallery.rs; not in the original game); the birds are the disc's Crokabek and Swamp Crokabek records with SPEC-0065's flying (103) and knock-down (76) animations; the swap mode SPEC-0053; the wand gate SPEC-0033 Behavior 1A", 0, 92000, ['--level-script', 'crokabek'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'crokabek'), 'NEOPETS_WHINNY_RACES': '1', 'NEOPETS_GALLERY_AIM': '0.4', 'NEOPETS_TRACE_GALLERY': '1'}, crokabek_shoot),
    ("1122: after a throw puts the camera up in the ceiling, it comes back down to the hero instead of staying on the floor above (report 397)", "SPEC-0027 Ground clearance, with this build's rule for a floor above the hero (camera.rs clear_ground)", 90, 1122, ['--start', '3.3,-195.4,-40'], {'NEOPETS_EYE_AT': '30:0.42,-25.38,-196.24', 'NEOPETS_TRACE_EYE': '30'}, both(has(r'EYE 30 pack 1122 hero [^\n]* eye -?[\d.]+,-2[0-9]\.'), has(r'EYE 60 pack 1122 hero [^\n]* eye -?[\d.]+,-4[0-6]\.'))),
    ("1122: each wave's Minions come at the hero, seen, as their region arrives, not only when he walks to their places (report 398)", "SPEC-0043 1122 trigger 5 and Update (each wave's LoadRegion, SetAI_Agro and DisableInvisibility); this build's hold for an entity not bound yet (play.rs pending_agro)", 1500, 1122, ['--flag', '31', '--start', ' -8,-140,-40', '--trace-to', ' -8,-127'], {'NEOPETS_TRACE_AGRO': '1', 'NEOPETS_TRACE_KILL': '1200', 'NEOPETS_TRACE_CHARS': '1450'}, both(has(r'held SetAI_Agro true DisableInvisibility true for entity 11 of 1122 run on tick \d+'), has(r'char Minion Brute 1122 entity Some\(14\) [^\n]* visible true'))),
    ("1122: the Faerie Sisters' health bars stack, each her own, three at most (report 399)", "this build's own stacked bars (hud.rs BarStack) over SPEC-0023 section 10's monster bar", 120, 1122, ['--flag', '31'], {'NEOPETS_ARM_BARS': '60'}, has(r'monster bars on tick 64: (Vanity|Spite|Malice) with \["(Vanity|Spite|Malice)", "(Vanity|Spite|Malice)"\] stacked above it')),
    ("1230: other monsters' bars stack only with the Mods page's Stacked health bars on (report 399)", "this build's own stacked bars mod (mod_manager.rs stacked_bars)", 40, 1230, [], {'NEOPETS_ARM_BARS': '30', 'NEOPETS_STACKED_BARS': '1'}, has(r'monster bars on tick 34: \w+ with \["Crokabek", "Crokabek"\] stacked above it')),
    ("1230: without the mod a Crokabek's bar replaces the last as the original's does (report 399)", "SPEC-0023 section 10 (one monster bar)", 40, 1230, [], {'NEOPETS_ARM_BARS': '30'}, has(r'monster bars on tick 34: \w+ with \[\] stacked above it')),
    ("minigames of the user's: the 758 prize wheel won and cashed out, a time trial, a find game, targets, a delivery and a timed arena, each from its start to its prize (roadmap part 39)", "SPEC-0059 section 2 (the prize wheel's fee, prompts, light show, pattern, spin, result, round step and pay-outs) and section 5 (the trial's clock), SPEC-0023 section 31 (the HUD timer); the find game, targets and delivery are this build's own, after SPEC-0059 sections 6 and 7 (docs/EDITOR-ROADMAP.md part 39)", 4800, 909, ['--give', '100'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'minigames'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NO': '2', 'NEOPETS_TRACE_ATTACK': ','.join(str(t) for t in range(1550, 2400, 60)), 'NEOPETS_TRACE_KILL': ','.join(str(t) for t in range(100, 4800, 20))}, minigames_played),
    ("the hero, the party and Motes of the user's: Motes equipped (one not held, one with no weapon), tests of the words' elements, a switch refused by the swap mode, the mode freed and a switch that holds the actions after it, no request for the hero played, the mode locked, charges added and used up, a cure's used event and a use taken by a used ... instead event (roadmap part 47)", "SPEC-0053 3.2 to 3.4 (SwitchHero, the swap modes, the level script threads held while a swap runs) and Rule M (a new game's mode 0); SPEC-0021 Second quick panel steps 12 to 16 (the Mote picker's equip), Mote charge and Use-request gate items 2 and 3; this build's own level editor (docs/EDITOR-ROADMAP.md part 47)", 560, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'party'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_USE': '150:54,170:54,470:51,490:51'}, party_played),
    ("element gates of the user's: Tor's swing with a Rock Mote bounces off a water gate, and with a Water Mote breaks it (roadmap part 47)", "SPEC-0048 Break routes step 2 (the element gate: the class against the weapon word's Mote kind, the mismatch's recoil); SPEC-0021 Mote element kinds; this build's own level editor (docs/EDITOR-ROADMAP.md part 47)", 0, 0, ['--level-script', 'gate'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'gate'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_BREAK': '1'}, gate_passed),
    ("climbing of the user's: a ladder walked into, climbed and climbed off onto the box behind it (roadmap part 46)", "SPEC-0033 sections 13 and 22 (the ladder grab, its rungs and the top exit); the piece and its face and top records (SPEC-0006 type 10, kind -3) are this build's own level editor (docs/EDITOR-ROADMAP.md part 46)", 260, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_CLIMB': '1', 'NEOPETS_TRACE_FACE': '9:0,10', 'NEOPETS_TRACE_STICK': '10:1,0;175:0,0'}, user_ladder_climbed),
    ("climbing of the user's: a jump hangs from a ledge, the hero shimmies both ways and onto the joined ledge, and pulls up onto its block (roadmap part 46)", "SPEC-0033 sections 49, 51 and 51A (the edge offer, the in-air ledge chooser, the hang's shimmy and hand-off to the linked edge, the pull-up); the piece and its frame records (SPEC-0018 Climb and hang data, linked end to end) are this build's own level editor (docs/EDITOR-ROADMAP.md part 46)", 600, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '10:30,5', 'NEOPETS_TRACE_FACE': '10:30,20', 'NEOPETS_TRACE_STICK': '11:1,0;30:0,-1;100:0,1;400:-;490:0,0', 'NEOPETS_TRACE_TOWARD': '400:38,30', 'NEOPETS_TRACE_CROSS': '22'}, user_ledge_shimmied),
    ("climbing of the user's: walking slowly off a ledge's block drops the hero over its edge into the hang (roadmap part 46)", "SPEC-0033 section 49 (the ledge-drop edge test) and state 37 into state 30 (section 51A); the piece and its frame record are this build's own level editor (docs/EDITOR-ROADMAP.md part 46), its solid box left out of the hero's push while he is on the ledge (this build's choice)", 260, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '10:30,12', 'NEOPETS_TRACE_FACE': '10:30,-10', 'NEOPETS_TRACE_STICK': '11:-0.3,0;150:0,0'}, user_ledge_dropped),
    ("climbing of the user's: a climbing wall walked into, climbed and climbed over onto its top (roadmap part 46)", "SPEC-0033 sections 22A and 51 (the wall-panel grab and state 21: the climb, the top-edge hang and the climb over); the piece and its face and top records (SPEC-0006 type 10, kind -2) are this build's own level editor (docs/EDITOR-ROADMAP.md part 46)", 340, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_CLIMB': '1', 'NEOPETS_TRACE_PLACE': '10:60,5', 'NEOPETS_TRACE_FACE': '10:60,20', 'NEOPETS_TRACE_STICK': '11:1,0.05;212:0,0'}, user_wall_climbed),
    ("climbing of the user's: a jump takes hold of a grab line, he slides to its end and lets go (roadmap part 46)", "SPEC-0033 section 9 (state 28: the grab point's reach, the slide and the let go at its end); the piece and its line are this build's own level editor (docs/EDITOR-ROADMAP.md part 46)", 140, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': '10:90,0', 'NEOPETS_TRACE_FACE': '10:90,20', 'NEOPETS_TRACE_STICK': '11:1,0;40:0,0', 'NEOPETS_TRACE_CROSS': '25'}, user_line_slid),
    ("climbing of the user's: the Rope Gun fired at an anchor reels the hero across a gap, and he lets go onto the far platform (roadmap part 46)", "SPEC-0036 Right-stick aim mode, SPEC-0033 State 27 (the reel and the hang, phase 4) and its Let go (SPEC-0022 label 20); the anchor (an aim target) is this build's own level editor (docs/EDITOR-ROADMAP.md part 46)", 420, 909, ['--give', '36'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_PLACE': '10:120,2', 'NEOPETS_TRACE_FACE': '10:120,20', 'NEOPETS_TRACE_ROPE': '0@100', 'NEOPETS_TRACE_SQUARE': '330'}, user_rope_across),
    ("climbing of the user's: a jump hangs from a climbing ceiling, he moves along it hand over hand and lets go (roadmap part 46)", "SPEC-0033 section 22A (the ceiling-panel grab), state 21 sub-modes 18 and 4 and Stop Climbing (section 51); the piece and its record (SPEC-0006 type 10, kind -2, normal down) are this build's own level editor (docs/EDITOR-ROADMAP.md part 46)", 200, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'climbing'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_CLIMB': '1', 'NEOPETS_TRACE_PLACE': '10:150,9,0,0', 'NEOPETS_TRACE_FACE': '10:150,20', 'NEOPETS_TRACE_STICK': '11:0,0;60:1,0;95:0,0', 'NEOPETS_TRACE_CROSS': '20', 'NEOPETS_TRACE_SQUARE': '110'}, user_ceiling_crossed),
    ("movers of the user's: the hero carried on a sliding platform, a lift up and down, a turntable and a swinging plank, and a gate an event opens (roadmap part 45)", "SPEC-0040 item 6b (the platform constraint on the hero); the movers, their slide, turn and swing motions and their rigid carry (round a turn too) are this build's own level editor (docs/EDITOR-ROADMAP.md part 45; the game moves its own platforms by their objects' clips)", 3300, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'movers'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_MOVERS': '1'}, movers_ridden),
    ("animated models of the user's: an added disc model looping its own clip carries the hero standing on it (roadmap part 45)", "SPEC-0028 section 7.1 (the object clip's states and per-tick update, LoopAnim, played on an added copy of a disc object), SPEC-0018 (the riding carry) and SPEC-0040 item 6b; the animate action's words are this build's own level editor (docs/EDITOR-ROADMAP.md part 45)", 0, 91001, ['--level-script', 'movers-clip'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'movers')}, clip_ridden),
    ("co-op and online with edits: the joiner plays the host's level files and player 2 sets off its events (roadmap part 57)", "this build's own (docs/EDITOR-ROADMAP.md part 57, docs/MULTIPLAYER.md): the host's level files over the session, the events run once on the host by any player's walk, their actions shown on the joiner", 0, 909, ['--net-pair', 'coop_host', 'coop_join'], {}, coop_edits),
    ("petpets of the user's: a wild petpet fed joins as kind 0 (petpet trigger and tests), comes back where it ate once the live petpet is gone and is kept off while its type is the hero's; a shrine's two Mortogs chased into its zone hold and win it (roadmap part 54)", "SPEC-0047 Acquisition (feeding, joining, Return after leaving, no placed character of the live petpet's type), Script query (GetPlayerPetPetType for the petpet test); SPEC-0041 module 1363's thread M, SPEC-0029 Behavior 3 and SPEC-0030 rows 83 to 85 for the shrine (the zone, the odd-rise widening, won at the count); the trigger, the tests and the piece are this build's (docs/EDITOR-ROADMAP.md part 54)", 1300, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'petpets'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_PLACE': '30:0,22;900:40,0', 'NEOPETS_TRACE_WILD': '200', 'NEOPETS_TRACE_GIVE': '5:150:5', 'NEOPETS_TRACE_PETGONE': '600', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_QUIT': '1200'}, petpets_kept),
    ("treasure of the user's: a Treasure Map picked up, its dig site dug for 37 NP, pickups gone after leaving and coming back (a second Red Negg kept off), all back after a new game (roadmap part 48)", "SPEC-0051 section 10 (the dig: the second tick in the sphere with the map held, the hero at P - 2.2 D, the sequence and its reward, dug once), SPEC-0021 (the map add and cue 159, the region-load vetoes and the once-per-area items); the pickups kept in the saved game are this build's own (docs/EDITOR-ROADMAP.md part 48)", 1200, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'treasure'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_PLACE': '30:20,0;60:0,27.5;600:-20,20;720:-20,0;840:60,-60;960:0,27.5', 'NEOPETS_TRACE_QUIT': '1050', **STILL}, treasure_kept),
    ("HUD, signs and books of the user's: a screen message, prompts one a row, a red count-down clock and the boss bar on an added enemy, a plain sign and a disc signpost with the user's words examined, a book station's book read, a press area run by Square, and each taken off (roadmap part 50)", "SPEC-0023 sections 10 (the monster bar), 30 and 33 (the prompt captions and icons) and 31 (the HUD timer, SetTimerColor); SPEC-0030 row 97 (the screen message's font and colour); SPEC-0035 section 6.1 (book stations, Read Book and the reader); the Examine prompt is label 3 of table 13; the sign, press, bar, message and prompt words, the plain board, the message's place and the one-a-row rule are this build's own level editor (docs/EDITOR-ROADMAP.md part 50)", 0, 91000, ['--level-script', 'story'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'story'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_SIGNS': '1'}, story_told),
    ("puzzles of the user's: a block pushed onto a plate, a switch struck, a statue turned and the gate they open walked through (roadmap part 53)", "SPEC-0048 Movable blocks (the grab, the push of L = 0.5 S, the footprint step with the block's room as its patch) and its moving-rectangle volume contacts (kind 4: the hero's and a block's), SPEC-0041 1353 (the statue's turn, its hold and its test vector: 270 is on after two presses); the pieces, the switches' gate and its mover are this build's own level editor (docs/EDITOR-ROADMAP.md part 53)", 1500, 909, ['--give', '98'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'puzzles'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_BLOCK': '1', 'NEOPETS_TRACE_PUZZLES': '1', 'NEOPETS_TRACE_PLACE': '10:0,19;140:0,7.8;700:6,2.6;800:-6,2.3;1150:0,19', 'NEOPETS_TRACE_FACE': '10:0,30;140:0,10;700:6,4;800:-6,4;1150:0,30', 'NEOPETS_TRACE_STICK': '12:1,0;120:0,0;170:1,0;600:0,0;1160:1,0;1300:0,0', 'NEOPETS_TRACE_SQUARE': '160,640,820,900', 'NEOPETS_TRACE_ATTACK': '720'}, puzzles_solved),
    ("building kits of the user's: the hero walks into a house of one disc world's kit pieces through its door gap and is stopped by its back and side walls inside, and by a wall from outside (roadmap part 56)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 56; the kit pieces are a disc world's scenery grouped by their shapes, each made solid by a box round it: not in the original game)", 900, 909, [], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'kits'), 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_PLACE': f"30:0,-14;630:{-kit_house()[1]['side_out'] - 8:.2f},0", 'NEOPETS_TRACE_TOWARD': '31:0,40;330:40,0'}, kit_house_walked),
    ("building kits in the editor: the Project's kits read, a kit wall snapping end to end, corner to corner after a quarter turn, back after a small drag and not with kit snapping off, and one placed from the Walls folder solid and square (roadmap part 56)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 56; the kits, their snap points and the snapping are this build's own)", 0, 91001, ['--level-script', 'kits'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'kits')}, kits_snapped),
    ("wave events said plainly (roadmap part 63): the trigger button offers each wave and one wave (at first the spawner's last), and the event is written so", "this build's own level editor (docs/EDITOR-ROADMAP.md part 63; a spawner's waves are SPEC-0029's)", 0, 91000, ['--level-script', 'wave_events'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'wave_events')}, waves_said),
    ("townsfolk who stay (roadmap part 62): Sir Aldwin brought with his own ways stands at his place with own stay, keeps within 5 with own stay 5, and an event that walks him off sends him home; Oscar standing on Bogshot's land keeps his own talk", "the game's townsfolk (SPEC-0056: the standing code 0, the greeting and the wander) and their talk (SPEC-0022) on the game's land (SPEC-0018); own stay and the home action are this build's own level editor (docs/EDITOR-ROADMAP.md part 62)", 0, 91001, ['--level-script', 'stay'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'stay'), 'NEOPETS_TRACE_EVENTS': '1'}, stay_kept),
    ("the File menu: a version kept of a world as it was found, Save keeping another, the changed mark, Revert to saved and an older version brought back, Save as a new world, and Open going to a game world with the editor open there; the Worlds folders listing them (roadmap part 64)", "this build's own level editor (docs/LEVEL-EDITOR.md part 64, as Unity's File menu; not the game's)", 0, 91000, ['--level-script', 'files'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'files'), 'NEOPETS_NO_MOVIES': '1'}, files_saved_and_opened),
    ("names for things (roadmap part 71): the disc's things named and tagged from the command line, found by name and tag in the catalogue (and as JSON), the models not named yet with their contact sheet pages, and in the editor the Project's tiles showing the names, its search finding them, one renamed from its search box and a name set while it is open shown", "this build's own level editor and tools (docs/EDITOR-ROADMAP.md part 71; the names are the user's own, kept in names.txt; nothing of it is the game's)", 0, 909, ['--level-script', 'names'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'names'), 'NEOPETS_NO_MOVIES': '1'}, names_checked),
    ("player bot (roadmap part 75): --level-playtest finishes the quest of part 58's rebuild of Meridell Village headless (talks, the three pieces, the bandits' two waves), a copy whose step 1 nothing moves on reports being stuck with why and a picture from above, goals a world lacks refused, and the script's playtest reaching a point", "this build's own test tool (docs/EDITOR-ROADMAP.md part 75; the bot plays with the game's rules and buttons, its planning reads the level's file, nothing of it is the game's)", 0, 91002, ['--level-script', 'playbot'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'playbot'), 'NEOPETS_NO_MOVIES': '1'}, playbot_checked),
    ("favourites and copies of the level's own things: a placed object and a scenery piece of Meridell Village each in the Inspector's Model section with their name, world and size, put in Favourites, saved together as a prefab, copied to the clipboard and duplicated, a kit wall's duplicate solid by its box (report 405)", "this build's own level editor (docs/LEVEL-EDITOR.md parts 25, 33 and 56; the favourites, prefabs and copies are this build's own)", 0, 1023, ['--level-script', 'r405'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'r405'), 'NEOPETS_NO_MOVIES': '1'}, favourites_and_copies),
    ("level operations (roadmap part 67): a world changed by a batch of typed operations (a character, an item, an event with its actions, a set field, a move, a turn, a name, a quest with its steps, a deletion) with the file's other lines and comment kept; a failing batch leaving the file byte for byte; and in the open editor a batch from outside and one from the script each one undo step", "this build's own level tools (docs/EDITOR-ROADMAP.md part 67, docs/LEVEL-AI.md; nothing of it is the game's)", 0, 91000, ['--level-op', 'level_ops'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'level_ops')}, level_ops_checked),
    ("rocks in the editor's kits: the Project's Rocks folder lists a world's rocks and boulders, and a boulder put past a kit wall's end neither snaps nor is snapped to (report 395)", "this build's own level editor (docs/EDITOR-ROADMAP.md part 56; which pieces are rocks is this build's own grouping by shape and picture)", 0, 91001, ['--level-script', 'rocks'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'rocks')}, rocks_lie),
    ("enemies on a land's open ground (roadmap part 61): a spawner on Meridell Village's grass that no walking mesh holds brings two bandits that come at the hero, one over the inn brings four that all reach him in its yard (none inside its walls), and god mode puts the hero back on the road from the river", "the game's enemies (SPEC-0029, SPEC-0038 and SPEC-0056: their walk on the walking mesh, and with no mesh straight at the goal) on the game's land (SPEC-0018); the spawn places on open ground in the hero's sight, the way off the mesh round what blocks it and god mode's dry ground are this build's own level editor (docs/EDITOR-ROADMAP.md part 61)", 0, 91000, ['--level-script', 'open_ground'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'open_ground'), 'NEOPETS_TRACE_EVENTS': '1'}, open_ground_fought),
    ("shops brought in (roadmap part 60): Fyora's Palace Gardens' land made into a world of the user's with its two stalls' stock at the game's prices in shop pieces, and a Red Juppie bought from it", "the game's shops (SPEC-0050 section 8: a shop's stock is its world's items for sale; section 3: the Buy prompt and its rules; section 10: the act 2 stalls of pack 1300) in this build's own level editor (docs/EDITOR-ROADMAP.md part 60; the shop pieces round the stock and their keepers are this build's own)", 0, 91000, ['--level-script', 'shop_import'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'shop_import'), 'NEOPETS_TRACE_EVENTS': '1'}, shop_imported),
    ("the land's doors (roadmap part 59): a door piece that is Meridell Village's inn door and an event's landdoor take the hero into the inn and a house by the land's own door script, and their ways out bring him back to those doors in the user's world", "the game's doors (SPEC-0006 Doors: the registered teleport callback and its context; Interior entry and leaving) in this build's own level editor (docs/EDITOR-ROADMAP.md part 59; coming back out at the land's door is this build's own, as the land's script doesn't run in a user's world)", 0, 91000, ['--level-script', 'land_doors'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'land_doors'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_START_FLAGS': '136'}, land_doors_taken),
    ("rebuild a world (roadmap part 58): Meridell Village's land and townsfolk with a stall, a three-step quest, a conversation with a choice, an arrival cutscene and two waves of bandits, all made in the editor's files, played through from the editor to the quest's end", "this build's own level editor (docs/EDITOR-ROADMAP.md part 58) on the game's own land and characters (SPEC-0006, SPEC-0018, SPEC-0028), its Buy prompt and rules (SPEC-0050 section 3), its two-choice question (SPEC-0022 G7), its enemies (SPEC-0029)", 0, 91000, ['--level-script', 'rebuild'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'rebuild'), 'NEOPETS_TRACE_EVENTS': '1'}, village_rebuilt),
    ("can it be finished (roadmap part 73): the rebuilt village's quest solved from the start, a way through it step by step to the quest's end", "this build's own level editor (docs/EDITOR-ROADMAP.md part 73; not in the original game)", 0, 91000, ['--level-solve', '91000', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'solve')}, solve_finished),
    ("can it be finished (roadmap part 73): a copy of the rebuilt village with the blade's add taken out reports step 2 as never reached, with event 28 to fix", "this build's own level editor (docs/EDITOR-ROADMAP.md part 73; not in the original game)", 0, 91001, ['--level-solve', '91001', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'solve')}, solve_reports_step),
    ("can it be finished (roadmap part 73): --level-check gives the copy's step 2 as a warning on event 31's line with its fix", "this build's own level editor (docs/EDITOR-ROADMAP.md part 73; not in the original game)", 0, 91001, ['--level-check', '91001'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'solve')}, solve_checked),
    ("can it be finished (roadmap part 73): --level-check --json gives the copy's step 2 as a warning on event 31's line, its fix its own field", "this build's own level editor (docs/EDITOR-ROADMAP.md parts 65 and 73; not in the original game)", 0, 91001, ['--level-check', '91001', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'solve')}, solve_checked_json),
    ("fair fights and prices (roadmap part 77): a wave far too strong for the hero with the start's things and the sword by the start warns, with its fix", "this build's own level editor (docs/EDITOR-ROADMAP.md part 77; not in the original game)", 0, 91000, ['--level-balance', '91000', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'balance')}, balance_too_strong),
    ("fair fights and prices (roadmap part 77): a shop nobody can afford warns (part 73's finding, said once), its price never paid", "this build's own level editor (docs/EDITOR-ROADMAP.md part 77; not in the original game)", 0, 91001, ['--level-balance', '91001', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'balance')}, balance_dear),
    ("fair fights and prices (roadmap part 77): a balanced world has no warnings, its one fight fair, its Juppie paid for after it", "this build's own level editor (docs/EDITOR-ROADMAP.md part 77; not in the original game)", 0, 91002, ['--level-balance', '91002', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'balance')}, balance_fair),
    ("fair fights and prices (roadmap part 77): a time trial's clock shorter than the player bot's run (part 75) warns with a limit to raise it to; one back to its own gate is not judged", "this build's own level editor (docs/EDITOR-ROADMAP.md parts 77 and 75; not in the original game)", 0, 91003, ['--level-balance', '91003', '--json'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'balance')}, balance_clock),
    ("fair fights and prices (roadmap part 77): --level-check gives the wave as a warning on the spawner's line with its fix", "this build's own level editor (docs/EDITOR-ROADMAP.md part 77; not in the original game)", 0, 91000, ['--level-check', '91000'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'balance')}, balance_checked),
    ("fair fights and prices (roadmap part 77): the editor's script command balance judges the open world's wave too strong", "this build's own level editor (docs/EDITOR-ROADMAP.md part 77; not in the original game)", 0, 91000, ['--level-script', 'balance'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'balance')}, both(has(r'script: world 91000: \d+ fights? judged, [1-9]\d* warnings?'), has(r'script: fight: spawner 2 \([^\n]*\(world 91000\): too strong: '))),
    ("can it be finished (roadmap part 73): the editor's script command solve gives the open copy's step 2 with its fix", "this build's own level editor (docs/EDITOR-ROADMAP.md part 73; not in the original game)", 0, 91001, ['--level-script', 'solve'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'solve')}, both(has(r"script: world 91001: can't be finished"), has(r'script: step: quest "The broken sword" can\'t reach step 2 [^\n]*event 31 \(when\)[^\n]*\nscript:     fix: change it in event 28'))),
]

# Part 55: every fight the boss piece offers, lost then won from a user's world (`boss_level`): the first fight's hero
# is killed 600 ticks in (and again every 300), the second, started by the lost event, is won by the developer kill
# (from 600, every 300) in god mode; the Darkest Faerie's and Queen Fyora's by their own endings, as below.
BOSS_SPEC = ("SPEC-0062 (the developer menu's fight in the boss's own arena) and SPEC-0055 section 4 (the game over's page, whose "
             "Continue here ends the fight lost); the boss piece, its trip and its win and loss are this build's own level editor "
             "(docs/EDITOR-ROADMAP.md parts 21 and 55)")
BOSS_NAMES = {'juppie1': 'the Juppie (Act 1)', 'gnarfas': 'Gnarfas', 'serpent': 'the Plague Serpent', 'knight': 'the Black Knight',
              'juppie3': 'the Juppie (Act 3)', 'ixi': 'the Ixi Chieftain', 'king': 'the Werelupe King', 'gelert': 'the Gelert Assassin',
              'draik': 'the Undead Draik', 'sisters': 'the Faerie Sisters', 'darkest': "the Darkest Faerie's final fight",
              'fyora': "Queen Fyora's chamber", 'arena1': 'the Meridell arena\'s Rogue',
              'arena2': 'the Meridell arena\'s Ixi Henchman', 'arena3': 'the Meridell arena\'s Sludgy',
              'arena4': 'the Meridell arena\'s Skeleton Fighter', 'arena5': 'the Meridell arena\'s Werelupe Elite'}


def boss_row(word, spec, fight, ticks=5000, extra=None):
    return (f"boss fights of the user's: {BOSS_NAMES.get(word, word)}, lost then won from a user's world (roadmap part 55)", spec, ticks, 909, [],
            {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'boss_' + word), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_MOVIES': '1',
             'NEOPETS_TRACE_FIGHT': fight, **STILL, **(extra or {})}, boss_piece_fought)


for _w in BOSS_WORDS:
    if _w.startswith('arena'):
        SCENARIOS.append(boss_row(_w, 'SPEC-0063 and SPEC-0041 1176 (the round by its rank flags; its own win and loss, the opponent dead or the '
                                      'hero-death marker, for world 90); ' + BOSS_SPEC, '1:die@600;2:god@1;2:defeat@600'))
    elif _w == 'darkest':
        SCENARIOS.append(boss_row(_w, "SPEC-0054 (the entry plane, the shove within 10, the developer kill's stun and absorb steps, the swaps, "
                                      'the landed window and the finale setting 365; a hero death in 1432 is the game over at once); ' + BOSS_SPEC,
                                  '1:die@600;2:god@1;2:place 35.5 -325.72@300;2:place 21 -326@500;2:defeat@600', extra={'NEOPETS_TRACE_FAERIE_DRIVE': '1'}))
    elif _w == 'fyora':
        SCENARIOS.append(boss_row(_w, 'SPEC-0041 1428 and SPEC-0058 goals 503 to 513 (the entry plane and the boss-room return, 330 by the '
                                      "switches' check, the exit sphere setting 331 and the act start); the puzzle's flags 327 to 329 are set by the "
                                      'trace, not played; ' + BOSS_SPEC,
                                  '1:die@600;2:god@1;2:place 0 -277.3@300;2:flag 327@900;2:flag 328@960;2:flag 329@1020;2:place 43.5 -326.96@1500'))
    else:
        SCENARIOS.append(boss_row(_w, BOSS_SPEC, '1:die@600;2:god@1;2:defeat@600'))
SCENARIOS.append(("boss fights of the user's: the Cloud Beast fought where it stands, on the user's points 101 to 106, lost then won (roadmap part 55)",
                  "SPEC-0010 (the class-9 controller and its companion on six points; hero blows never hurt it; the developer kill sets its "
                  "health to 0) and SPEC-0062 (no arena of its own); its stand-in body, its standing, its win at 0 health and its loss at "
                  "the hero's death (no game over: he is back as the fight began) are this build's own level editor (docs/EDITOR-ROADMAP.md part 55)", 4000, 909, [],
                  {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'boss_cloud'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_CLOUD': '1',
                   'NEOPETS_TRACE_FIGHT': '1:die@300;2:god@1;2:defeat@300', **STILL}, both(both(boss_piece_fought, has(r'CLOUD arena \[\[0\.0, 0\.0, 12\.0\], \[-12\.99')),
                       both(has(r'\(the hero died\) on tick \d+; the hero back at \[-?0\.0, [-\d.]+, -?0\.0\] with hp [1-9]'), lacks(r'game over')))))

# Part 68 (where things are): a world of the user's on Meridell Village's land asked about with `--level-query --json`.
# The house north of the river between the east road (x -30) and the west one (x -86): its east wall crosses z 486 near
# x -33.9 and z 490 near x -34.5. The river by the bridge's west (-30 458). Guardsman Hector stands at -85.7 497.1 (the
# land's character, not brought in). A box of the user's on the road east of the bridge.
TEST_LEVELS['where'] = {91000: 'name "Where"\nbase 1023\nstart at 40 28 412 turn 0 0 0\nsolid 1 box at 20 27.5 412 size 4 4 4'}
QUERY_FILES = {'where': '''# Part 68's scenario: the answers come back in this order.
height -30 458
line -30 29.5 486 -86 29.5 486
line -30 29.5 490 -86 29.5 490
walk -30 27.5 486 -86 27.5 486
free -33.5 27.5 486 2
line 40 29 412 0 29 412
{"query": "near", "at": [-85.7, 28, 497], "radius": 6}
["height", "20", "412"]
fly 1 2
'''}


def where_answered(out):
    """Part 68: the river is deep water; a line through the house's east wall is blocked by the wall there; the walk from
    one road to the other goes round the house (longer than the straight line, every point on the ground and no leg
    through a wall); the free spot asked for at the wall is on the road's side, its body clear of the wall; the box of
    the user's blocks the line through it and has its top as the ground; near lists the land's guardsman, not here; a
    query that isn't one is an error with its fix."""
    answers = [json.loads(l) for l in out.splitlines() if l.startswith('{')]
    if len(answers) != 9:
        return f'{len(answers)} answers, not 9: {out[-600:]}'
    river, wall486, wall490, walk, free, box, near, top, bad = answers
    if river.get('is') != 'water' or river.get('water') != 'deep':
        return f'the river is {river.get("is")} {river.get("water")}, not deep water'
    walls = []
    for line, z in ((wall486, 486), (wall490, 490)):
        hit = line.get('hit') or {}
        if line.get('clear') is not False or hit.get('what') != 'wall' or not -36.5 < hit['at'][0] < -32:
            return f'the line at z {z} through the house: {line}'
        walls.append((hit['at'][0], hit['at'][2]))
    if walk.get('reachable') is not True:
        return f'no walk round the house: {walk}'
    route = walk['route']
    if walk['distance'] < 1.5 * walk['straight'] or len(route) < 3:
        return f"the walk didn't go round the house: {walk['distance']} against {walk['straight']} straight"
    (x0, z0), (x1, z1) = walls
    nx, nz = z1 - z0, -(x1 - x0)
    norm = math.hypot(nx, nz)
    side = lambda x, z: ((x - x0) * nx + (z - z0) * nz) / norm
    road = side(-30, 486)
    spot = free.get('at')
    if not spot or abs(spot[1] - 27.55) > 0.5:
        return f'the free spot: {free}'
    if side(spot[0], spot[2]) * road <= 0 or abs(side(spot[0], spot[2])) < 1 - 0.05:
        return f'the free spot {spot} is {side(spot[0], spot[2]):.2f} from the wall (the road side {road:.2f}), not 1 out on the road side'
    hit = box.get('hit') or {}
    if hit.get('what') != 'piece' or hit.get('id') != 1 or hit.get('kind') != 'box' or abs(hit['at'][0] - 22) > 0.05:
        return f'the line through the box: {box}'
    if abs(top.get('at', [0, 0])[1] - 31.5) > 0.05:
        return f"the box's top isn't the ground at 20 412: {top}"
    hector = [t for t in near.get('things', []) if t.get('name') == 'Guardsman Hector']
    if not hector or hector[0].get('of') != 'land' or hector[0].get('here') is not False or hector[0].get('kind') != 'character':
        return f'near the guardsman: {near}'
    if not bad.get('error') or not bad.get('fix'):
        return f'a query that is not one: {bad}'
    # The route, asked about again: each point on a dry floor, and each leg's line 1.5 above it through no wall or thing
    # (a rise of the road between two far points may come above the line: the route follows the ground there).
    check = os.path.join(LEVELS, 'where-check.txt')
    with open(check, 'w', encoding='utf-8', newline='\n') as f:
        for x, y, z in route:
            f.write(f'height {x} {z}\n')
        for (ax, ay, az), (bx, by, bz) in zip(route, route[1:]):
            f.write(f'line {ax} {ay + 1.5} {az} {bx} {by + 1.5} {bz}\n')
    r = subprocess.run([exe, '--level-query', '91000', '--from', check, '--json'], env=dict(env0, NEOPETS_LEVELS_DIR=os.path.join(LEVELS, 'where')),
                       capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
    os.remove(check)
    again = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
    if len(again) != 2 * len(route) - 1:
        return f'{len(again)} answers about the route, not {2 * len(route) - 1}'
    for (x, y, z), h in zip(route, again):
        if not any(abs(f['y'] - y) < 0.05 and f['is'] == 'floor' for f in h.get('floors', [])):
            return f'the route point {x} {y} {z} is not on the ground: {h}'
    for leg in again[len(route):]:
        if leg.get('clear') is not True and leg.get('hit', {}).get('what') != 'ground':
            return f'a leg of the route goes through something: {leg}'
    return None


SCENARIOS.append(("where things are (roadmap part 68): on Meridell Village's land, a line through a house's wall is blocked by it, the walk between the roads on either side of the house goes round it on the ground, the river is deep water, a free spot asked for at the wall is clear of it, and a box of the user's and the land's guardsman are where they are",
                  "this build's own tool for AIs (docs/EDITOR-ROADMAP.md part 68, docs/LEVEL-AI.md Where things are), answered from the game's ground probe and death rules (SPEC-0018, SPEC-0055 8A), its walls (SPEC-0018 frame records), the autopilot's route search (docs/AUTOPLAY.md) and the land's regions (SPEC-0038)",
                  0, 91000, ['--level-query', 'where'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'where')}, where_answered))



def png_problem(data, width=None, height=None):
    """Whether bytes are a whole PNG (its picture data unpacks to its rows), of this size if given; None when so."""
    import struct
    import zlib
    if data[:8] != b'\x89PNG\r\n\x1a\n':
        return 'not a PNG'
    at, idat, head = 8, b'', None
    while at + 8 <= len(data):
        n, kind = struct.unpack('>I4s', data[at:at + 8])
        body = data[at + 8:at + 8 + n]
        if kind == b'IHDR':
            head = struct.unpack('>IIBB', body[:10])
        elif kind == b'IDAT':
            idat += body
        at += 12 + n
    if head is None:
        return 'no IHDR'
    w, h, depth, colour = head
    if (width, height) != (None, None) and (w, h) != (width, height):
        return f'the PNG is {w} by {h}, its line says {width} by {height}'
    per = {0: 1, 2: 3, 4: 2, 6: 4}.get(colour)
    if depth != 8 or per is None:
        return f'an unexpected PNG (depth {depth}, colour {colour})'
    if len(zlib.decompress(idat)) != h * (1 + w * per):
        return 'its picture data is not its size'
    return None


def remove_world_files(folder, pack):
    """A scenario's world, its land and its kept versions, by name."""
    for f in (f'{pack}.txt', f'{pack}.land'):
        if os.path.exists(os.path.join(folder, f)):
            os.remove(os.path.join(folder, f))
    versions = os.path.join(folder, 'versions', str(pack))
    if os.path.isdir(versions):
        for f in os.listdir(versions):
            os.remove(os.path.join(versions, f))
        os.rmdir(versions)


def mcp_server(env):
    """Part 66: neopets-app --mcp, started from another folder, over its pipes: initialize, the tool list, a new
    world, its check, a good and a bad world_write, part 67's world_change (a batch in, one refused), a picture, part
    71's names (a model not named yet named, found and its name taken away), part 73's solve and check on a quest
    that can't be finished, part 69's pictures on that world (the grid, a piece from four sides, a pair, a contact
    sheet page), and part 68's world_query (the five queries and a bad one on the box level written again, the world
    kept for the next call, and loaded again once world_write moves the box), part 70's live tools (each refused with
    no game open), part 76's text_fit, fonts and check's text-fit warning, part 75's playtest, and part 77's balance
    (a wave far too strong warned of, and refused with no world), and part 74's world_reach (an item on a box too
    high out of reach with its fix, then its picture), part 79's world_place and world_change with a place, part
    78's world_test (tests written on the wave's world again, one failing; a line that can't be read refused) and
    report (its sections, files and pictures), and part 80's template_list and template_make (the fetch quest made
    and finished, a wrong value and a template there isn't refused), and part 84's notes_read and notes_write (the
    world's own notes, none at first, a list with a change refused, then written and read back), and part 82's
    talk_write and talk_read (a character added, a conversation of two choices written for her and read back with her
    sheet; one going to a part there isn't refused), and part 83's world_layout (a place laid out in a new world: a
    dry run, then the ground, a sketch with a hall of the catalogue's kit and plots, a path and lamps; a step it
    doesn't take and a disc world refused), and part 85's world_propose, proposal_read, world_change with propose
    and proposal_clear (a proposal kept, read, replaced and cleared, nothing written into the level; one that
    wouldn't go in refused), part 104's world_interior (an interior made for a kit house's door, dry and then
    written, a shed's door sent into it, two refused, and its check), part 124's quest_write and quest_read with
    worlds (a quest across three worlds joined by doors; one with a mistake in one world's part refused, every file
    as it was; campaign with none refused), part 102's world_copy and script_info (an editable copy of Meridell
    Village and its script listed; a copy of a world of the user's and the script of a flat world refused), and part
    125's game_quests (the summary alone, side quests only, a side that isn't true or false refused) and template_make
    with worlds (the errand quest template made over two of part 124's worlds and finished; a template of pieces over
    worlds, and world and worlds both, refused), each answer checked; it ends when its input ends. The files it made are taken away."""
    import base64
    import json
    import queue
    import tempfile
    import threading
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)
    p = subprocess.Popen([exe, '--mcp'], env=env, cwd=tempfile.gettempdir(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    answers, said = queue.Queue(), []
    threading.Thread(target=lambda: [answers.put(l) for l in p.stdout], daemon=True).start()
    threading.Thread(target=lambda: [said.append(l.decode('utf-8', 'replace')) for l in p.stderr], daemon=True).start()
    made, made_files = [], []
    report_dir = os.path.abspath(os.path.join(folder, 'mcp-report'))

    def send(msg):
        p.stdin.write((json.dumps(msg) + '\n').encode('utf-8'))
        p.stdin.flush()

    def ask(n, method, params=None, wait=60):
        send({'jsonrpc': '2.0', 'id': n, 'method': method, **({'params': params} if params is not None else {})})
        line = answers.get(timeout=wait)
        a = json.loads(line)
        if a.get('id') != n:
            raise ValueError(f'answer {a.get("id")} to request {n}: {line[:200]}')
        return a

    def tool(n, name, args, wait=120):
        a = ask(n, 'tools/call', {'name': name, 'arguments': args}, wait)
        if 'result' not in a:
            raise ValueError(f'{name}: {a}')
        texts = [json.loads(l) for c in a['result']['content'] if c['type'] == 'text' for l in c['text'].splitlines() if l.startswith('{')]
        images = [c for c in a['result']['content'] if c['type'] == 'image']
        return a['result']['isError'], texts, images

    try:
        a = ask(1, 'initialize', {'protocolVersion': '2025-06-18', 'capabilities': {}, 'clientInfo': {'name': 'scenarios', 'version': '1'}})
        r = a['result']
        if r['protocolVersion'] != '2025-06-18' or r['serverInfo']['name'] != 'neopets-editor' or 'tools' not in r['capabilities']:
            return f'initialize: {r}'
        send({'jsonrpc': '2.0', 'method': 'notifications/initialized'})
        names = [t['name'] for t in ask(2, 'tools/list')['result']['tools']]
        for n in ('world_new', 'catalog', 'schema', 'world_read', 'world_write', 'world_change', 'check', 'picture', 'run_script', 'import', 'export', 'names_find', 'names_unnamed', 'name_set', 'name_clear', 'solve',
                  'picture_grid', 'picture_piece', 'contact_sheet', 'world_query',
                  'live_state', 'live_picture', 'live_select', 'live_play', 'live_stop', 'live_read', 'text_fit', 'fonts', 'playtest', 'balance', 'quest_read', 'quest_write', 'world_reach', 'world_place', 'report', 'world_test',
                  'template_list', 'template_make', 'notes_read', 'notes_write', 'talk_read', 'talk_write', 'world_layout', 'world_propose', 'proposal_read', 'proposal_clear', 'world_interior',
                  'world_style', 'world_dress', 'world_looks', 'game_quests', 'quest_map'):
            if n not in names:
                return f'tools/list has no {n}: {names}'
        # A new world (the catalogue is read for its check: once, slowly, the first time in this folder).
        bad, lines, _ = tool(3, 'world_new', {'name': 'MCP scenario'})
        world = lines[0].get('world', 0)
        if bad or not 91000 <= world <= 91999:
            return f'world_new: {lines}'
        made.append(world)
        if not os.path.exists(os.path.join(folder, f'{world}.txt')):
            return f'world_new made no file in {folder}'
        bad, lines, _ = tool(4, 'check', {'world': world}, 600)
        if bad or lines[-1].get('errors') != 0 or 'summary' not in lines[-1]:
            return f'check of the new world: {lines}'
        good = 'neo-rs level 1\nname "MCP scenario"\nstart at 0 0 -12 turn 0 0 0\nsolid 1 box at 0 0 10 size 6 2 6\npoint 2 at 0 0 -10\nevent 3 enter once do text "Hello"\n'
        bad, lines, _ = tool(5, 'world_write', {'world': world, 'text': good})
        last = lines[-1]
        if bad or last.get('errors') != 0 or not last.get('written') or not last.get('version'):
            return f'world_write of a good level: {lines}'
        if not os.path.exists(last['version']) and not os.path.exists(os.path.join(os.path.dirname(exe), '..', last['version'])):
            return f'no version kept at {last["version"]}'
        bad, lines, _ = tool(6, 'world_write', {'world': world, 'text': 'neo-rs level 1\nfrob 1 at 0 0 0\n'})
        errors = [l for l in lines if l.get('level') == 'error']
        if not bad or not errors or errors[0].get('line') != 2 or not errors[0].get('fix') or 'error' not in lines[-1]:
            return f'world_write of a bad level: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != good:
                return 'the bad level was written over the good one'
        # Part 67's world_change: a batch that goes in (a point added, the solid moved, the event given an action, a
        # name), then one refused at its second operation that leaves the file as it was.
        ops = [{'op': 'add', 'line': 'point _ at 4 0 4'}, {'op': 'move', 'id': 1, 'by': [2, 0, 0]},
               {'op': 'add_action', 'id': 3, 'action': 'heal'}, {'op': 'rename', 'id': 2, 'name': 'Way in'}]
        bad, lines, _ = tool(50, 'world_change', {'world': world, 'ops': ops})
        last = lines[-1] if lines else {}
        if bad or len(lines) != 5 or not all(l.get('ok') for l in lines[:4]) or lines[0].get('id') != 4 or lines[2].get('at') != 1 or not (last.get('summary') and last.get('written') and last.get('version')):
            return f'world_change: {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            changed = f.read()
        want = ['solid 1 box at 2 0 10 size 6 2 6', 'name 2 "Way in"', 'event 3 enter once do text "Hello"; heal', 'point 4 at 4 0 4']
        if any(w + '\n' not in changed for w in want) or not changed.startswith('neo-rs level 1\nname "MCP scenario"\n'):
            return f'the file after world_change: {changed}'
        bad, lines, _ = tool(51, 'world_change', {'world': world, 'ops': [{'op': 'move', 'id': 1, 'to': [0, 0, 0]}, {'op': 'delete', 'id': 99}]})
        if not bad or len(lines) != 3 or lines[1].get('op') != 1 or 'error' not in lines[1] or lines[2].get('written') is not False:
            return f'world_change refused: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != changed:
                return 'the refused world_change changed the file'
        bad, lines, images = tool(7, 'picture', {'world': world}, 400)
        if bad or len(images) != 1 or images[0]['mimeType'] != 'image/png':
            return f'picture: {lines}'
        line = lines[-1]
        problem = png_problem(base64.b64decode(images[0]['data']), line.get('width'), line.get('height'))
        if problem or line.get('world') != world or line.get('view') != 'top':
            return f'picture: {problem} {line}'
        if os.path.exists(line['picture']):
            return 'the picture no one asked to keep was kept'
        # Part 71's names through the server: a model not named yet with its contact sheet tile, named, found by its
        # name as a catalogue entry, and its name taken away (names.txt in this folder, taken away after).
        bad, lines, _ = tool(8, 'names_unnamed', {'kind': 'model', 'limit': 2})
        if bad or len(lines) != 3 or lines[-1].get('shown') != 2 or not all(l.get('key', '').startswith('model ') and l.get('page') == 1 and l.get('sheet') for l in lines[:2]):
            return f'names_unnamed: {lines}'
        first = lines[0]
        numbers = [int(n) for n in first['key'].split()[1:]]
        if len(numbers) != 2 or first.get('world') != numbers[0]:
            return f'names_unnamed gave {first}'
        bad, lines, _ = tool(9, 'name_set', {'kind': 'model', 'numbers': numbers, 'name': 'MCP test thing', 'tags': ['mcptest', 'scenario']})
        if bad or lines[0].get('line') != f'model {numbers[0]} {numbers[1]} "MCP test thing" tags mcptest, scenario':
            return f'name_set: {lines}'
        bad, lines, _ = tool(10, 'names_find', {'words': 'mcptest'})
        if bad or len(lines) != 2 or lines[0].get('name') != 'MCP test thing' or lines[0].get('key') != first['key'] or lines[0].get('tags') != ['mcptest', 'scenario'] or 'line' not in lines[0]:
            return f'names_find: {lines}'
        bad, lines, _ = tool(11, 'name_clear', {'kind': 'model', 'numbers': numbers})
        if bad or lines[0].get('cleared') is not True:
            return f'name_clear: {lines}'
        bad, lines, _ = tool(12, 'names_find', {'words': 'mcptest'})
        if not bad or 'error' not in lines[0]:
            return f'names_find after name_clear: {bad} {lines}'
        # Part 73: a quest whose step 2 tests a flag nothing sets. solve says so with its fix, and check gives it as a
        # warning on event 4's line with the fix its own field.
        quest = ('neo-rs level 1\nname "MCP scenario"\nstart at 0 0 -12 turn 0 0 0\nadd 1 character 1031 0 at 0 0 5\n'
                 'quest 2 "Bandits" at 0 0 0\nstep 2 1 "Clear the road"\nstep 2 2 "Report back"\n'
                 'event 3 enter once ever do step "Bandits" 1\nevent 4 when if flag 7 on and step "Bandits" = 1 do step "Bandits" next\n'
                 'talk 5 1 if step "Bandits" = 2\nnode 5 1 "Knight" "Well done." do step "Bandits" next\n')
        bad, lines, _ = tool(13, 'world_write', {'world': world, 'text': quest})
        if bad or lines[-1].get('errors') != 0:
            return f'world_write of the quest: {lines}'
        bad, lines, _ = tool(14, 'solve', {'world': world})
        head = lines[0] if lines else {}
        steps = [l for l in lines if l.get('finding') == 'step']
        if bad or head.get('solve') != [world] or head.get('finished') is not False or head.get('bound') is not False or not steps:
            return f'solve: {lines}'
        if steps[0].get('id') != 4 or "can't reach step 2" not in steps[0].get('message', '') or 'flag 7 on' not in steps[0].get('fix', ''):
            return f'solve gave {steps[0]}'
        bad, lines, _ = tool(15, 'check', {'world': world})
        found = [l for l in lines if "can't reach step 2" in l.get('message', '')]
        if bad or not found or found[0].get('line') != 9 or found[0].get('level') != 'warning' or '(fix:' in found[0]['message'] or 'flag 7 on' not in (found[0].get('fix') or ''):
            return f'check of the quest: {lines}'
        a = ask(16, 'tools/call', {'name': 'solve', 'arguments': {}})
        if 'error' not in a and not a.get('result', {}).get('isError'):
            return f'solve with no world: {a}'
        # Part 81: the quest read back as an outline (step 1 waits for flag 7, which nothing sets; event 3, which starts
        # the quest with no test of it, kept as it is), then written back with step 1 a place to reach instead: event 4
        # becomes that area, and the solver finishes the quest. An outline with a mistake is refused, the file kept.
        bad, lines, _ = tool(60, 'quest_read', {'world': world, 'name': 'Bandits'})
        o = lines[0] if lines else {}
        if bad or len(lines) != 1 or o.get('steps', [{}])[0].get('needs') != {'if': ['flag 7 on']} or o['steps'][1].get('needs') != {'talk': 1} or o.get('kept') != ['event 3 enter once ever do step "Bandits" 1']:
            return f'quest_read: {lines}'
        o.pop('from', None)
        o['steps'][0]['needs'] = {'reach': [0, 0, 10]}
        bad, lines, _ = tool(61, 'quest_write', {'world': world, 'outline': o})
        head = lines[0] if lines else {}
        if bad or not head.get('ok') or not head.get('written') or head.get('finished') is not True or [x['id'] for x in head.get('steps', [])] != [4, 5] or lines[1].get('solve') != [world]:
            return f'quest_write: {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            outlined = f.read()
        if 'event 4 box at 0 0 10 size 6 4 6 if step "Bandits" = 1 do step "Bandits" next\n' not in outlined or 'event 3 enter once ever do step "Bandits" 1\n' not in outlined:
            return f'the file after quest_write: {outlined}'
        o['steps'][1]['needs'] = {'talk': 'Nobody'}
        bad, lines, _ = tool(62, 'quest_write', {'world': world, 'outline': o})
        if not bad or 'no piece is named "Nobody"' not in lines[0].get('error', '') or lines[0].get('part') != 'step 2' or lines[-1].get('written') is not False:
            return f'quest_write with a mistake: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != outlined:
                return 'the refused quest_write changed the file'
        # Part 69's pictures for AIs on the quest's world: the grid (kept, with its mapping, the knight (piece 1) among
        # its pieces and every piece on it), the knight from four sides, the grid again beside the first, and the
        # contact sheet page names_unnamed sent the model to, that model on the tile it said.
        grid_file = os.path.abspath(os.path.join(folder, 'mcp-grid.png'))
        made_files.append(grid_file)
        bad, lines, images = tool(17, 'picture_grid', {'world': world, 'file': grid_file}, 400)
        line = lines[-1] if lines else {}
        g = line.get('grid', {})
        if bad or len(images) != 1 or line.get('kind') != 'grid' or g.get('step') not in (10, 25, 50, 100) or not g.get('units_per_pixel') or len(g.get('origin_px', [])) != 2:
            return f'picture_grid: {lines}'
        if 1 not in [q['id'] for q in line.get('pieces', [])] or not all(q.get('px') for q in line['pieces']) or not os.path.exists(grid_file):
            return f"picture_grid's pieces: {line.get('pieces')}"
        problem = png_problem(base64.b64decode(images[0]['data']), line.get('width'), line.get('height'))
        if problem:
            return f'picture_grid: {problem}'
        bad, lines, images = tool(18, 'picture_piece', {'world': world, 'piece': 1}, 400)
        line = lines[-1] if lines else {}
        if bad or len(images) != 1 or line.get('kind') != 'piece' or line.get('piece') != 1 or [v['side'] for v in line.get('views', [])] != ['front', 'right', 'back', 'left']:
            return f'picture_piece: {lines}'
        bad, lines, images = tool(19, 'picture_grid', {'world': world, 'before': grid_file}, 400)
        line = lines[-1] if lines else {}
        if bad or len(images) != 1 or line.get('kind') != 'pair' or [q['label'] for q in line.get('panels', [])] != ['before', 'after'] or 'after_grid' not in line:
            return f'picture_grid with before: {lines}'
        problem = png_problem(base64.b64decode(images[0]['data']), line.get('width'), line.get('height'))
        if problem:
            return f'the pair: {problem}'
        bad, lines, images = tool(20, 'contact_sheet', {'kind': 'model', 'pack': numbers[0], 'page': first['page']}, 400)
        line = lines[-1] if lines else {}
        tiles = line.get('sheet', {}).get('tiles', [])
        if bad or len(images) != 1 or line.get('kind') != 'sheet' or first['sheet'] != f'model {numbers[0]}' or len(tiles) < first['tile']:
            return f'contact_sheet: {str(lines)[:400]}'
        on = tiles[first['tile'] - 1]
        if on.get('key') != first['key'] or on.get('tile') != first['tile'] or on.get('numbers') != numbers:
            return f"names_unnamed put {first['key']} on tile {first['tile']} of page {first['page']}; the sheet has {on}"
        # Part 68's world_query on the box level written again (its box 6 by 2 by 6 at 0 0 10: x -3 to 3, y 0 to 2, z 7
        # to 13): each of the five queries as words, a list or an object, and one that isn't a query.
        bad, lines, _ = tool(21, 'world_write', {'world': world, 'text': good})
        if bad or lines[-1].get('errors') != 0:
            return f'world_write of the box level again: {lines}'
        queries = ['line 0 1 0 0 1 20', ['height', 0, 10], {'query': 'walk', 'from': [0, 0, -12], 'to': [0, 0, 20]}, 'free 3.5 0 10 2', 'near 0 0 0 12', 'fly 1 2']
        bad, lines, _ = tool(22, 'world_query', {'world': world, 'queries': queries}, 300)
        if bad or len(lines) != 7 or lines[-1] != {'world': world, 'answered': 5, 'errors': 1, 'loaded': True}:
            return f'world_query: {bad} {lines}'
        line, height, walk, free, near, wrong = lines[:6]
        hit = line.get('hit') or {}
        if line.get('clear') is not False or (hit.get('what'), hit.get('id'), hit.get('kind'), hit.get('distance')) != ('piece', 1, 'box', 7.0):
            return f'world_query line through the box: {line}'
        if height.get('is') != 'floor' or height.get('at') != [0.0, 2.0, 10.0] or [f['y'] for f in height.get('floors', [])] != [2.0, 0.0]:
            return f"world_query height on the box: {height}"
        route = walk.get('route') or []
        if walk.get('reachable') is not True or walk.get('distance', 0) <= walk.get('straight', 99) or len(route) < 3 or not all(abs(q[1]) < 0.05 for q in route):
            return f'world_query walk round the box: {walk}'
        spot = free.get('at') or [0, 9, 10]
        if abs(spot[1]) > 0.05 or (abs(spot[0]) < 4 - 0.05 and 6 + 0.05 < spot[2] < 14 - 0.05):
            return f'world_query free spot by the box: {free}'
        things = {(t.get('id'), t.get('kind')) for t in near.get('things', [])}
        if near.get('pieces') != 2 or things != {(1, 'box'), (2, 'point')}:
            return f'world_query near: {near}'
        if not wrong.get('error') or not wrong.get('fix'):
            return f'world_query of a query that is not one: {wrong}'
        # Asked again: the world kept. Its file written again with the box moved away: loaded again, the ground bare.
        bad, lines, _ = tool(23, 'world_query', {'world': world, 'queries': ['height 0 10']})
        if bad or lines[0].get('at') != [0.0, 2.0, 10.0] or lines[-1].get('loaded') is not False:
            return f'world_query asked again: {lines}'
        bad, lines, _ = tool(24, 'world_write', {'world': world, 'text': good.replace('box at 0 0 10', 'box at 40 0 10')})
        if bad or lines[-1].get('errors') != 0:
            return f'world_write moving the box: {lines}'
        bad, lines, _ = tool(25, 'world_query', {'world': world, 'queries': ['height 0 10', 'height 40 10']}, 300)
        if bad or lines[0].get('at') != [0.0, 0.0, 10.0] or lines[1].get('at') != [40.0, 2.0, 10.0] or lines[-1].get('loaded') is not True:
            return f'world_query after the file changed: {lines}'
        # Part 70: with no game open, each live tool says so and how the user turns the link on.
        for n, (name, args) in enumerate([('live_state', {}), ('live_picture', {}), ('live_select', {'piece': 1}), ('live_play', {}), ('live_stop', {}), ('live_read', {'flags': [300]})]):
            bad, lines, _ = tool(31 + n, name, args)
            if not bad or "isn't open with its live link on" not in lines[0].get('error', '') or 'File > AI live link' not in lines[0].get('fix', ''):
                return f'{name} with no game open: {bad} {lines}'
        # Part 76: a long line measured in the dialogue box (too long: more than its 7 lines, cut into pieces), a
        # prompt's brackets the prompts' font hasn't got, the three fonts, and the long line's warning from check
        # with its fix.
        long = ' '.join(['The wind here carries the smell of the sea from far away.'] * 8)
        bad, lines, _ = tool(41, 'text_fit', {'text': long, 'speaker': 'Tor'})
        if bad or len(lines) != 1 or lines[0].get('fits') is not False or lines[0].get('most_lines') != 7 or len(lines[0].get('split', [])) < 2 or not lines[0].get('speaker', {}).get('fits'):
            return f'text_fit: {lines}'
        bad, lines, _ = tool(42, 'text_fit', {'text': 'Open (slowly)', 'where': 'prompt', 'button': 'l1'})
        if bad or [m.get('char') for m in lines[0].get('missing', [])] != ['(', ')'] or lines[0].get('button') != 'l1':
            return f'text_fit of a prompt: {lines}'
        bad, lines, _ = tool(43, 'fonts', {})
        if bad or [l.get('font') for l in lines] != [0, 1, 2] or not any(i.get('char') == '@' for i in lines[0].get('icons', [])) or '(' not in lines[1].get('lacks', ''):
            return f'fonts: {lines}'
        bad, lines, _ = tool(44, 'check', {'world': world, 'text': good + f'event 4 enter once do say "Tor" "{long}"\n'}, 600)
        said = [l for l in lines if l.get('line') == 7 and l.get('level') == 'warning' and 'dialogue box' in l.get('message', '')]
        if bad or len(said) != 1 or not (said[0].get('fix') or '').startswith('put it in') or 'put it in' in said[0]['message']:
            return f'check of a long say: {lines}'
        bad, lines, _ = tool(52, 'world_write', {'world': world, 'text': quest})
        if bad or lines[-1].get('errors') != 0:
            return f'world_write of the quest again: {lines}'
        # Part 75: the player bot on the quest (written again). Its start moves it to step 1, then nothing it can do
        # moves it on (flag 7): stuck with nothing to do, why naming step 1, and a picture of the place as an image.
        bad, lines, images = tool(53, 'playtest', {'world': world, 'goals': ['quest Bandits'], 'ticks': 3000}, 600)
        stuck = [l for l in lines if 'stuck' in l]
        if bad or not lines or lines[-1].get('ended') != 'stuck' or lines[-1].get('world') != world or not stuck:
            return f'playtest: {lines}'
        if stuck[-1]['stuck'] != 'nothing to do' or 'from step 1' not in stuck[-1].get('why', '') or len(stuck[-1].get('at', [])) != 3:
            return f'playtest stuck with {stuck[-1]}'
        if not [l for l in lines if l.get('did') == 'quest' and l.get('step') == 1]:
            return f'playtest: the quest never got to step 1: {lines}'
        pictures = sorted({l['picture'] for l in stuck if l.get('picture')})
        if not pictures or len(images) != len(pictures) or images[0]['mimeType'] != 'image/png' or png_problem(base64.b64decode(images[0]['data']), None, None):
            return f'playtest pictures: {pictures}, {len(images)} images'
        for f in pictures:
            os.remove(f)
        # Part 77: a wave far too strong for a hero with the start's things and a Wooden Sword. balance warns on the
        # spawner with its fix, and with no world it is refused.
        hard = ('neo-rs level 1\nname "MCP scenario"\nstart at 0 0 0\nadd 1 item 98 at 0 0 4\n'
                'spawner 2 character 754 0 count 8 alive 8 waves 5 at 0 0 40 size 20 4 20\n')
        bad, lines, _ = tool(70, 'world_write', {'world': world, 'text': hard}, 600)
        if bad or lines[-1].get('errors') != 0:
            return f'world_write of the wave: {lines}'
        bad, lines, _ = tool(71, 'balance', {'world': world}, 600)
        head = lines[0] if lines else {}
        warn = [l for l in lines if l.get('finding') == 'fight' and l.get('id') == 2]
        fights = [l for l in lines if l.get('fight') == 'spawner' and l.get('id') == 2]
        if bad or head.get('balance') != [world] or not warn or not warn[0].get('fix') or not fights or fights[0].get('verdict') != 'too strong':
            return f'balance: {lines}'
        a = ask(72, 'tools/call', {'name': 'balance', 'arguments': {}})
        if 'error' not in a and not a.get('result', {}).get('isError'):
            return f'balance with no world: {a}'
        # Part 74's world_reach: an item on a box 9 high, out of reach with its fix, and one by the start, got to;
        # then the picture, the map kept from the call before.
        tall = ('neo-rs level 1\nname "MCP scenario"\nstart at 0 0 -12 turn 0 0 0\nsolid 1 box at 0 0 10 size 6 9 6\n'
                'add 2 item 40 at 0 9 10\nadd 3 item 41 at 4 0 -8\n')
        bad, lines, _ = tool(80, 'world_write', {'world': world, 'text': tall})
        if bad or lines[-1].get('errors') != 0:
            return f'world_write of the tall box: {lines}'
        bad, lines, images = tool(81, 'world_reach', {'world': world}, 300)
        head = lines[0] if lines else {}
        lost = [l for l in lines if l.get('problem') == 'unreached']
        if bad or images or head.get('reach') != world or head.get('unreached') != [2] or head.get('reached') != [3] or len(lost) != 1 or not lost[0].get('fix', '').startswith('lower piece 2 to the ground at'):
            return f'world_reach: {lines}'
        bad, lines, images = tool(82, 'world_reach', {'world': world, 'picture': True}, 400)
        line = lines[-1] if lines else {}
        if bad or len(images) != 1 or line.get('kind') != 'reach' or [u.get('id') for u in line.get('unreached', [])] != [2] or lines[0].get('unreached') != [2]:
            return f'world_reach with its picture: {str(lines)[:400]}'
        problem = png_problem(base64.b64decode(images[0]['data']), line.get('width'), line.get('height'))
        if problem:
            return f"world_reach's picture: {problem}"
        # Part 79: put it by something, on the world part 74's calls left (the tall box at 0 0 10, 6 by 9 by 6, start at
        # 0 0 -12). world_place puts a ring of 4 lamps round the box facing out without writing (the world and part
        # 74's map kept from the calls before), each one where the hero gets to; world_change puts a lamp against the
        # box's nearest wall from 0 0 0 (its south side, z 7) and writes it; a placement with no wall near is refused
        # with its fix.
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            boxed = f.read()
        bad, lines, _ = tool(90, 'world_place', {'world': world, 'ops': {'kind': 'lamp', 'place': {'ring': 4, 'round': 1, 'radius': 6, 'facing': 'out'}}}, 300)
        placed = lines[0].get('placed', []) if lines else []
        if bad or len(lines) != 2 or lines[0].get('written') is not False or lines[1].get('dry') is not True or len(placed) != 4:
            return f'world_place of a ring: {bad} {lines}'
        for q in placed:
            x, y, z = q['at']
            out = math.degrees(math.atan2(x, z - 10))
            if abs(math.hypot(x, z - 10) - 6) > 0.02 or abs(y) > 0.05 or abs((q['turn'][0] - out + 180) % 360 - 180) > 0.1 or q.get('reaches') is not True:
                return f'world_place put a lamp of the ring at {q}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != boxed:
                return 'world_place changed the file'
        bad, lines, _ = tool(91, 'world_change', {'world': world, 'ops': [{'op': 'add', 'kind': 'lamp', 'at': [0, 0, 0], 'place': {'wall': True}}]}, 300)
        q = (lines[0].get('placed') or [{}])[0] if lines else {}
        if bad or len(lines) != 2 or lines[1].get('written') is not True or q.get('at') != [0, 0, 6.4] or q.get('turn', [0])[0] != 180 or q.get('against') != 'piece 1 (box)' or q.get('reaches') is not True:
            return f'world_change with a place: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f'lamp {q.get("id")} at 0 0 6.4 turn 180 0 0' + chr(10) not in f.read():
                return "world_change's placed lamp isn't in the file"
        bad, lines, _ = tool(92, 'world_place', {'world': world, 'ops': [{'kind': 'lamp', 'at': [-300, 0, -300], 'place': {'wall': True, 'reach': 5}}]}, 300)
        if not bad or 'error' not in (lines[0] if lines else {}) or 'reach' not in lines[0].get('fix', ''):
            return f'world_place with no wall near: {bad} {lines}'
        # Part 78: the wave's world written again; tests kept with it, written and run by world_test: check finds no
        # errors (passes) but warns of the wave (fails), the solver finds nothing (passes), and the hero gets to every
        # piece he has to (passes). A tests file with a line that can't be read is refused, nothing written. Then the
        # level report (no bot; its tests run): its head, sections, files, grid and reach pictures; and report and
        # world_test with no world refused.
        bad, lines, _ = tool(120, 'world_write', {'world': world, 'text': hard}, 600)
        if bad or lines[-1].get('errors') != 0:
            return f'world_write of the wave again: {lines}'
        tests_file = os.path.join(folder, f'{world}.tests.txt')
        made_files.extend([tests_file] + [os.path.join(report_dir, f'{world}{e}') for e in ('.md', '.json', '-grid.png', '-reach.png')])
        tests = 'neo-rs tests 1\n"no errors": check => no errors\ncheck => no warnings\nsolve => no findings\nreach => everything\n'
        bad, lines, _ = tool(121, 'world_test', {'world': world, 'text': tests}, 600)
        res = {l['line']: l for l in lines if 'pass' in l}
        if bad or lines[0].get('written') is None or lines[0].get('tests') != 4 or set(res) != {2, 3, 4, 5} or lines[-1].get('passed') != 3 or lines[-1].get('failed') != 1:
            return f'world_test: {bad} {lines}'
        if res[2]['pass'] is not True or res[2].get('name') != 'no errors' or res[3]['pass'] is not False or res[3].get('warnings', 0) < 1 or 'warnings' not in res[3].get('got', '') or res[4]['pass'] is not True or res[4].get('kind') != 'solve':
            return f'world_test answers: {res}'
        if res[5]['pass'] is not True or res[5].get('kind') != 'reach' or res[5].get('unreached') != []:
            return f'world_test reach answer: {res[5]}'
        bad, lines, _ = tool(122, 'world_test', {'world': world, 'text': 'neo-rs tests 1\nsolve => finished\nfly => high\n'})
        if not bad or "can't be read" not in lines[0].get('error', '') or [l.get('line') for l in lines[0].get('lines', [])] != [3]:
            return f'world_test with a line that can\'t be read: {bad} {lines}'
        with open(tests_file, encoding='utf-8') as f:
            if f.read() != tests:
                return 'the refused world_test changed the tests file'
        bad, lines, images = tool(123, 'report', {'world': world, 'bot': False, 'tests': True, 'out': report_dir}, 600)
        head = lines[0] if lines else {}
        sections = [l.get('section') for l in lines[1:]]
        sm = head.get('summary', {})
        if bad or head.get('report') != [world] or head.get('of') != 'world' or sections != ['world', 'pieces', 'quests', 'flags', 'check', 'text', 'reach', 'looks', 'picture', 'tests', 'solve', 'balance']:
            return f'report: {bad} {head} {sections}'
        if sm.get('pieces') != 2 or sm.get('errors') != 0 or sm.get('balance_warnings', 0) < 1 or sm.get('fights', {}).get('too strong') != 1 or sm.get('tests') != 4 or sm.get('tests_passed') != 3 or sm.get('tests_failed') != 1 or sm.get('unreached') != 0:
            return f'report summary: {sm}'
        by = {l.get('section'): l for l in lines[1:]}
        if by['pieces'].get('kinds') != {'item': 1, 'spawner': 1} or by['pieces'].get('count') != 2:
            return f'report pieces: {by["pieces"]}'
        if not [p for p in by['check'].get('problems', []) if p.get('from') == 'balance'] or by['reach'].get('checked') is not True or by['reach'].get('unreached') != [] or not by['reach'].get('places'):
            return f'report check and reach: {by["check"]} {by["reach"]}'
        if len(images) != 2 or any(i['mimeType'] != 'image/png' for i in images) or png_problem(base64.b64decode(images[0]['data']), by['picture'].get('width'), by['picture'].get('height')):
            return f'report pictures: {len(images)} images, {by["picture"]}'
        rp = by['reach'].get('picture', {})
        if rp.get('kind') != 'reach' or png_problem(base64.b64decode(images[1]['data']), rp.get('width'), rp.get('height')):
            return f'report reach picture: {rp}'
        for f in (head.get('markdown', ''), head.get('json', ''), os.path.join(report_dir, f'{world}-grid.png'), os.path.join(report_dir, f'{world}-reach.png')):
            if not (os.path.exists(f) or os.path.exists(os.path.join(os.path.dirname(exe), '..', f))):
                return f'report wrote no {f}'
        with open(os.path.join(report_dir, f'{world}.md'), encoding='utf-8') as f:
            md = f.read()
        if f'# Level report: world {world}' not in md or '| spawner 2' not in md or 'too strong' not in md or '**pass**' not in md or '**fail**' not in md or f'({world}-reach.png)' not in md:
            return f'report markdown: {md[:600]}'
        for n, name in ((124, 'report'), (125, 'world_test')):
            a = ask(n, 'tools/call', {'name': name, 'arguments': {}})
            if 'error' not in a and not a.get('result', {}).get('isError'):
                return f'{name} with no world: {a}'
        # Part 80: the templates listed (the twenty-one that come with the game), the fetch quest made into the world with
        # two to find (the solver finishing it), then refused: a value of the wrong type (its blank named, the file as
        # it was) and a template there isn't.
        bad, lines, _ = tool(110, 'template_list', {})
        if bad or sorted(l.get('template') for l in lines) != SHIPPED_TEMPLATES or not all(l.get('blanks') for l in lines):
            return f'template_list: {lines}'
        bad, lines, _ = tool(111, 'template_make', {'world': world, 'template': 'fetch', 'at': [0, 0, -30], 'turn': 180, 'values': {'count': 2, 'reward': 20, 'quest': 'MCP errand'}}, 600)
        head = lines[0] if lines else {}
        if bad or not head.get('ok') or not head.get('written') or head.get('errors') != 0 or head.get('finished') is not True or head.get('blanks', {}).get('count') != '2' or not head.get('made'):
            return f'template_make: {lines[:3]}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            templated = f.read()
        if 'quest ' not in templated or '"MCP errand"' not in templated:
            return f'the file after template_make: {templated}'
        bad, lines, _ = tool(112, 'template_make', {'world': world, 'template': 'fetch', 'at': [0, 0, 30], 'values': {'count': 'lots'}})
        if not bad or not any(l.get('blank') == 'count' and l.get('fix') for l in lines) or lines[-1].get('ok') is not False or lines[-1].get('written') is not False:
            return f'template_make with a wrong value: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != templated:
                return 'the refused template_make changed the file'
        bad, lines, _ = tool(113, 'template_make', {'world': world, 'template': 'no such template', 'at': [0, 0, 0]})
        if not bad or not lines or not lines[0].get('error') or not lines[0].get('fix'):
            return f'template_make of a template there isn\'t: {bad} {lines}'
        # Part 84: the story notes of the world (in no campaign here: its own), none at first, then written (one list
        # refused, nothing written) and read back.
        notes_file = os.path.join(folder, f'{world}.notes.md')
        made_files.append(notes_file)
        bad, lines, _ = tool(140, 'notes_read', {'world': world})
        if bad or len(lines) != 1 or lines[0].get('notes') != world or lines[0].get('of') != 'world' or lines[0].get('exists') is not False or lines[0].get('worlds') != [world]:
            return f'notes_read with none: {bad} {lines}'
        bad, lines, _ = tool(141, 'notes_write', {'world': world, 'changes': [{'character': 'Lucy', 'line': 'Asks the hero for her things.'}, {'flag': 900, 'meaning': 'too high'}]})
        if not bad or lines[0].get('change') != 1 or not lines[0].get('fix') or lines[-1].get('ok') is not False or os.path.exists(notes_file):
            return f'notes_write refused: {bad} {lines}'
        bad, lines, _ = tool(142, 'notes_write', {'world': world, 'changes': [{'character': 'Lucy', 'line': 'Asks the hero for her things.'}, 'set flag 300 the errand is done', {'story': 'Lucy lost her things.', 'add': True}]})
        if bad or lines[0].get('ok') is not True or lines[0].get('made') is not True or len(lines[0].get('done', [])) != 3 or not os.path.exists(notes_file):
            return f'notes_write: {bad} {lines}'
        bad, lines, _ = tool(143, 'notes_read', {'world': world})
        if bad or lines[0].get('exists') is not True or lines[0].get('flags') != [{'flag': 300, 'meaning': 'the errand is done'}] or lines[0].get('characters') != [{'name': 'Lucy', 'line': 'Asks the hero for her things.', 'who': '', 'talks': '', 'knows': '', 'lives': None}] or lines[0].get('story') != 'Lucy lost her things.':
            return f'notes_read after notes_write: {bad} {lines}'
        # Part 82: Lucy put in the world (world_change), a conversation of two choices written for her as an outline,
        # read back with her sheet, and one with a choice going to a part there isn't refused (the file as it was).
        bad, lines, _ = tool(144, 'world_change', {'world': world, 'ops': [{'op': 'add', 'kind': 'character', 'character': [1026, 3], 'at': [4, 0, 4], 'name': 'Lucy'}]})
        lucy = lines[0].get('id') if lines else None
        if bad or not lines[0].get('ok') or not isinstance(lucy, int) or lines[-1].get('written') is not True:
            return f'world_change adding Lucy: {bad} {lines}'
        bad, lines, _ = tool(145, 'talk_write', {'world': world, 'outline': {'talk': lucy, 'say': ['Have you seen my things?'], 'ask': [{'choice': 'Yes', 'say': ['Oh, thank you!'], 'do': [{'flag': 300}]}, {'choice': 'No'}]}})
        head = lines[0] if lines else {}
        if bad or head.get('ok') is not True or head.get('written') is not True or head.get('nodes') != 2 or head.get('errors') != 0:
            return f'talk_write: {bad} {lines}'
        bad, lines, _ = tool(146, 'talk_read', {'world': world, 'character': str(lucy)})
        if bad or len(lines) != 1 or lines[0].get('id') != head.get('talk') or [c.get('choice') for c in lines[0].get('ask', [])] != ['Yes', 'No'] or lines[0].get('sheet', {}).get('line') != 'Asks the hero for her things.':
            return f'talk_read: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            talked = f.read()
        bad, lines, _ = tool(147, 'talk_write', {'world': world, 'outline': {'talk': lucy, 'if': ['flag 300 on'], 'say': ['Thanks again.'], 'ask': [{'choice': 'Bye', 'go': 'farewell'}, {'choice': 'Stay'}]}})
        if not bad or not lines or lines[0].get('part') is None or 'farewell' not in lines[0].get('error', '') or not lines[0].get('fix') or lines[-1].get('ok') is not False:
            return f'talk_write refused: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != talked:
                return 'the refused talk_write changed the file'
        # Part 83: a place laid out in a new world. A dry run (one step, given as an object) writes nothing; then the
        # ground (a hill to the north), a sketch of a street with a hall of Market Town's kit (the catalogue's, by the
        # world's number; its door toward the street) and plots along the street, a path from a plot to the hall's
        # door and lamps by the street, every plot reached and the file written. A step it doesn't take and a disc
        # world refused, nothing written.
        bad, lines, _ = tool(150, 'world_new', {'name': 'MCP layout'})
        place = lines[0].get('world', 0) if lines else 0
        if bad or not 91000 <= place <= 91999 or place == world:
            return f'world_new for the layout: {lines}'
        made.append(place)
        place_file = os.path.join(folder, f'{place}.txt')
        with open(place_file, encoding='utf-8') as f:
            fresh = f.read()
        sketch = {'step': 'sketch', 'at': [0, -24], 'cell': 4, 'grid': ['..###..', '..#D#..', '-------', '.......', '.......'], 'kit': KIT_PACK, 'plots': {'size': [8, 8]}}
        bad, lines, _ = tool(151, 'world_layout', {'world': place, 'steps': sketch, 'dry': True}, 600)
        if bad or len(lines) != 2 or lines[0].get('kind') != 'sketch' or lines[-1].get('dry') is not True or lines[-1].get('written') is not False:
            return f'world_layout dry: {bad} {lines}'
        with open(place_file, encoding='utf-8') as f:
            if f.read() != fresh:
                return 'the dry world_layout changed the file'
        steps = [{'step': 'ground', 'describe': 'hill north', 'cell': 4}, sketch,
                 {'step': 'path', 'from': 'Plot 1', 'to': 'Room 1', 'look': 'dirt', 'width': 2},
                 {'step': 'scatter', 'thing': {'kind': 'lamp'}, 'count': 3, 'seed': 5, 'area': [-14, -30, 14, -16], 'near': [['Street 1', 3]], 'apart': 6, 'size': 0.5, 'path_gap': 0.5, 'tries': 1000}]
        bad, lines, _ = tool(152, 'world_layout', {'world': place, 'steps': steps}, 900)
        head = lines[-1] if lines else {}
        if bad or len(lines) != 5 or not all(l.get('ok') for l in lines) or head.get('written') is not True or head.get('errors') != 0 or head.get('unreached_plots') != 0 or not head.get('land'):
            return f'world_layout: {bad} {lines}'
        sk = lines[1]
        if len(sk.get('rooms', [])) != 1 or sk['rooms'][0].get('door') != 'south' or not sk.get('plots') or len(sk.get('streets', [])) != 1 or lines[3].get('placed') != 3:
            return f'world_layout\'s sketch and lamps: {lines[1:]}'
        with open(place_file, encoding='utf-8') as f:
            laid = f.read()
        if f'scenery {KIT_PACK} ' not in laid or '"Plot 1"' not in laid or '"Street 1"' not in laid or laid.count('\nlamp ') != 3 or 'terrain 4' not in laid:
            return f'the file after world_layout: {laid[:1500]}'
        made_files.append(os.path.join(folder, f'{place}.land'))
        bad, lines, _ = tool(153, 'world_layout', {'world': place, 'steps': [{'step': 'dig', 'at': [0, 0]}]})
        if not bad or not lines or not lines[0].get('error') or not lines[0].get('fix') or lines[-1].get('written') is not False:
            return f'world_layout with a step it doesn\'t take: {bad} {lines}'
        bad, lines, _ = tool(154, 'world_layout', {'world': 1023, 'steps': [{'step': 'path', 'from': [0, 0], 'to': [5, 5]}]})
        if not bad or not lines or not lines[0].get('error') or not lines[0].get('fix'):
            return f'world_layout on a disc world: {bad} {lines}'
        with open(place_file, encoding='utf-8') as f:
            if f.read() != laid:
                return 'a refused world_layout changed the file'
        # Part 85: changes to look at first. A proposal of three (a point, its move, a lamp; the move needs the point),
        # nothing written; read back; replaced by world_change's propose; cleared; and one that wouldn't go in refused.
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            unproposed = f.read()
        proposal_file = os.path.join(folder, f'{world}.proposal.json')
        made_files.append(proposal_file)
        bad, lines, _ = tool(160, 'world_propose', {'world': world, 'about': 'MCP proposal', 'ops': [{'op': 'add', 'line': 'point 900 at 5 0 5'}, {'op': 'move', 'id': 900, 'to': [6, 0, 6]}, {'op': 'add', 'line': 'lamp _ at 0 3 0'}]})
        last = lines[-1] if lines else {}
        if bad or last.get('proposed') is not True or last.get('written') is not False or last.get('changes') != 3 or last.get('shown') is not None or [l.get('change') for l in lines[:3]] != [1, 2, 3] or (lines[1].get('needs') or [{}])[0].get('change') != 1:
            return f'world_propose: {bad} {lines}'
        with open(os.path.join(folder, f'{world}.txt'), encoding='utf-8') as f:
            if f.read() != unproposed:
                return 'world_propose wrote into the level'
        if not os.path.exists(proposal_file):
            return f'world_propose kept no {proposal_file}'
        bad, lines, _ = tool(161, 'proposal_read', {'world': world})
        if bad or len(lines) != 4 or lines[0].get('changes') != 3 or lines[0].get('about') != 'MCP proposal' or lines[0].get('by') != 'mcp' or lines[2].get('ops') != [{'op': 'move', 'id': 900, 'to': [6, 0, 6]}]:
            return f'proposal_read: {bad} {lines}'
        bad, lines, _ = tool(162, 'world_change', {'world': world, 'propose': True, 'ops': {'op': 'delete', 'id': 1}})
        if bad or lines[-1].get('proposed') is not True or lines[-1].get('replaced') != 3 or lines[-1].get('changes') != 1 or lines[0].get('removes') != [1]:
            return f'world_change with propose: {bad} {lines}'
        bad, lines, _ = tool(163, 'proposal_clear', {'world': world})
        if bad or lines != [{'world': world, 'cleared': 1}] or os.path.exists(proposal_file):
            return f'proposal_clear: {bad} {lines}'
        bad, lines, _ = tool(164, 'proposal_read', {'world': world})
        if bad or lines != [{'world': world, 'proposal': None, 'changes': 0}]:
            return f'proposal_read with none waiting: {bad} {lines}'
        bad, lines, _ = tool(165, 'world_propose', {'world': world, 'ops': [{'op': 'move', 'id': 99999, 'to': [0, 0, 0]}]})
        if not bad or 'error' not in lines[0] or lines[-1].get('ok') is not False or lines[-1].get('proposed') is not False or os.path.exists(proposal_file):
            return f'world_propose of a move of a piece there isn\'t: {bad} {lines}'
        # Part 124, quests across worlds: three worlds made and joined by doors to their starts (world_new,
        # world_change), a quest written across them (quest_write with worlds), read back as one outline (quest_read
        # with worlds), one with a mistake in the wood's part refused with every file as it was, and campaign: true
        # with no campaign refused.
        across = []
        for n, name in ((180, 'MCP village'), (181, 'MCP farm'), (182, 'MCP wood')):
            bad, lines, _ = tool(n, 'world_new', {'name': name})
            w = lines[0].get('world', 0) if lines else 0
            if bad or not 91000 <= w <= 91999 or w in across:
                return f'world_new for the quest across worlds: {lines}'
            made.append(w)
            across.append(w)
        v, fm, wd = across
        joined = {
            v: [{'op': 'add', 'line': 'point 801 at 0 0 -4'}, {'op': 'add', 'line': 'add 802 character 1026 3 at 4 0 8 turn 180 0 0'}, {'op': 'rename', 'id': 802, 'name': 'Mayor'},
                {'op': 'add', 'line': f'door 803 go {fm} 0 touch at 20 0 0 size 2 4 6'}, {'op': 'add', 'line': f'door 804 go {wd} 0 touch at -20 0 0 size 2 4 6'}],
            fm: [{'op': 'add', 'line': 'point 801 at -14 0 0'}, {'op': 'add', 'line': 'add 802 item 153 at 6 0 6'}, {'op': 'rename', 'id': 802, 'name': 'Hay'},
                 {'op': 'add', 'line': f'door 803 go {v} 0 touch at -20 0 0 size 2 4 6'}],
            wd: [{'op': 'add', 'line': 'point 801 at 14 0 0'}, {'op': 'add', 'line': 'add 802 item 40 at 0 0 14'}, {'op': 'rename', 'id': 802, 'name': 'Old blade'},
                 {'op': 'add', 'line': f'door 803 go {v} 0 touch at 20 0 0 size 2 4 6'}],
        }
        for n, w in zip((183, 184, 185), across):
            bad, lines, _ = tool(n, 'world_change', {'world': w, 'ops': joined[w]})
            if bad or not lines or lines[-1].get('ok') is not True:
                return f'world_change for the quest across worlds ({w}): {bad} {lines}'
        bad, lines, _ = tool(186, 'quest_write', {'worlds': across, 'outline': across_outline(v, fm, wd)}, 300)
        head = lines[0] if lines else {}
        files = head.get('files', [])
        if bad or head.get('ok') is not True or head.get('home') != v or head.get('worlds') != across or [f.get('world') for f in files] != across or not all(f.get('written') for f in files) or head.get('errors') != 0 or head.get('finished') is not True:
            return f'quest_write across worlds: {bad} {lines[:3]}'

        def level_of(w):
            with open(os.path.join(folder, f'{w}.txt'), encoding='utf-8') as f:
                return f.read()
        texts = {w: level_of(w) for w in across}
        q = head.get('id')
        for w, want in ((v, f'step {q} 1 "Fetch the hay at the farm" in {fm} marker 802\nstep {q} 2 "Find the old blade in the wood" in {wd} marker 802\n'), (fm, 'pickup 802 at 6 0 6 if step "The mayor\'s hay" = 1 do step "The mayor\'s hay" next'), (wd, 'pickup 802 at 0 0 14 if step "The mayor\'s hay" = 2 do step "The mayor\'s hay" next')):
            if want not in texts[w]:
                return f'quest_write across worlds wrote no {want!r} into {w}: {texts[w]}'
        bad, lines, _ = tool(187, 'quest_read', {'worlds': across, 'name': "The mayor's hay"})
        o = lines[0] if lines else {}
        if bad or o.get('home') != v or [s.get('world') for s in o.get('steps', [])] != [fm, wd, v] or o.get('giver', {}).get('world') != v or o['steps'][0].get('needs') != {'pickup': 802} or [x.get('world') for x in o.get('from', {}).get('by_world', [])] != across:
            return f'quest_read across worlds: {bad} {lines}'
        wrong = json.loads(json.dumps(o))
        wrong['steps'][1]['needs'] = {'pickup': 'Bear'}
        bad, lines, _ = tool(188, 'quest_write', {'worlds': across, 'outline': wrong})
        if not bad or not any(l.get('world') == wd and l.get('part') == 'step 2' and '"Bear"' in l.get('error', '') for l in lines) or lines[-1].get('ok') is not False or lines[-1].get('written') is not False:
            return f'quest_write across worlds with a mistake in one: {bad} {lines}'
        if any(level_of(w) != texts[w] for w in across):
            return 'the refused quest_write across worlds changed a file'
        bad, lines, _ = tool(189, 'quest_read', {'campaign': True, 'name': "The mayor's hay"})
        if not bad or not lines or 'there is no campaign' not in lines[0].get('error', '') or not lines[0].get('fix'):
            return f'quest_read of the campaign with none: {bad} {lines}'
        # Part 126: dressed like the game. Meridell Village's style measured (kept beside the levels, read back the
        # second time); the laid-out world (part 83's, above) dressed like it as a dry run and as a proposal (nothing
        # written, the proposal kept, then cleared); its looks with the findings marked on the grid picture (an image);
        # a disc world refused for dressing, and a user's world for a style.
        made_files.append(os.path.join(folder, 'styles', '1023.txt'))
        bad, lines, _ = tool(190, 'world_style', {'world': 1023}, 900)
        kinds = [l for l in lines if 'thing' in l]
        if bad or not lines or lines[0].get('style') != 1023 or lines[-1].get('ok') is not True or len(kinds) < 3 or not all(k.get('per_1000', 0) > 0 for k in kinds):
            return f'world_style: {bad} {lines[:3]} {lines[-1:]}'
        bad, lines, _ = tool(191, 'world_style', {'world': 1023})
        if bad or lines[-1].get('kept') is not True or [l for l in lines if 'thing' in l] != kinds:
            return f'world_style the second time: {bad} {lines[-1:]}'
        with open(place_file, encoding='utf-8') as f:
            laid = f.read()
        bad, lines, _ = tool(192, 'world_dress', {'world': place, 'like': 1023, 'seed': 2, 'dry': True}, 900)
        last = lines[-1] if lines else {}
        if bad or last.get('ok') is not True or last.get('dry') is not True or last.get('written') is not False or last.get('dressed', 0) < 1 or not any('order' in l for l in lines):
            return f'world_dress dry: {bad} {lines}'
        place_proposal = os.path.join(folder, f'{place}.proposal.json')
        made_files.append(place_proposal)
        bad, lines, _ = tool(193, 'world_dress', {'world': place, 'like': 1023, 'seed': 2, 'propose': True, 'about': 'MCP dressing'}, 900)
        last = lines[-1] if lines else {}
        if bad or last.get('proposed') is not True or last.get('written') is not False or last.get('changes', 0) < 1 or not os.path.exists(place_proposal):
            return f'world_dress as a proposal: {bad} {lines}'
        with open(place_file, encoding='utf-8') as f:
            if f.read() != laid:
                return 'a dry or proposed world_dress wrote into the level'
        bad, lines, _ = tool(194, 'proposal_clear', {'world': place})
        if bad or os.path.exists(place_proposal):
            return f'proposal_clear of the dressing: {bad} {lines}'
        bad, lines, images = tool(195, 'world_looks', {'world': place, 'like': 1023, 'picture': True}, 600)
        last = lines[-1] if lines else {}
        if bad or last.get('ok') is not True or not isinstance(last.get('counts'), dict) or len(images) != 1 or not last.get('grid'):
            return f'world_looks: {bad} {lines} {len(images)} images'
        bad, lines, _ = tool(196, 'world_dress', {'world': 1023, 'like': 1023})
        if not bad or not lines or 'error' not in lines[0] or not lines[0].get('fix'):
            return f'world_dress on a disc world: {bad} {lines}'
        bad, lines, _ = tool(197, 'world_style', {'world': place})
        if not bad or not lines or 'error' not in lines[0] or not lines[0].get('fix'):
            return f'world_style of a user\'s world: {bad} {lines}'
        bad, lines, images = tool(198, 'world_style', {'world': 1023, 'picture': True}, 900)
        last = lines[-1] if lines else {}
        if bad or last.get('ok') is not True or len(images) != 1 or not last.get('grid') or not any('buildings' in l for l in lines):
            return f'world_style with its picture: {bad} {lines[-3:]} {len(images)} images'
        # Part 125: the game's own quests from the disc: the summary alone, side quests only, and a side that isn't true
        # or false refused.
        bad, lines, _ = tool(200, 'game_quests', {'summary': True}, 600)
        if bad or len(lines) != 1 or not lines[0].get('quests') or lines[0].get('quests') != lines[0].get('story', 0) + lines[0].get('side', 0) or 'all' not in lines[0].get('survey', {}) or not lines[0].get('unknown'):
            return f'game_quests summary: {bad} {lines}'
        every = lines[0]
        bad, lines, _ = tool(201, 'game_quests', {'side': True})
        if bad or len(lines) != every['side'] + 1 or any(l.get('side') is not True for l in lines[:-1]) or lines[-1].get('story') != 0 or any(not l.get('steps') for l in lines[:-1]):
            return f'game_quests side: {bad} {lines[:2]} {lines[-1:]}'
        a = ask(202, 'tools/call', {'name': 'game_quests', 'arguments': {'side': 'yes'}})
        if 'error' not in a and not a.get('result', {}).get('isError'):
            return f'game_quests with side "yes": {a}'
        # Part 125, a quest template across worlds: the errand made over part 124's village and farm (template_make
        # with worlds) and finished by the solver, the wood as it was; a template of pieces over worlds refused with
        # every file as it was; world and worlds both given refused.
        untemplated = {w: level_of(w) for w in across}
        bad, lines, _ = tool(203, 'template_make', {'worlds': [v, fm], 'template': 'errand', 'values': {'home': v, 'away': fm, 'quest': 'MCP basket', 'pay': 25}}, 600)
        head = lines[0] if lines else {}
        if bad or head.get('template') != 'errand' or head.get('ok') is not True or head.get('worlds') != [v, fm] or head.get('outline') != 'MCP basket' or head.get('home') != v \
                or head.get('finished') is not True or head.get('errors') != 0 or head.get('blanks', {}).get('pay') != '25' or not any(l.get('outline') == 'MCP basket' and l.get('files') for l in lines[1:]):
            return f'template_make with worlds: {bad} {lines[:3]}'
        templated = {w: level_of(w) for w in across}
        if templated[wd] != untemplated[wd] or templated[v] == untemplated[v] or '"MCP basket"' not in templated[v] or '"Tamsin the Weaver"' not in templated[fm]:
            return f'the files after template_make with worlds: {templated}'
        bad, lines, _ = tool(204, 'template_make', {'worlds': [v, fm], 'template': 'fetch'})
        if not bad or 'puts pieces into one world' not in lines[0].get('error', '') or lines[-1].get('ok') is not False or lines[-1].get('written') is not False or any(level_of(w) != templated[w] for w in across):
            return f'template_make of a template of pieces with worlds: {bad} {lines}'
        a = ask(205, 'tools/call', {'name': 'template_make', 'arguments': {'world': v, 'worlds': [v, fm], 'template': 'errand'}})
        if 'error' not in a and not a.get('result', {}).get('isError'):
            return f'template_make with world and worlds: {a}'
        # Part 104: houses you can enter. A kit house with a door piece in front of it written into a new world; its
        # interior made dry (nothing written), then made (the interior's file, the door sent to its Entry, a point back
        # out); a shed's door sent into it (into); a door there isn't and an into a world that isn't an interior
        # refused; and the interior's check.
        bad, lines, _ = tool(210, 'world_new', {'name': 'MCP houses'})
        town = lines[0].get('world', 0) if lines else 0
        if bad or not 91000 <= town <= 91999 or town in (world, place):
            return f'world_new for the houses: {lines}'
        made.append(town)
        town_text = 'neo-rs level 1\nname "MCP houses"\nstart at 0 0 -30\n' + '\n'.join(house_lines(1, 0, 0, 0, town)) + '\n' + HOUSES_SHED.format(town=town) + '\n'
        bad, lines, _ = tool(211, 'world_write', {'world': town, 'text': town_text})
        if bad or lines[-1].get('errors') != 0 or not lines[-1].get('written'):
            return f'world_write of the houses: {lines}'
        town_file = os.path.join(folder, f'{town}.txt')
        with open(town_file, encoding='utf-8') as f:
            written = f.read()
        bad, lines, _ = tool(212, 'world_interior', {'world': town, 'door': 8, 'dry': True}, 600)
        a = lines[0] if lines else {}
        if bad or len(lines) != 1 or a.get('ok') is not True or a.get('dry') is not True or a.get('written') is not False or a.get('made') is not True \
                or a.get('size_from') != 'house' or (a.get('house') or {}).get('id') != 6 or a.get('back_at') != [0, 0, -9.6] or a.get('lamps', 0) < 1:
            return f'world_interior dry: {bad} {lines}'
        inside = a.get('interior', 0)
        with open(town_file, encoding='utf-8') as f:
            if f.read() != written or os.path.exists(os.path.join(folder, f'{inside}.txt')):
                return 'a dry world_interior wrote'
        bad, lines, _ = tool(213, 'world_interior', {'world': town, 'door': 8, 'name': 'MCP inside'})
        a = lines[0] if lines else {}
        if bad or a.get('ok') is not True or a.get('written') is not True or a.get('interior') != inside or a.get('errors') != 0 or len(a.get('files', [])) != 2:
            return f'world_interior: {bad} {lines}'
        made.append(inside)
        with open(os.path.join(folder, f'{inside}.txt'), encoding='utf-8') as f:
            room = f.read()
        with open(town_file, encoding='utf-8') as f:
            outside = f.read()
        if '\ninterior\n' not in room or f'go {town} {a["back"]} exit' not in room or '"Entry"' not in room or f'door 8 go {inside} {a["entry"]} ' not in outside or '"Back from MCP inside"' not in outside:
            return f'the interior and the outside after world_interior: {room[:600]} / {outside[-600:]}'
        bad, lines, _ = tool(214, 'world_interior', {'world': town, 'door': 21, 'into': inside})
        a = lines[0] if lines else {}
        if bad or a.get('made') is not False or a.get('interior') != inside or a.get('written') is not True:
            return f'world_interior into: {bad} {lines}'
        with open(town_file, encoding='utf-8') as f:
            outside = f.read()
        if f'door 21 go {inside} ' not in outside:
            return f'the shed\'s door after into: {outside[-600:]}'
        bad, lines, _ = tool(215, 'world_interior', {'world': town, 'door': 99})
        if not bad or not lines or not lines[0].get('error') or not lines[0].get('fix'):
            return f'world_interior of a door there isn\'t: {bad} {lines}'
        bad, lines, _ = tool(216, 'world_interior', {'world': town, 'door': 21, 'into': place})
        if not bad or not lines or 'isn\'t an interior' not in lines[0].get('error', '') or not lines[0].get('fix'):
            return f'world_interior into a world that isn\'t an interior: {bad} {lines}'
        with open(town_file, encoding='utf-8') as f:
            if f.read() != outside:
                return 'a refused world_interior changed the outside'
        bad, lines, _ = tool(217, 'check', {'world': inside})
        if bad or lines[-1].get('errors') != 0:
            return f'check of the interior: {lines}'
        # Part 102: an editable copy of Meridell Village (its land and script; no window), its script listed, and a copy
        # of one of the user's worlds and the script of a world with none refused.
        bad, lines, _ = tool(220, 'world_copy', {'land': 1023}, 300)
        head = lines[0] if lines else {}
        if bad or head.get('land') != 1023 or head.get('kept') is not True or head.get('name') != 'Copy of Meridell Village' or not isinstance(head.get('world'), int):
            return f'world_copy: {bad} {lines}'
        copy = head['world']
        made.append(copy)
        with open(os.path.join(folder, f'{copy}.txt'), encoding='utf-8') as f:
            if 'base 1023 script\n' not in f.read():
                return 'world_copy wrote no base 1023 script'
        bad, lines, _ = tool(221, 'script_info', {'world': copy}, 300)
        chase = next((l for l in lines if l.get('trigger') == 17), {})
        if bad or not lines or lines[0].get('land') != 1023 or lines[0].get('kept') is not True or lines[0].get('triggers', 0) < 20 or 127 not in chase.get('reads', []) or 7 not in chase.get('sets', []) or chase.get('off') is not False:
            return f'script_info: {bad} {lines[:2]} {chase}'
        if not any(l.get('character') == 1 and l.get('name') == 'Heermedjet' and any(u.get('by') == 'trigger 17' for u in l.get('used_by') or []) for l in lines):
            return f'script_info lists no Heermedjet used by trigger 17: {[l for l in lines if l.get("character") in (0, 1)]}'
        bad, lines, _ = tool(222, 'world_copy', {'land': copy})
        if not bad or 'error' not in lines[0] or 'one of the user\'s' not in lines[0]['error']:
            return f'world_copy of a world of the user\'s: {bad} {lines}'
        bad, lines, _ = tool(223, 'script_info', {'world': world})
        if not bad or 'error' not in lines[0] or 'isn\'t built on a world of the game' not in lines[0]['error']:
            return f'script_info of a flat world: {bad} {lines}'
        # Part 86: the quest map of part 124's three worlds (no problems; its picture given back as an image), an event in
        # the wood that tests a flag nothing sets (the map narrowed to it: the problem, its operation on the farm's
        # pickup), the operation made and the map clean, a quest there isn't and campaign with no campaign refused.
        shot = os.path.abspath(os.path.join('private', 'shots', 'p86_mcp_map.png'))
        bad, lines, images = tool(230, 'quest_map', {'worlds': across, 'file': shot}, 300)
        head = lines[0] if lines else {}
        # (Part 125's errand over the village and farm, above, is a second quest there: only part 124's steps.)
        steps = [(l.get('step'), l.get('world')) for l in lines if l.get('kind') == 'step' and l.get('node', '').startswith("step:The mayor's hay:")]
        if bad or head.get('graph') != across or head.get('problems') != 0 or head.get('worlds') != across or steps != [(1, fm), (2, wd), (3, v)] or len(images) != 1 or not os.path.exists(shot):
            return f'quest_map of the three worlds: {bad} {lines[:3]} {steps} {len(images)}'
        if not any(l.get('edge') == 'door' and l.get('from') == f'world:{v}' and l.get('to') == f'world:{fm}' for l in lines) or not any(l.get('edge') == 'starts' and l.get('to') == "step:The mayor's hay:1" for l in lines):
            return f'quest_map has no door from the village to the farm, or nothing starts the quest: {[l for l in lines if "edge" in l]}'
        pick = next((l for l in lines if l.get('kind') == 'event' and l.get('world') == fm), {})
        bad, lines, _ = tool(231, 'world_change', {'world': wd, 'ops': [{'op': 'add', 'line': 'event _ box at 0 0 10 size 4 4 4 if step "The mayor\'s hay" = 2 and flag 9300 on do text "The wolf has gone."'}]})
        if bad or lines[-1].get('ok') is not True:
            return f'world_change adding the event that tests flag 9300: {lines}'
        bad, lines, images = tool(232, 'quest_map', {'worlds': across, 'flag': 9300, 'picture': False}, 300)
        probs = [l for l in lines if 'problem' in l]
        if bad or lines[0].get('flag') != '9300' or images or len(probs) != 1 or probs[0].get('problem') != 'unset' or probs[0].get('level') != 'error' or probs[0].get('ops') != [{'world': fm, 'op': 'add_action', 'id': pick.get('id'), 'action': 'flag 9300 on'}]:
            return f'quest_map narrowed to flag 9300: {bad} {lines}'
        op = dict(probs[0]['ops'][0])
        bad, lines, _ = tool(233, 'world_change', {'world': op.pop('world'), 'ops': [op]})
        if bad or lines[-1].get('ok') is not True:
            return f'world_change with the map\'s fix: {lines}'
        bad, lines, images = tool(234, 'quest_map', {'worlds': across, 'quest': "The mayor's hay", 'picture': False}, 300)
        if bad or lines[0].get('problems') != 0 or lines[0].get('quest') != "The mayor's hay" or not any(l.get('node') == 'flag:9300' for l in lines):
            return f'quest_map after the fix: {bad} {lines}'
        bad, lines, _ = tool(235, 'quest_map', {'worlds': across, 'quest': 'No such quest'})
        if not bad or 'no quest "No such quest"' not in lines[0].get('error', '') or "The mayor's hay" not in lines[0].get('fix', ''):
            return f'quest_map of a quest there isn\'t: {bad} {lines}'
        bad, lines, _ = tool(236, 'quest_map', {'campaign': True})
        if not bad or 'there is no campaign' not in lines[0].get('error', ''):
            return f'quest_map of the campaign with none: {bad} {lines}'
        p.stdin.close()
        if p.wait(timeout=20) != 0:
            return f'it ended with {p.returncode}'
        return None
    except queue.Empty:
        return 'no answer in time; it said: ' + ''.join(said)[-400:]
    finally:
        if p.poll() is None:
            p.kill()
        for w in made:
            remove_world_files(folder, w)
        for f in made_files:
            if os.path.exists(f):
                os.remove(f)
        if os.path.exists(os.path.join(folder, 'names.txt')):
            os.remove(os.path.join(folder, 'names.txt'))
        if os.path.isdir(report_dir) and not os.listdir(report_dir):
            os.rmdir(report_dir)
        if os.path.isdir(os.path.join(folder, 'styles')) and not os.listdir(os.path.join(folder, 'styles')):
            os.rmdir(os.path.join(folder, 'styles'))


def level_tools_json(env):
    """Part 65: --json on --level-catalog, --level-check and --level-script, and --level-schema: every line of each
    answer one JSON object, the fields as the guide says. The level and script files it wrote are taken away."""
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)

    def run(*args, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        return r.returncode, [json.loads(l) for l in r.stdout.splitlines()]

    level = os.path.join(folder, '91000.txt')
    script = os.path.join(folder, 'json-script.txt')
    try:
        code, kinds = run('--level-catalog', '--json')
        if code != 0 or not kinds or not all(set(k) == {'kind', 'count'} for k in kinds) or 'model' not in [k['kind'] for k in kinds]:
            return f'--level-catalog --json: {code} {kinds[:3]}'
        code, worlds = run('--level-catalog', 'world', '--json')
        if code != 0 or not worlds or not all(w['kind'] == 'world' and isinstance(w.get('world'), int) and w.get('line', '').startswith('world ') for w in worlds):
            return f'--level-catalog world --json: {worlds[:3]}'
        code, models = run('--level-catalog', 'model', '--json')
        if not any(isinstance(m.get('object'), int) and len(m.get('size', [])) == 3 for m in models):
            return f'--level-catalog model --json: {models[:3]}'
        with open(level, 'w', encoding='utf-8', newline='\n') as f:
            f.write('neo-rs level 1\nname "JSON scenario"\nstart at 0 0 0\nsolid 1 box at 0 0 10 size 4 2 4\nevent 2 enter do wait 1; frob 3\nhazard 3 at 0 0 20\n')
        code, problems = run('--level-check', '91000', '--json')
        errors = [p for p in problems if p.get('level') == 'error']
        warnings = [p for p in problems if p.get('level') == 'warning']
        if code != 1 or not errors or errors[0]['line'] != 5 or 'frob' not in errors[0]['message'] or not errors[0]['file'].endswith('91000.txt'):
            return f'--level-check --json errors: {code} {problems}'
        if not any(w['line'] == 6 and w.get('fix') for w in warnings) or problems[-1].get('errors') != len(errors) or problems[-1].get('warnings') != len(warnings):
            return f'--level-check --json warnings and totals: {problems}'
        code, schema = run('--level-schema')
        names = [f['name'] for f in schema[0]['lines']] if len(schema) == 1 else []
        if code != 0 or 'hazard' not in names or not schema[0]['actions'] or schema[0]['format'] != 'neo-rs level 1':
            return f'--level-schema: {code} {str(schema)[:200]}'
        code, fade = run('--level-schema', 'actions', 'fade')
        if fade[0]['forms'][0]['fields'][0] != {'name': 'SECONDS', 'type': 'number', 'optional': True, 'min': 0, 'max': 60, 'default': 0.5, 'about': 'seconds'}:
            return f'--level-schema actions fade: {fade}'
        with open(script, 'w', encoding='utf-8', newline='\n') as f:
            f.write('world open 91000\nwait 2\n# a comment\nlog hello there\nhero\nquit\n')
        code, steps = run('--level-script', script, '--json')
        by = {s.get('step'): s for s in steps}
        if code != 0 or by.get(4, {}).get('result') != ['hello there'] or by.get(4, {}).get('line') != 'log hello there' or 3 in by:
            return f'--level-script --json: {code} {steps}'
        if not by.get(5, {}).get('result', [''])[0].startswith('hero at') or steps[-1].get('exit') != 0 or steps[-1].get('steps') != 5:
            return f'--level-script --json: {steps}'
        return None
    finally:
        for f in (level, script, os.path.join(folder, '91000.land')):
            if os.path.exists(f):
                os.remove(f)


def live_link(env):
    """Part 70: the MCP server and the open game over the live link (the game in a hidden window, as the editor's
    scenarios run it, its script holding it open). The link off: with no game open, and with the game open after File
    > AI live link turned it off (kept as live_link off in the levels folder's level-editor.txt), live_state says so.
    The link on again (a script's link on, with a new key): live_state, live_select with frame, live_picture (its PNG
    whole and of its size), live_play from a point, live_read of the enter event's flag, value and quest step, and
    live_stop. A wrong key (the one from before the link was turned off and on) and a request with no key are refused
    and closed. The game gone: the link file it left says so. The pictures are kept in private/shots."""
    import base64
    import json
    import queue
    import socket
    import tempfile
    import threading
    import time
    folder = env['NEOPETS_LEVELS_DIR']
    link_file = os.path.join(folder, 'live-link.txt')
    settings = os.path.join(folder, 'level-editor.txt')
    if os.path.exists(link_file):
        os.remove(link_file)
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    server = subprocess.Popen([exe, '--mcp'], env=env, cwd=tempfile.gettempdir(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    answers, said, heard, seen = queue.Queue(), [], queue.Queue(), []
    threading.Thread(target=lambda: [answers.put(l) for l in server.stdout], daemon=True).start()
    threading.Thread(target=lambda: [said.append(l.decode('utf-8', 'replace')) for l in server.stderr], daemon=True).start()
    game = None
    asked = [0]

    def rpc(method, params=None, wait=90):
        asked[0] += 1
        server.stdin.write((json.dumps({'jsonrpc': '2.0', 'id': asked[0], 'method': method, **({'params': params} if params is not None else {})}) + '\n').encode('utf-8'))
        server.stdin.flush()
        a = json.loads(answers.get(timeout=wait))
        if a.get('id') != asked[0]:
            raise ValueError(f'answer {a.get("id")} to request {asked[0]}')
        return a

    def tool(name, args=None):
        a = rpc('tools/call', {'name': name, 'arguments': args or {}})
        if 'result' not in a:
            raise ValueError(f'{name}: {a}')
        texts = [json.loads(l) for c in a['result']['content'] if c['type'] == 'text' for l in c['text'].splitlines() if l.startswith('{')]
        return a['result']['isError'], texts, [c for c in a['result']['content'] if c['type'] == 'image']

    def game_said(words):
        while not heard.empty():
            seen.append(heard.get())
        return any(words in l for l in seen)

    def wait_for(test, seconds, what):
        end = time.time() + seconds
        while time.time() < end:
            if test():
                return
            time.sleep(0.2)
        raise ValueError(f'no {what} within {seconds} s; the game said: ' + ''.join(seen)[-500:])

    def link():
        with open(link_file, encoding='utf-8') as f:
            words = dict(l.split(' ', 1) for l in f.read().splitlines() if l.startswith(('port ', 'key ')))
        return int(words['port']), words['key'].strip()

    def raw(port, first):
        # One line sent, everything the game says until it closes the connection.
        with socket.create_connection(('127.0.0.1', port), timeout=10) as s:
            s.sendall((first + '\n').encode('utf-8'))
            got = b''
            while True:
                b = s.recv(65536)
                if not b:
                    return got.decode('utf-8', 'replace')
                got += b

    def cli(*args):
        # --level-live, the same requests from the command line.
        return subprocess.run([exe, '--level-live', *args], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=60)

    def picture(name):
        bad, lines, images = tool('live_picture')
        if bad or len(images) != 1 or images[0]['mimeType'] != 'image/png':
            return f'live_picture: {lines}'
        data = base64.b64decode(images[0]['data'])
        problem = png_problem(data, lines[-1].get('width'), lines[-1].get('height'))
        if problem or lines[-1]['width'] < 320 or lines[-1]['height'] < 200:
            return f'live_picture: {problem} {lines[-1]}'
        with open(os.path.join('private', 'shots', name), 'wb') as f:
            f.write(data)
        return None

    off = "isn't open with its live link on"
    try:
        a = rpc('initialize', {'protocolVersion': '2025-06-18', 'capabilities': {}, 'clientInfo': {'name': 'scenarios', 'version': '1'}})
        if 'live_state' not in a['result']['instructions']:
            return f'initialize: {a}'
        server.stdin.write((json.dumps({'jsonrpc': '2.0', 'method': 'notifications/initialized'}) + '\n').encode('utf-8'))
        server.stdin.flush()
        # The link off: no game open.
        bad, lines, _ = tool('live_state')
        if not bad or off not in lines[0].get('error', '') or 'File > AI live link' not in lines[0].get('fix', ''):
            return f'live_state with no game: {bad} {lines}'
        r = cli('state')
        if r.returncode != 1 or off not in json.loads(r.stdout).get('error', ''):
            return f'--level-live state with no game: {r.returncode} {r.stdout!r} {r.stderr[-300:]!r}'
        r = cli('{"do": "select"}')
        if r.returncode != 2 or 'piece' not in json.loads(r.stdout).get('error', ''):
            return f'--level-live select with no piece: {r.returncode} {r.stdout!r}'
        script ='world open 91000\nwait 2\nfilemenu link\nlog the link is off now\nwait 10\nlink on\nwait 2\nlink\nwait 400\n'
        genv = dict(env, NEOPETS_EDITOR_SCRIPT=script, NEOPETS_REED_FIELD='1', NEOPETS_NO_MOVIES='1', NEOPETS_DEV_MODE='1', NEOPETS_BACKGROUND_INPUT='1', NEOPETS_HIDDEN_WINDOW='1')
        game = subprocess.Popen([exe, '--play', '--pack', '909'], env=genv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        threading.Thread(target=lambda: [heard.put(l.decode('utf-8', 'replace')) for l in game.stdout], daemon=True).start()
        # On as the game starts (the setting kept on), then File > AI live link turns it off, kept so.
        wait_for(lambda: os.path.exists(link_file), 180, 'link file as the game started')
        _, key_before = link()
        wait_for(lambda: game_said('script: the link is off now'), 180, '"the link is off now"')
        wait_for(lambda: not os.path.exists(link_file), 10, 'link file taken away')
        with open(settings, encoding='utf-8') as f:
            if 'live_link off' not in f.read():
                return 'File > AI live link didn\'t keep "live_link off" in the settings file'
        bad, lines, _ = tool('live_state')
        if not bad or off not in lines[0].get('error', ''):
            return f'live_state with the game open and its link off: {bad} {lines}'
        # On again for the run, with a new key.
        wait_for(lambda: os.path.exists(link_file), 30, 'link file after link on')
        port, key = link()
        if key == key_before or len(key) != 32:
            return f'the key after the link came on again: {key} (before {key_before})'
        bad, lines, _ = tool('live_state')
        st = lines[0] if lines else {}
        if bad or st.get('world') != 91000 or st.get('name') != 'Live' or st.get('editor') is not True or st.get('playtest') is not False or st.get('pieces') != 4:
            return f'live_state: {lines}'
        eye = st['camera']['eye']
        # Select the box and frame it.
        bad, lines, _ = tool('live_select', {'piece': 1, 'frame': True})
        st = lines[0] if lines else {}
        sel = st.get('selected', [])
        if bad or len(sel) != 1 or sel[0].get('piece') != 1 or sel[0].get('kind') != 'box' or sel[0].get('at') != [0, 0, 10] or sel[0].get('size') != [4, 2, 4]:
            return f'live_select: {lines}'
        cam = st['camera']
        if cam['eye'] == eye or math.dist(cam['at'], [0, 1, 10]) > 1.5:
            return f'live_select with frame left the view at {cam} (it was at {eye})'
        bad, lines, _ = tool('live_select', {'piece': 99})
        if not bad or 'no piece 99' not in lines[0].get('error', ''):
            return f'live_select of a piece that isn\'t there: {bad} {lines}'
        problem = picture('p70_live_editor.png')
        if problem:
            return problem
        # A play-test from point 2, its state read, and back to the editor.
        bad, lines, _ = tool('live_play', {'point': 2})
        st = lines[0] if lines else {}
        hero = st.get('hero', [0, 0, 0])
        if bad or st.get('playtest') is not True or st.get('editor') is not False or abs(hero[0] - 20) > 0.5 or abs(hero[2] - 10) > 0.5:
            return f'live_play from point 2: {lines}'
        time.sleep(1.5)
        bad, lines, _ = tool('live_read', {'flags': [300, 301]})
        r = lines[0] if lines else {}
        if bad or r.get('playtest') is not True or r.get('flags') != {'300': True, '301': False} or 300 not in r.get('flags_on', []) or r.get('values', {}).get('coins') != 3:
            return f'live_read: {lines}'
        bell = [q for q in r.get('quests', []) if q.get('name') == 'Bell']
        if not bell or bell[0].get('step') != 1 or bell[0].get('done') is not False or 'Ring the bell' not in (bell[0].get('objective') or ''):
            return f'live_read\'s quests: {r.get("quests")}'
        if not any('play-test from point 2' in l for l in r.get('log', [])) or not any(l.startswith('Values: coins = 3') for l in r.get('watch', [])):
            return f'live_read\'s log and watch: {r.get("log")} {r.get("watch")}'
        problem = picture('p70_live_play.png')
        if problem:
            return problem
        bad, lines, _ = tool('live_play')
        if not bad or 'play-test is running' not in lines[0].get('error', ''):
            return f'live_play while one runs: {bad} {lines}'
        bad, lines, _ = tool('live_stop')
        st = lines[0] if lines else {}
        if bad or st.get('editor') is not True or st.get('playtest') is not False or st.get('world') != 91000:
            return f'live_stop: {lines}'
        # A wrong key (the one from before) and no key: refused, and the connection closed.
        for first in (json.dumps({'key': key_before}), json.dumps({'id': 1, 'do': 'state'}), 'hello'):
            got = raw(port, first)
            answer = json.loads(got.splitlines()[0]) if got.strip() else {}
            if not answer.get('error', '').startswith('refused') or key in got or len(got.splitlines()) != 1:
                return f'{first} as the first line was answered {got!r}'
        # The right key, by hand as the guide's protocol says.
        with socket.create_connection(('127.0.0.1', port), timeout=10) as s:
            s.sendall((json.dumps({'key': key}) + '\n' + json.dumps({'id': 'x', 'do': 'state'}) + '\n').encode('utf-8'))
            got = b''
            while got.count(b'\n') < 2:
                b = s.recv(65536)
                if not b:
                    break
                got += b
            hi, st = [json.loads(l) for l in got.decode('utf-8').splitlines()[:2]]
            if hi.get('ok') is not True or st.get('id') != 'x' or st.get('world') != 91000:
                return f'the protocol by hand: {got[:300]!r}'
        # The command line: the entry point picked, and a picture to a file.
        r = cli('{"do": "select", "piece": 2}')
        st = json.loads(r.stdout) if r.stdout.strip() else {}
        if r.returncode != 0 or [s.get('piece') for s in st.get('selected', [])] != [2]:
            return f'--level-live select: {r.returncode} {r.stdout!r} {r.stderr[-300:]!r}'
        shot = os.path.abspath(os.path.join('private', 'shots', 'p70_live_cli.png'))
        r = cli('picture', '--out', shot)
        st = json.loads(r.stdout) if r.stdout.strip() else {}
        if r.returncode != 0 or 'png' in st or not os.path.exists(shot):
            return f'--level-live picture --out: {r.returncode} {r.stdout[:300]!r}'
        with open(shot, 'rb') as f:
            problem = png_problem(f.read(), st.get('width'), st.get('height'))
        if problem:
            return f'--level-live picture --out: {problem}'
        # The game gone: its link file left behind says so.
        game.kill()
        game.wait(timeout=20)
        bad, lines, _ = tool('live_state')
        if not bad or "isn't running" not in lines[0].get('error', ''):
            return f'live_state with the game gone: {bad} {lines}'
        server.stdin.close()
        if server.wait(timeout=20) != 0:
            return f'the server ended with {server.returncode}'
        return None
    except queue.Empty:
        return 'no answer in time; the server said: ' + ''.join(said)[-400:]
    finally:
        for p in (server, game):
            if p is not None and p.poll() is None:
                p.kill()
        if os.path.exists(link_file):
            os.remove(link_file)


PY_DRIVERS = {'mcp': mcp_server, 'json': level_tools_json, 'live': live_link}

# Bug report 406 (the user: "If I close my editor it forgets the undo and redos, so I have to manually delete or undo
# stuff"): in a world of its own, three points added (one batch each) and one undone, the editor closed to play and
# opened again: the two undo steps and the redo step are still there. The game quits and starts again: they come back
# from the levels folder (history/91000), and the redo step is done. The world's file is then changed outside the
# editor (a line added, as a text editor or an AI's tools would): the next opening has that change as one more undo
# step, whose undo takes the file back to how the editor left it. The steps' files are taken away after.
R406 = os.path.join(LEVELS, 'r406')
TEST_LEVELS['r406'] = {91000: 'name "Kept steps"\nstart at 0 0 0\nsolid 1 box at 0 0 10 size 2 2 2\n'}
EDITOR_SCRIPTS['r406a'] = '''world open 91000
wait 6
editor
wait 3
history
op [{"op": "add", "line": "point _ at 5 0 5"}]
wait 1
op [{"op": "add", "line": "point _ at 6 0 5"}]
wait 1
op [{"op": "add", "line": "point _ at 7 0 5"}]
wait 1
undo
wait 1
history
play
wait 3
editor
wait 3
history
'''
EDITOR_SCRIPTS['r406b'] = '''world open 91000
wait 6
editor
wait 3
history
redo
wait 1
history
'''
EDITOR_SCRIPTS['r406c'] = '''world open 91000
wait 6
editor
wait 3
history
undo
wait 1
history
'''


def undo_steps_kept(env):
    """Report 406: the editor's undo and redo steps kept when it closes (`EDITOR_SCRIPTS['r406a']`), across quitting
    the game (`r406b`, from the levels folder's history/91000), and a change made to the file while the editor was shut
    as one more undo step (`r406c`)."""
    env = dict(env, NEOPETS_EDITOR_HISTORY='1')
    folder = env['NEOPETS_LEVELS_DIR']
    level = os.path.join(folder, '91000.txt')
    steps = os.path.join(folder, 'history', '91000')
    made = []

    def run(name):
        path = os.path.join(folder, name + '-script.txt')
        made.append(path)
        with open(path, 'w', encoding='utf-8', newline='\n') as f:
            f.write(EDITOR_SCRIPTS[name])
        r = subprocess.run([exe, '--level-script', path], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
        out = r.stdout + r.stderr
        if 'panicked' in out:
            raise RuntimeError('the game panicked: ' + out[out.index('panicked'):][:300])
        return out

    def history(out):
        return [(int(u), int(r), p.split()) for u, r, p in re.findall(r'^script: history undo (\d+) redo (\d+) \| pieces ([\d ]*)$', out, re.M)]

    def kept(out):
        return re.findall(r'^script: kept steps of 91000: undo (\d+) redo (\d+)( \(the file changed while the editor was shut: one of them\))?$', out, re.M)

    def clear():
        # The kept steps, and the versions the editor kept as it opened (part 67).
        for kind in ('history', 'versions'):
            d = os.path.join(folder, kind, '91000')
            if os.path.isdir(d):
                for f in os.listdir(d):
                    os.remove(os.path.join(d, f))
                os.rmdir(d)
            if os.path.isdir(os.path.join(folder, kind)) and not os.listdir(os.path.join(folder, kind)):
                os.rmdir(os.path.join(folder, kind))

    try:
        clear()
        out = run('r406a')
        h = history(out)
        if len(h) != 3 or h[0][:2] != (0, 0) or h[1][:2] != (2, 1) or len(h[1][2]) != 3 or h[2] != h[1]:
            return f'the steps before and after the editor closed and opened again: {h} {out[-1500:]}'
        if kept(out) != [('2', '1', '')]:
            return f'the opening\'s kept steps: {kept(out)}'
        listing = os.path.join(steps, 'steps.txt')
        if not os.path.exists(listing):
            return f'no {listing} after the game quit'
        with open(listing, encoding='utf-8') as f:
            lines = f.read().splitlines()
        if lines[:1] != ['neo-rs editor history 1'] or len(lines) != 4 or len(lines[2].split()) != 3 or len(lines[3].split()) != 2:
            return f'{listing}: {lines}'
        out = run('r406b')
        h = history(out)
        if len(h) != 2 or h[0][:2] != (2, 1) or h[1][:2] != (3, 0) or len(h[1][2]) != 4:
            return f'the steps after the game started again, and the redo: {h} {out[-1500:]}'
        if kept(out) != [('2', '1', '')]:
            return f'the second run\'s kept steps: {kept(out)}'
        with open(level, encoding='utf-8') as f:
            before = f.read()
        with open(level, 'a', encoding='utf-8', newline='\n') as f:
            f.write('point 50 at 9 0 9\n')
        out = run('r406c')
        h = history(out)
        if len(h) != 2 or h[0][:2] != (4, 0) or '50' not in h[0][2] or h[1][:2] != (3, 1) or '50' in h[1][2] or len(h[1][2]) != 4:
            return f'the steps with the file changed while the editor was shut, and its undo: {h} {out[-1500:]}'
        if kept(out) != [('4', '0', ' (the file changed while the editor was shut: one of them)')]:
            return f'the third run\'s kept steps: {kept(out)}'
        with open(level, encoding='utf-8') as f:
            after = f.read()
        if 'point 50' in after or after.count('point ') != before.count('point '):
            return f'the file after undoing the outside change: {after}'
        return None
    finally:
        for f in made:
            if os.path.exists(f):
                os.remove(f)
        clear()


PY_DRIVERS['r406'] = undo_steps_kept
SCENARIOS.append(("bug report 406: the editor keeps its undo and redo steps when it closes and when the game quits (two undo steps and a redo step "
                  "back after closing to play and opening again, and after the game started again; the redo done), and a change made to the world's file "
                  "while the editor was shut is one more undo step, whose undo takes the file back",
                  "this build's own level editor (part 25's Undo and Redo, part 67's reload of a file changed outside; not the game's)",
                  0, 91000, ['--py', 'r406'], {'NEOPETS_LEVELS_DIR': R406, 'NEOPETS_NO_MOVIES': '1'}, None))

# Bug report 407 (the user: "I want a scroll bar for the hierarchy and the assets tabs and for the models too and
# inspector"): in Meridell Village (1023) with 120 points and a character of the user's (a long Hierarchy and a long
# Inspector), the Project panel on All worlds' models, in a window of 1000 by 600: each list's bar shown, the
# Hierarchy's thumb dragged from the bottom (where picking the character took it) half way up, a click on the track
# above it paging back, the tiles', the Inspector's and the folders' tracks clicked below their thumbs; the panels
# pictured before and after.
TEST_LEVELS['r407'] = {1023: ''.join(f'point {i} at {-60 + i * 0.5} 30 600\n' for i in range(1, 121))
                       + 'add 121 character 914 0 at -40 30 605 turn 180 0 0\nname 121 "Lucy"\n'}
EDITOR_SCRIPTS['r407'] = '''world warp 1023
wait 8
editor
wait 30
add folder 8
wait 3
pick 121
wait 2
bar print
shot private/shots/r407_bars.png
bar hierarchy at 0.95
down
bar hierarchy at 0.5
wait 0.5
up
wait 1
bar print
bar hierarchy at 0.01
down
up
wait 1
bar print
bar tiles at 0.99
down
up
wait 1
bar inspector at 0.99
down
up
wait 1
bar print
shot private/shots/r407_scrolled.png
bar folders at 0.99
down
up
wait 1
bar print
'''


def bars_scroll(out):
    """Report 407: the bars said where each list is (`bar print`, five times): the Hierarchy at its end after the pick,
    its thumb dragged half way up, a page back up from a click above it; the tiles, the Inspector and then the folders'
    tree paged on by clicks below their thumbs; the pictures written."""
    said = re.findall(r'^script: bar (\w+): (-?\d+) to (\d+) of (\d+) in view; the bar (shown|hidden)', out, re.M)
    if len(said) != 20:
        return f'{len(said)} bar lines, not 20: {out[-2500:]}'
    rounds = [{b: (int(f), int(l), int(t), s == 'shown') for b, f, l, t, s in said[k:k + 4]} for k in range(0, 20, 4)]
    first, dragged, paged, clicked, folders = rounds
    h = first['Hierarchy']
    shown = h[1] - h[0]
    last = h[2] - shown
    if not h[3] or h[2] < 120 or h[0] < 0.8 * last:
        return f'the Hierarchy\'s bar at first (at its end, the character picked): {h}'
    d = dragged['Hierarchy']
    if not (0.35 * last <= d[0] <= 0.65 * last):
        return f'the Hierarchy\'s thumb dragged half way: {d} (the last first row {last})'
    p = paged['Hierarchy']
    if p[0] != max(d[0] - (shown - 1), 0):
        return f'a click above the Hierarchy\'s thumb: {p} after {d}'
    t0, t1 = first['Tiles'], clicked['Tiles']
    if not t0[3] or t0[0] != 0 or t1[0] != min(t0[1] - 1, t0[2] - t0[1]):
        return f'the tiles\' bar, then a click below its thumb: {t0} {t1}'
    i0, i1 = first['Inspector'], clicked['Inspector']
    if not i0[3] or i0[0] != 0 or abs(i1[0] - min(i0[1] - 1, i0[2] - i0[1])) > 1:
        return f'the Inspector\'s bar, then a click below its thumb: {i0} {i1}'
    f0, f1 = first['Folders'], folders['Folders']
    if not f0[3] or f0[0] != 0 or f1[0] != min(f0[1] - 1, f0[2] - f0[1]):
        return f'the folders\' bar, then a click below its thumb: {f0} {f1}'
    for f in ('r407_bars.png', 'r407_scrolled.png'):
        path = os.path.join('private', 'shots', f)
        if not os.path.exists(path):
            return f'no picture {path}'
    return None


SCENARIOS.append(("bug report 407: scroll bars on the editor's Hierarchy, the Project panel's folders and tiles (the models) and the Inspector: each shown "
                  "where its list is longer than its view, the Hierarchy's thumb dragged half way and a page back from a click on its track, the tiles, "
                  "the Inspector and the folders paged by clicks below their thumbs",
                  "this build's own level editor (Unity's scroll bars; not the game's)", 0, 1023, ['--level-script', 'r407'],
                  {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'r407'), 'NEOPETS_WINDOW': '1000x600'}, bars_scroll))


# Bug reports 408 and 409 (the user, in Fyora's Library, world 1299: "The background is missing."): the five placed
# objects of pack 1299 are the starry void around the endless staircase (a dark starfield shell, a misty purple cloud
# shell and three grey wisp shells). They stayed in state 3, so nothing drew them and sky dome 1's blue sky and sea
# showed behind the stairs. The puzzle's build turns them on (SPEC-0028 Pack 1299 looping-door puzzle, Resets), and
# their cloud and wisp layers, which no pixel of passes the alpha test, draw blended (SPEC-0003 TEST) as the GS blends
# display bytes (`pass1::layer`, over the far sprites' dark floor). Pictured in the Original grade (NEOPETS_GFX) from
# the report's eye at the door; the top right of the picture, sky before, is to be the void: no dome blue there, and
# the void's purple mist (blue and red above green on the whole).
def void_behind_stairs(out):
    if 'stair puzzle of 1299: 5 placed objects on' not in out:
        return f'the puzzle did not turn the placed objects on: {out[-1500:]}'
    path = os.path.join('private', 'shots', 'r408_void.png')
    if not os.path.exists(path):
        return f'no picture {path}'
    w, h, bpp, rows = png_rows(path)
    px = [rows[y][x * bpp:x * bpp + 3] for y in range(int(h * 0.12), int(h * 0.45), 4) for x in range(int(w * 0.62), w, 4)]
    blue = sum(1 for r, g, b in px if b > r + 40 and b > g + 15 and b > 120)
    mean = [sum(p[k] for p in px) / len(px) for k in range(3)]
    if blue > 0.02 * len(px):
        return f'{blue} of {len(px)} pixels of the sky corner are the dome\'s blue (mean {mean})'
    if not (mean[2] > mean[1] and mean[0] > mean[1] - 4 and 25 < sum(mean) / 3 < 200):
        return f'the sky corner\'s mean colour {mean} is not the void\'s purple mist'
    return None


SCENARIOS.append(("bug reports 408 and 409: in Fyora's Library (1299) the starry void is behind the endless staircase, its five placed objects turned on "
                  "by the puzzle's build with their misty layers blended, not sky dome 1's blue sky and sea",
                  "SPEC-0028 Pack 1299 looping-door puzzle (Resets: the build re-activates every placed object; the spin and the offset); SPEC-0003 TEST "
                  "(a pixel failing the alpha test is still blended); SPEC-0046 Sky domes (dome 1 for 1299, drawn first, covered by everything)",
                  0, 1299, ['--window', '--pack', '1299', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'r408_void.png')],
                  {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_GFX': '2,1,0,0,0', 'NEOPETS_FREECAM': '-113.66,64.68,-79.33,0.3586,-0.0118,90'}, void_behind_stairs))


# Bug report 415 (the user, in the Altador tower, world 1411: "The window shows only purple"): outside the tower's
# windows stands a card of the level (scene part 288, environment-mapped, the ordinary blend, vertex colour
# (38, 0, 51) at alpha 96 of 128). No pixel of it passes the alpha test, so the original lays it over sky dome 3's
# yellow cloudy sky as a see-through purple wash (SPEC-0003 TEST; blended as the GS blends display bytes, `pass1::layer`,
# over a sky's brightness, `pass1::ENV_LAYER_FLOOR`); drawn solid with the 0.5 mask, it hid the sky behind a flat
# purple (77, 0, 76). Pictured in the Original grade (NEOPETS_GFX) from the report's eye at the window: inside the
# window the purple is gone (green well above 0), the sky is warm (red above green) and the dome's clouds show through
# (not one flat colour).
def window_sky(out):
    if 'ENVLAYER 1411 part 288 ' not in out:
        return 'the sky card (1411 part 288) was not drawn as a blended layer'
    path = os.path.join('private', 'shots', 'r415_window.png')
    if not os.path.exists(path):
        return f'no picture {path}'
    w, h, bpp, rows = png_rows(path)
    px = [rows[y][x * bpp:x * bpp + 3] for y in range(int(h * 0.05), int(h * 0.45), 3) for x in range(int(w * 0.47), int(w * 0.58), 3)]
    mean = [sum(p[k] for p in px) / len(px) for k in range(3)]
    flat = sum(1 for r, g, b in px if g < 8)
    spread = max(sum(p) for p in px) - min(sum(p) for p in px)
    if flat > 0.05 * len(px):
        return f'{flat} of {len(px)} pixels in the window are the flat purple (no green; mean {mean})'
    if not (mean[1] > 30 and mean[0] > mean[1] + 10):
        return f"the window's mean colour {mean} is not the evening sky"
    if spread < 30:
        return f'the window is one flat colour (spread {spread}, mean {mean})'
    return None


SCENARIOS.append(("bug report 415: in the Altador tower (1411) the evening sky shows through the window, the card outside it blended over sky dome 3, "
                  "not a flat purple",
                  "SPEC-0003 TEST (a pixel failing the alpha test is still blended and writes no depth); SPEC-0046 Sky domes (dome 3 for 1411, drawn first)",
                  0, 1411, ['--window', '--pack', '1411', '--screenshot-at', '8', '--screenshot', os.path.join('private', 'shots', 'r415_window.png')],
                  {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_GFX': '2,1,0,0,0', 'NEOPETS_TRACE_LAYER': '1', 'NEOPETS_FREECAM': '-68.954,153.004,142.686,0.4385,0.3931,90'}, window_sky))

# Bug reports 416 to 421 (the user, in the Mortog shrine 1363 and Fyora's shrine garden 1398). One run: 1363 with the
# Mortog puzzle done (692) and the Darkest Faerie's spell on its world (216 with 332, the music selector 10 test),
# every enemy defeated on tick 20 (its Minions include entities 13, 14 and 15), the hero at the shrine door and
# Square, so the exterior is replaced by 1398.
SHRINE_RUN = (400, 1363, ['--flag', '692', '--flag', '216', '--flag', '332'],
              {'NEOPETS_TRACE_KILL': '20', 'NEOPETS_TRACE_PLACE': '40:0.318,447.83', 'NEOPETS_TRACE_SQUARE': '60',
               'NEOPETS_TRACE_SLOTS': '1', 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_SKIN': '1',
               'NEOPETS_TRACE_PLACED': '1398:16-16'})

# 418 to 421: on the tick 1398 arrived, the script's dead list still held 1363's (its defeated Minions 13 to 15), so
# 1398's stage 2 helper counted its own AI 13 to 15 dead, finished stage 2 unplayed (flag 721) and loaded the
# Miamice over stage 1's Drackonacks; finishing stage 1 later loaded stage 2's Minions over the Miamice. The lists
# are now refreshed before the world's Update.
SCENARIOS.append(("bug reports 418 to 421: crossing from the Mortog shrine (1363) into Fyora's shrine garden (1398) keeps stage 1: "
                  "the Drackonacks load and stage 2 is not finished by 1363's defeated Minions",
                  "SPEC-0043 1398 (Init's thread 6 for the first unfinished stage; the stage 2 helper's count of dead AI 13 to 15); "
                  "SPEC-0030 row 45 (IsAI_Dead reads the current world's characters and kill memory)",
                  *SHRINE_RUN,
                  both(both(has(r'replacing the exterior with slot 174 \(pack 1398\)'), has(r'region 1399 for slot 0 of 1398')),
                       lacks(r'flags on \[[^\]]*\b721\b'))))

# 417: 1398's Init stops effect 16 (the light trigger 37 starts on the hero's arrival) on both flag-106 branches; it
# had stayed on from the load bind, a beam of light in the hall.
SCENARIOS.append(("bug report 417: no beam of light in Fyora's shrine garden hall (1398): its Init stops effect 16",
                  "SPEC-0043 1398 Init (both branches then StopEffect(16)); trigger 37 (StartEffect(16))",
                  *SHRINE_RUN,
                  both(has(r'PLACED tick 300 world 1398: 0 active'), lacks(r'PLACED tick [23]00 world 1398: [1-9]'))))

# 416: in a world under the Darkest Faerie's spell every character of a block takes the override skin colours, lavender
# and plum (SPEC-0040 Behavior 26 item 5). The Mortogs' bodies read those two slots, so they were purple frogs; this
# build keeps their own colours (class 39, like the Undead Draik's class 12), while the Minions still take the spell's.
SCENARIOS.append(("bug report 416: the Mortogs of the Mortog shrine (1363) keep their own green under the Darkest Faerie's spell; "
                  "the Minions there still take its skin colours",
                  "SPEC-0040 Behavior 26 item 5 (the override set); this build: class 39 (Mortog) exempt after the user's report",
                  *SHRINE_RUN,
                  both(both(count(r'SKIN "" of pack 1363 slot 255: selector Some\(10\), override true', 0),
                            has(r'SKIN "" of pack 1363 slot 255: selector Some\(10\), override false')),
                       has(r'SKIN "Minion \w+" of pack 1363 slot 0: selector Some\(10\), override true'))))

# Bug report 422 (the user, in the Mortog shrine 1363: "This isn't bouncy. I should be able to bounce on this to jump
# higher"): the red awning under the hero is a ground patch of kind 17, the game's bounce pad, which this build had not
# built. Tor stands on it (208.07, 331.78, height 7.52) and jumps on tick 60: an ordinary jump (top about 10.7) lands
# back on it in state 56, dips and rises, and the bounce throws him to about 15.1, 7.6 over the pad.
SCENARIOS.append(("bug report 422: the awnings of the Mortog shrine (1363) are bounce pads: a jump onto one dips the hero and "
                  "throws him about 7.7 high",
                  "SPEC-0033 Behaviors 10 and 50 (state 56, ground kind 17); user report 422",
                  200, 1363, ['--start', '208.07,331.78,7.53'],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_CROSS': '60'},
                  both(both(has(r'pos \(\s+208\.\d+\s+7\.\d+\s+331\.\d+\) state 56 '),
                            has(r'pos \(\s+208\.\d+\s+1[45]\.\d+\s+331\.\d+\) state  7 ')),
                       lacks(r'pos \(\s+208\.\d+\s+1[6-9]\.\d+\s+331\.\d+\)'))))

# Bug report 423 (the user, in the Mortog shrine 1363: "These frogs can get too far away from the plate since they are
# always loaded in ... Can you put a limit on how far they can get??"): SPEC-0029 Behavior 3's Mortogs walk the whole
# world's mesh. This build keeps their goals within a leash of 70 round the Mortog zone's centre (mortog.rs LEASH; 40
# until the user asked for 70 on 2026-12-14). The
# hero stands where the report was made for ten minutes; every 600 ticks the farthest Mortog from the zone's centre is
# printed, and it stays within the leash (70 and a little for a walker's step past its goal).
def mortogs_leashed(out):
    far = [float(m) for m in re.findall(r'MORTOGS tick \d+ zone \([^)]*\) radius [\d.]+ leash 70: farthest ([\d.]+);', out)]
    if len(far) < 25:
        return f'{len(far)} MORTOGS lines with the leash, wanted 25 or more'
    if max(far[1:]) > 72.0:
        return f'a Mortog {max(far[1:]):.1f} from the zone centre (the leash is 70): {far}'
    return None


SCENARIOS.append(("bug report 423: the Mortogs of the Mortog shrine (1363) stay within 70 of their zone's centre over ten minutes",
                  "SPEC-0029 Behavior 3 (the idle pick, the zone rule, the hold's end); this build: a leash of 70 after the user's report",
                  18000, 1363, ['--start', '-56.34,244.29,0.18'],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_MORTOGS': '600', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1'},
                  mortogs_leashed))

# Bug report 431 (the user: "if I hold down LT to strafe and then jump it will loop the jumping grunt noise every .2
# seconds"): the take-off voice (cue 10 of the hero's voice bank, Tor's 348) starts when the hero goes from the ground
# into a jump state, and the strafe jumps 43 to 46 were not counted as in the air, so each of their ticks was a new
# take-off. With L2 held from tick 60 and Cross on tick 200 Tor strafe-jumps once (SPEC-0033 section 11): one cue 10,
# and a landing cue (60 to 69 on the main bank) after it, as Behavior 50's landing phases play.
def strafe_jump_grunt(out):
    cues = [(int(t), int(b), int(c)) for t, b, c in re.findall(r'^CUE tick (\d+): block (\d+) cue (\d+) ', out, re.M)]
    if not re.search(r'^\s*2[0-4]\d pos .* state 4[3-6] ', out, re.M):
        return 'no strafe jump (states 43 to 46) after the press on tick 200'
    grunts = [t for t, b, c in cues if b == 348 and c == 10 and t >= 195]
    if len(grunts) != 1:
        return f'the take-off voice started {len(grunts)} times, on ticks {grunts[:12]}'
    lands = [t for t, b, c in cues if b == 347 and 60 <= c <= 69 and t > grunts[0]]
    return None if lands else 'no landing cue after the strafe jump'


SCENARIOS.append(("bug report 431: a strafe jump (L2 held) plays Tor's take-off grunt once, and its landing sound",
                  "SPEC-0033 section 11 (the strafe jumps share Behavior 50's launch and landing phases); user report 431",
                  320, 934, [],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_L2': '60', 'NEOPETS_TRACE_CROSS': '200', 'NEOPETS_TRACE_VOICES': '1'},
                  strafe_jump_grunt))

# The enemy audit of 2026-12-14 (the user: "Yes, check them"), two of its fixes. (1) The Restless Spirit's drain is
# the loop strike (sequencer state 14), whose slot flag 0x20 gives the hero the block reaction without the shield's
# damage cut: he takes the full 10 and stays standing (state 1), with no hit reaction (it was state 17 and a plain hit).
def spirit_drain_blocks(out):
    drains = re.findall(r'hero took (\d+) \(slot 0(, block reaction)?\) on tick (\d+)', out)
    if len(drains) < 3:
        return f'{len(drains)} drains, wanted 3 or more'
    plain = [int(t) for _, r, t in drains if not r]
    if plain:
        return f'drains with no block reaction on ticks {plain}'
    states = {int(t): int(s) for t, s in re.findall(r'^ +(\d+) pos \(.*?\) state +(\d+)', out, re.M)}
    hurt = [int(t) for _, _, t in drains if any(states.get(int(t) + k) == 17 for k in range(4))]
    return f'the hero took a hit reaction after the drains of ticks {hurt}' if hurt else None


SCENARIOS.append(("enemy audit: the Restless Spirit's drain gives Tor the block reaction and its full damage (990)",
                  "SPEC-0038 Behavior 13 sequencer state 14 (the loop strike, slot flag 0x20); SPEC-0064 Restless Spirit",
                  700, 990, ['--start', '99.7,24'],
                  {'NEOPETS_TRACE_ATTACKS': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1'},
                  spirit_drain_blocks))


# (2) An enemy woken by its alarm group whose table has no alert id 18 plays clip 0 and waits for its gate before agro
# (SPEC-0038 Behavior 3, the alerting branch of the search state; SPEC-0040 Behavior 3D). The Dark Ixi Spearmen of 822
# went from state 2 to agro on the next tick; they wait about 57 ticks now.
def ixi_alarm_waits(out):
    seen, start, waits = {}, {}, []
    tick = 0
    for line in out.splitlines():
        m = re.match(r'CHARS tick (\d+)', line)
        if m:
            tick = int(m.group(1))
            continue
        m = re.search(r'char Ixi Spearman 822 entity Some\((\d+)\).* state (\d+)', line)
        if m:
            e, s = m.group(1), int(m.group(2))
            if seen.get(e) != s:
                if s == 2:
                    start[e] = tick
                elif s == 19 and e in start:
                    waits.append(tick - start.pop(e))
                seen[e] = s
    if len(waits) < 2:
        return f'{len(waits)} Spearmen went from the alarm to agro, wanted 2 or more'
    return None if min(waits) >= 50 else f'the Spearmen waited {waits} ticks, wanted 50 or more'


SCENARIOS.append(("enemy audit: the Dark Ixi Spearmen woken by the alarm wait for clip 0's gate before agro (822)",
                  "SPEC-0038 Behavior 3 (the alerting branch, a table without id 18); SPEC-0040 Behavior 3D",
                  400, 822, ['--flag', '1', '--flag', '621', '--start', '-215,2095'],
                  {'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_CHARS': 'every:1'},
                  ixi_alarm_waits))

# Bug report 427 (the user, in Fyora's shrine garden 1398 at stage 5: "Once the whinny is on the pressure plate can you
# keep it down until the whinny steps off. right now its looping where its going up and down constantly. This is how the
# original game has it, but I dont like it"): SPEC-0043 swaps a pen's plate back once the Whinny that pressed it has left
# the trigger, and a penned Whinny walks about its pen, so the plate went up and down. This build keeps pen i's plate down
# while a Whinny stands on its inner mesh 7 + i. Whinny 9 is put in pen 0's entrance on tick 100 beside the hero, flees into
# the pen and presses the plate (word 40 goes 1, then 2 when it steps off the trigger); the plate stays down (word 40
# stays 2, no swap) to the end while the Whinny walks about the pen (several points of mesh 7).
def plate_held(out):
    w40 = [(int(t), int(v)) for t, v in re.findall(r'WORDS tick (\d+) pack 1398: \[(\d+), ', out)]
    down = next((t for t, v in w40 if v == 2), None)
    if down is None or down > 400:
        return f'the plate of pen 0 never went down (word 40 to 2) by tick 400: {sorted(set(v for _, v in w40))}'
    after = sorted(set(v for t, v in w40 if t >= down))
    if after != [2]:
        return f'after tick {down} word 40 took {after}, not only 2 (the plate swapped back)'
    xs = [float(x) for t, x in re.findall(r'RECS tick (\d+): .*?\| e9 \(([-\d.]+), [-\d.]+, [-\d.]+\) mesh Some\(7\)', out) if int(t) >= down]
    if len(xs) < 1000 or max(xs) - min(xs) < 3.0:
        return f'Whinny 9 was not seen walking about pen 0 (mesh 7) after the plate went down ({len(xs)} ticks, x {min(xs or [0]):.1f} to {max(xs or [0]):.1f})'
    return None


SCENARIOS.append(("bug report 427: in Fyora's shrine garden (1398) a pen's plate stays down while its Whinny walks about the pen",
                  "SPEC-0043 1398 pen triggers 40 to 43 (the swap back once the firer has left); SPEC-0029 Behavior 5 (penned); "
                  "this build: held while a Whinny stands on the pen's inner mesh, after the user's report",
                  4000, 1398, ['--flag', '355', '--flag', '692', '--flag', '720', '--flag', '721', '--flag', '722', '--flag', '723', '--start', '-0.27,1172.58,-4.9'],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_TRACE_PLACE': '99:25.5,1175',
                   'NEOPETS_TRACE_PUT': '100:9:29.5,1175', 'NEOPETS_TRACE_RECS': '40-43', 'NEOPETS_TRACE_WORDS': '1398:40,41,42,43',
                   'NEOPETS_TRACE_WORDS_EVERY': '1'},
                  plate_held))

def pen_apart(out):
    """Bug report 443 (the user, on the farm 909: "The whinnys are merging together in the pen because they are all using
    the same movements or something"). The farm has one pen, so all three Whinnies are penned together; its inner mesh
    has two triangles, so the original's spot (a triangle's middle) put at least two on one spot, and two that touched
    each took the other's hero side to walk round it, the same point for both, and went on together in step. Here the
    three are put in the pen on tick 100 within 2.3 of each other (NEOPETS_TRACE_PUT) and NEOPETS_TRACE_PENNED gives
    the closest two every 30 ticks. From tick 600: all three penned, 3.0 apart on average, the closest two under 1.5
    apart (inside each other) in at most 10% of the samples and for no more than 20 samples (10 seconds) at a time
    (this build: 7.4 apart, 22 samples, 12 at most, when two crossing the pen meet at the middle of its triangles'
    shared edge, where the walker's route crosses; the original's rules, NEOPETS_WHINNY_SPREAD=0: 0.18 apart, inside each
    other in all 380 samples)."""
    rows = [(int(t), int(n), float(c)) for t, n, c in re.findall(r'^PENNED tick (\d+) penned (\d+) closest ([\d.]+|inf)', out, re.M)]
    late = [r for r in rows if r[0] >= 600]
    if len(late) < 300:
        return f'only {len(late)} pen samples from tick 600'
    if any(n != 3 for _, n, _ in late):
        return f'not all three penned throughout ({sorted(set(n for _, n, _ in late))})'
    inside = sum(c < 1.5 for _, _, c in late)
    mean = sum(c for _, _, c in late) / len(late)
    longest = run = 0
    for _, _, c in late:
        run = run + 1 if c < 1.5 else 0
        longest = max(longest, run)
    print(f'      {len(late)} samples: the closest two inside each other in {inside} ({longest} in a row at most), {mean:.2f} apart on average')
    if inside > 0.10 * len(late) or longest > 20 or mean < 3.0:
        return f'the closest two Whinnies were inside each other in {inside} of {len(late)} samples ({longest} in a row), {mean:.2f} apart on average'
    return None


SCENARIOS.append(("bug report 443: on the farm (909) the three Whinnies penned together keep apart",
                  "this build's change to SPEC-0029 Behavior 5 (penned spots) and SPEC-0029 2a (passing another walker), after the user's report",
                  12000, 909, [],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_PUT': '100:5:-1839.6,1113.1;100:6:-1838.0,1111.5;100:7:-1841.0,1114.5',
                   'NEOPETS_TRACE_PENNED': '30'},
                  pen_apart))

def wander_apart(out):
    """Bug report 443, the same fault outside the pen: with the hero standing at the farm's start, the three wandering
    Whinnies (NEOPETS_TRACE_PENNED gives their places every 30 ticks) are 3.0 apart on average from tick 600, inside
    each other (under 1.5) in at most 15% of the samples and for no more than 20 samples at a time (this build: 10.2
    apart, 43 samples, 11 at most; the original's rule, NEOPETS_WHINNY_SPREAD=0: 0.21 apart, inside each other in all
    380 samples: two that touched took the same point to pass each other and walked on together)."""
    rows = []
    for t, rest in re.findall(r'^PENNED tick (\d+) (.*)$', out, re.M):
        pts = [(float(x), float(z)) for x, z in re.findall(r'Wander \(([-\d.]+), ([-\d.]+)\)', rest)]
        if int(t) >= 600 and len(pts) == 3:
            rows.append(min(math.dist(pts[i], pts[j]) for i in range(3) for j in range(i + 1, 3)))
    if len(rows) < 300:
        return f'only {len(rows)} samples with all three wandering'
    inside = sum(c < 1.5 for c in rows)
    longest = run = 0
    for c in rows:
        run = run + 1 if c < 1.5 else 0
        longest = max(longest, run)
    mean = sum(rows) / len(rows)
    print(f'      {len(rows)} samples: the closest two inside each other in {inside} ({longest} in a row at most), {mean:.2f} apart on average')
    if inside > 0.15 * len(rows) or longest > 20 or mean < 3.0:
        return f'the closest two wandering Whinnies were inside each other in {inside} of {len(rows)} samples ({longest} in a row), {mean:.2f} apart on average'
    return None


SCENARIOS.append(("bug report 443: on the farm (909) the three wandering Whinnies keep apart",
                  "this build's change to SPEC-0029 2a (passing another walker) for Whinnies, after the user's report",
                  12000, 909, [], {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_PENNED': '30'}, wander_apart))

# Bug report 424 (the user, in Fyora's shrine garden 1398 at stage 4: "There is no light here. There is supposed to be a
# square of light that I get these guys to walk into to turn them yellow"): the square is scene part 0, still and additive
# (ALPHA 0x48) with vertex alpha 38 of 128 at most, which the ordinary material's 0.5 mask cut away whole (and the mesh
# builder had dropped all its triangles). Seen from straight above, the square's middle is much brighter than the floor
# beside it, and the part is drawn as a still additive one (a STILLADD line).
SQUARE_SHOT = os.path.join('private', 'shots', 'scen_r424_square.png')


def square_lit(out):
    if not re.search(r'STILLADD 1398 part 0 ', out):
        return 'part 0 of 1398 was not drawn as a still additive part (no STILLADD line)'
    try:
        w, h, bpp, rows = png_rows(SQUARE_SHOT)
    except (OSError, ValueError) as e:
        return f'no picture: {e}'
    def mean(x0, y0, x1, y1):
        xs, ys = range(x0 * w // 1920, x1 * w // 1920, 4), range(y0 * h // 1080, y1 * h // 1080, 4)
        n = len(xs) * len(ys)
        return [sum(rows[y][x * bpp + k] for y in ys for x in xs) / n for k in range(3)]
    inner, floor = mean(840, 500, 1080, 750), mean(200, 500, 440, 750)
    if min(inner[0] - floor[0], inner[1] - floor[1]) < 30:
        return f'the square is not lit: its middle {[round(v) for v in inner]}, the floor beside it {[round(v) for v in floor]}'
    return None


SCENARIOS.append(("bug report 424: Fyora's shrine garden (1398) shows the square of light on the floor at the column",
                  "SPEC-0003 (TCC always 1; the alpha test), SPEC-0034 4.7 and SPEC-0046 (ALPHA 0x48 adds Cs x As); scene part 0 of 1398",
                  0, 1398, ['--window', '--pack', '1398', '--start', '-44,1044,20', '--screenshot', SQUARE_SHOT],
                  {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_GFX': '2,1,0,0,0', 'NEOPETS_TRACE_LAYER': '1',
                   'NEOPETS_FREECAM': '0.4,30,1043.5,0,-1.5', 'NEOPETS_SHOT_TICK': '200'},
                  square_lit))

# Bug report 446 (the user, in the Arena District 1350: "Even with world shadows off, this tree planter is giving a weird
# shadow on the ground"): the ring round each tree planter's foot is a dirt patch (part 648 and its 13 twins: texels of
# alpha 0 or 128, vertex alpha 64 of 128), which no pixel of passes the alpha test, so the original only blends it.
# Drawn with the 0.5 mask at the ground's own height, it showed as dark specks. Seen from the report's camera with
# World shadows off, the two stretches of ring beside the planter hold no pixel darker than 60 (4047 before), and the
# part is drawn as a thin layer (a THINLAYER line).
RING_SHOT = os.path.join('private', 'shots', 'scen_r446_ring.png')


def ring_smooth(out):
    if not re.search(r'THINLAYER 1350 part 648 ', out):
        return 'part 648 of 1350 was not drawn as a thin layer (no THINLAYER line)'
    try:
        w, h, bpp, rows = png_rows(RING_SHOT)
    except (OSError, ValueError) as e:
        return f'no picture: {e}'
    dark = 0
    for x0, y0, x1, y1 in ((585, 590, 700, 700), (1110, 570, 1225, 720)):
        for y in range(y0 * h // 1080, y1 * h // 1080):
            for x in range(x0 * w // 1920, x1 * w // 1920):
                p = rows[y][x * bpp:x * bpp + 3]
                dark += 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2] < 60
    if dark > 100:
        return f'the ring round the planter is speckled: {dark} pixels darker than 60 beside it'
    return None


SCENARIOS.append(("bug report 446: the Arena District's (1350) tree planters have an even dirt ring, not dark specks, with World shadows off",
                  "SPEC-0003 (the alpha test: a failing pixel blends and writes no depth); scene part 648 of 1350",
                  0, 1350, ['--window', '--pack', '1350', '--start', '-82.5,-230.7', '--screenshot', RING_SHOT],
                  {'NEOPETS_NO_MOVIES': '1', 'NEOPETS_GFX': '2,1,0,0,0', 'NEOPETS_SHADOWS': '2,0,3,4', 'NEOPETS_TRACE_LAYER': '1',
                   'NEOPETS_FREECAM': '-77.46,6.74,-223.6,-2.5254,-0.3528', 'NEOPETS_SHOT_TICK': '200'},
                  ring_smooth))

# Bug reports 425 and 426 (the user: "The cutscene is broken. Its supposed to show them in the square light on the ground
# and then show them turn into the yellow version"; "it only shows the end"): the one-entry slot's characters (the yellow
# one, entity 22, and the Evil Harris stand-in, 23) stood in the column from the load (its keep-false load binds nothing),
# and the pass moved the stand-in to the firer after the firer's own random move. Stage 4 is armed (trigger 35 fired on
# tick 60) and Evil Harris 16 is put in the column on tick 150, which fires a pass: before it neither slot character is
# on; under camera 7 the stand-in stands in the column (within 3 of its centre) and the yellow one is still off; it comes
# on there at least 100 ticks after camera 7 starts (this build's 2 s hold).
def pass_shows_change(out):
    rows, tick = [], None
    for line in out.splitlines():
        m = re.match(r'CHARS tick (\d+) world 1398', line)
        if m:
            tick = int(m.group(1))
            continue
        m = re.search(r'char .*1398 entity Some\((22|23)\) at \(([-\d.]+), [-\d.]+, ([-\d.]+)\) inactive (\w+)', line)
        if m and tick is not None:
            rows.append((tick, int(m.group(1)), float(m.group(2)), float(m.group(3)), m.group(4) == 'false'))
    cam = re.search(r'scene on tick (\d+): camera Some\(\(7, 1\)\)', out)
    if not rows or not cam:
        return f'{len(rows)} slot character rows, camera 7 {"seen" if cam else "not seen"}'
    c7 = int(cam.group(1))
    near = lambda x, z: (x - 0.405) ** 2 + (z - 1043.506) ** 2 <= 9.0
    early = [r for r in rows if r[0] <= 140 and r[4]]
    if early:
        return f'a slot character was on before the pass: {early[:2]}'
    stand = [r for r in rows if r[1] == 23 and c7 <= r[0] < c7 + 100]
    if not stand or not all(r[4] and near(r[2], r[3]) for r in stand):
        return f'the stand-in was not in the column under camera 7 (from tick {c7}): {stand[:3]}'
    if any(r[4] for r in rows if r[1] == 22 and r[0] < c7 + 100):
        return 'the yellow one was on within 100 ticks of camera 7'
    on = next((r for r in rows if r[1] == 22 and r[4]), None)
    if on is None or not near(on[2], on[3]):
        return f'the yellow one did not come on in the column: {on}'
    return None


SCENARIOS.append(("bug reports 425 and 426: in Fyora's shrine garden (1398) the pass shows the Evil Harris in the light, then the yellow one there",
                  "SPEC-0043 1398 routine 1 (the firer's position read before the six moves); SPEC-0030 row 205 (a keep-false slot "
                  "binds nothing); this build: a 2 s hold before the swap, after the user's reports",
                  700, 1398, ['--flag', '355', '--flag', '692', '--flag', '720', '--flag', '721', '--flag', '722', '--start', '-44,1044,20'],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_NOAUTO': '1', 'NEOPETS_DEV_FIRE': '60:35',
                   'NEOPETS_DEV_PUT': '150:16:0.4,1043.5', 'NEOPETS_TRACE_CHARS': 'every:10'},
                  pass_shows_change))

# The developer menu's one-hit kill (the user: "can you also make a one-hit kill cheat in the f1 dev menu?"): with it on,
# the Gelert Assassin sword test's first counted hit takes all of its health (a hit takes 7 without it) and the boss
# falls at its next decision, long before the fight's 4,000 ticks end.
SCENARIOS.append(("developer menu one-hit kill: the Gelert Assassin falls after one counted sword hit",
                  "this build's developer menu (Cheats::one_hit; not in the original game); SPEC-0013 G7 (the boss's damage), 4.13",
                  4000, 985, ['--give', '98'],
                  {'NEOPETS_MOVIES': '0', 'NEOPETS_TRACE_CHEATS': 'onehit', 'NEOPETS_TRACE_BOSS': '8', 'NEOPETS_TRACE_NOAUTO': '1',
                   'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_GELERT': '1', 'NEOPETS_TRACE_NEARBOSS': '3',
                   'NEOPETS_TRACE_ATTACK': ','.join(str(t) for t in range(900, 4000, 15))},
                  one_hit_falls))

# Part 69 (pictures for AIs): in world 91000 of the user's, a picture from straight above with a grid, piece 1 (Lucy)
# from four sides, a before-and-after pair (a box added to the file between them), contact sheets of region 914's
# characters and of the items' first page, and a script's gridshot and pair. Each picture's size and its JSON line
# (alone on standard output with --json) are checked, and the grid's lines read from its pixels; the pictures are
# then deleted.
AIPICS = os.path.join(LEVELS, 'aipics')
TEST_LEVELS['aipics'] = {91000: ('name "Pictures"\nstart at 0 0 0\nadd 1 character 914 0 at 4 0 8 turn 180 0 0\nname 1 "Lucy"\n'
                                 'solid 2 box at -6 0 10 size 3 2 3\nadd 3 item 135 at 0 0 5\npoint 4 at 10 0 -8 turn 90 0 0\n'
                                 'event 5 box at -10 0 -10 size 6 3 6 do heal\n')}
EDITOR_SCRIPTS['aipics'] = f'''world open 91000
gridshot {AIPICS}/s_grid.png -30 -30 30 30
pair {AIPICS}/s_grid.png {AIPICS}/s_grid.png {AIPICS}/s_pair.png
'''.replace('\\', '/')
AIPICS_FILES = ['grid.png', 'piece.png', 'after.png', 'sheet.png', 'items.png', 'models.png', 's_grid.png', 's_pair.png']


def png_rows(path):
    """A PNG's width, height, bytes a pixel and rows (8-bit RGB or RGBA, not interlaced: the app's own pictures)."""
    import zlib
    data = open(path, 'rb').read()
    if data[:8] != b'\x89PNG\r\n\x1a\n':
        raise ValueError(f'{path} is not a PNG')
    pos, idat = 8, b''
    w = h = ctype = 0
    while pos < len(data):
        n, kind = struct.unpack('>I4s', data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        pos += 12 + n
        if kind == b'IHDR':
            w, h, _, ctype = struct.unpack('>IIBB', body[:10])
        elif kind == b'IDAT':
            idat += body
    bpp = {2: 3, 6: 4}[ctype]
    raw = zlib.decompress(idat)
    stride = w * bpp
    rows, prev, i = [], bytearray(stride), 0
    for _ in range(h):
        f = raw[i]
        line = bytearray(raw[i + 1:i + 1 + stride])
        i += 1 + stride
        if f == 2:
            line = bytearray((x + y) & 255 for x, y in zip(line, prev))
        elif f != 0:
            for x in range(stride):
                a = line[x - bpp] if x >= bpp else 0
                b = prev[x]
                if f == 1:
                    line[x] = (line[x] + a) & 255
                elif f == 3:
                    line[x] = (line[x] + (a + b) // 2) & 255
                else:
                    c = prev[x - bpp] if x >= bpp else 0
                    p = a + b - c
                    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                    line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line)
        prev = line
    return w, h, bpp, rows


def ai_pictures(env):
    """Part 69's commands one after another, each one's exit code, standard output and standard error under a heading."""
    import json
    for f in AIPICS_FILES:
        if os.path.exists(os.path.join(AIPICS, f)):
            os.remove(os.path.join(AIPICS, f))
    pic = lambda f: os.path.join(AIPICS, f).replace('\\', '/')
    script = os.path.join(LEVELS, 'aipics-script.txt')
    with open(script, 'w', encoding='utf-8', newline='\n') as f:
        f.write(EDITOR_SCRIPTS['aipics'])
    runs = [
        ('grid', [exe, '--level-shot', '91000', 'grid', pic('grid.png'), '--json']),
        ('piece', [exe, '--level-shot', '91000', 'piece', '1', pic('piece.png'), '--json']),
        ('box', None),
        ('pair', [exe, '--level-shot', '91000', 'grid', pic('after.png'), '--before', pic('grid.png'), '--json']),
        ('sheet', [exe, '--level-sheet', 'characters', '914', pic('sheet.png'), '--json']),
        ('items', [exe, '--level-sheet', 'item', 'all', pic('items.png'), '--page', '1', '--json']),
        ('nopage', [exe, '--level-sheet', 'item', pic('nopage.png'), '--page', '99', '--json']),
        ('models', [exe, '--level-sheet', 'model', '909', pic('models.png'), '--json']),
        ('unnamed', [exe, '--level-catalog', 'model', '909', '--unnamed', '--json']),
        ('itemlist', [exe, '--level-catalog', 'item', '--json']),
        ('script', [exe, '--level-script', script]),
    ]
    out = ''
    for name, cmd in runs:
        if cmd is None:
            # A box beside Lucy: the change the pair shows.
            with open(os.path.join(AIPICS, '91000.txt'), 'a', encoding='utf-8', newline='\n') as f:
                f.write('solid 6 box at 14 0 4 size 4 3 4\n')
            continue
        r = subprocess.run(cmd, env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
        out += f'=== {name} exit {r.returncode}\n--- stdout\n{r.stdout}--- stderr\n{r.stderr}\n=== end\n'
    return out


def grid_lines_drawn(path, g):
    """None when the grid's lines are where its JSON says: each x line's tick in the top margin white, and down the
    scene each line lighter than the scene 4 pixels to either side in most rows; else what is wrong."""
    w, h, bpp, rows = png_rows(path)
    sx, sy, sw, sh = g['scene_box']
    step, upp, ox, oy = g['step'], g['units_per_pixel'], g['origin_px'][0], g['origin_px'][1]
    x0, z0, x1, z1 = g['shows']
    lit = lambda x, y: sum(rows[y][x * bpp:x * bpp + 3]) / 3
    white = lambda x, y: tuple(rows[y][x * bpp:x * bpp + 3]) == (255, 255, 255)
    # Each line's pixel as the JSON's rounded numbers put it, give or take one.
    xs = [math.floor(ox + k * step / upp) for k in range(math.ceil(x0 / step), math.floor(x1 / step) + 1)]
    xs = [x for x in xs if sx + 1 <= x < sx + sw - 1]
    if len(xs) < 2:
        return f'{len(xs)} x lines in {path}'
    for x in xs:
        if not any(white(x + d, sy - 3) for d in (-1, 0, 1)):
            return f'no white tick in the top margin at pixel {x} of {path}'
        if x - 5 < sx or x + 5 >= sx + sw:
            continue
        ys = range(sy + 2, sy + sh - 2, 7)
        lighter = sum(1 for y in ys if max(lit(x + d, y) for d in (-1, 0, 1)) > max(lit(x - 5, y), lit(x + 5, y)) + 15)
        if lighter < 0.6 * len(ys):
            return f'the line at pixel {x} of {path} is lighter than beside it in only {lighter} of {len(ys)} rows'
    zs = [math.floor(oy + k * step / upp) for k in range(math.ceil(z0 / step), math.floor(z1 / step) + 1)]
    zs = [y for y in zs if sy + 1 <= y < sy + sh - 1]
    if len(zs) < 2:
        return f'{len(zs)} z lines in {path}'
    for y in zs:
        if not any(white(sx - 3, y + d) for d in (-1, 0, 1)):
            return f'no white tick in the left margin at row {y} of {path}'
    # Between two lines, the margin has no tick.
    if white(xs[0] + (xs[1] - xs[0]) // 2, sy - 3):
        return f'a white tick between the lines at {xs[0]} and {xs[1]} of {path}'
    return None


def ai_pictures_checked(out):
    """Part 69: every picture made at the size its JSON line says, each JSON line alone on standard output; the grid's
    step, mapping and pieces, its lines in its pixels; four views of piece 1; the pair's panels and the after's grid;
    the sheets' tiles with their numbers; a page past the last refused as JSON; the script's gridshot and pair."""
    import json
    runs = {n: (int(c), so, se) for n, c, so, se in re.findall(r'=== (\w+) exit (-?\d+)\n--- stdout\n(.*?)--- stderr\n(.*?)\n=== end\n', out, re.S)}
    answers = {}
    for name in ('grid', 'piece', 'pair', 'sheet', 'items', 'nopage'):
        if name not in runs:
            return f'{name} did not run'
        code, so, se = runs[name]
        lines = [l for l in so.splitlines() if l.strip()]
        if len(lines) != 1:
            return f'{name}: {len(lines)} lines on standard output, not one JSON line: {so[:300]} {se[-300:]}'
        try:
            v = json.loads(lines[0])
        except ValueError:
            return f'{name}: not JSON: {lines[0][:200]}'
        if (code != 0) != ('error' in v):
            return f'{name}: exit {code} with {lines[0][:200]}'
        answers[name] = v
    nopage = answers.pop('nopage')
    if 'fix' not in nopage or '--page 1 to' not in nopage['fix']:
        return f'page 99 of the items: {nopage}'
    for name, v in answers.items():
        if 'error' in v:
            return f'{name}: {v}'
        size = png_size(v['file']) if os.path.exists(v['file']) else None
        if size != (v['width'], v['height']):
            return f"{name}: {v['file']} is {size}, its JSON says {v['width']} x {v['height']}"
    g, p, pr, sh, it = (answers[k] for k in ('grid', 'piece', 'pair', 'sheet', 'items'))
    if g['kind'] != 'grid' or g['grid']['step'] not in (10, 25, 50, 100) or g['grid']['north'] != 'up (-z)':
        return f'the grid answer: {g}'
    ids = sorted(q['id'] for q in g['pieces'])
    if ids != [1, 2, 3, 4, 5] or not all(q['px'] for q in g['pieces']) or not g['start']:
        return f"the grid's pieces: {g['pieces']}, start {g['start']}"
    # Lucy's dot where the mapping puts x 4, z 8.
    lucy = next(q for q in g['pieces'] if q['id'] == 1)
    gm = g['grid']
    want = [gm['origin_px'][0] + 4 / gm['units_per_pixel'], gm['origin_px'][1] + 8 / gm['units_per_pixel']]
    if abs(lucy['px'][0] - want[0]) > 1 or abs(lucy['px'][1] - want[1]) > 1 or lucy['name'] != 'Lucy':
        return f'Lucy: {lucy}, not at {want}'
    problem = grid_lines_drawn(g['file'], g['grid'])
    if problem:
        return problem
    if p['kind'] != 'piece' or p['piece'] != 1 or [s['side'] for s in p['views']] != ['front', 'right', 'back', 'left']:
        return f'the close-up: {p}'
    # Lucy turned 180 faces -z: her front is seen from the north.
    if 'from -z (north)' not in p['views'][0]['seen'] or 'from +z (south)' not in p['views'][2]['seen']:
        return f"the close-up's sides: {[s['seen'] for s in p['views']]}"
    if pr['kind'] != 'pair' or [q['label'] for q in pr['panels']] != ['before', 'after'] or 'after_grid' not in pr:
        return f'the pair: {pr}'
    b = pr['panels'][1]['box']
    ag = pr['after_grid']
    if not (b[0] <= ag['origin_px'][0] <= b[0] + b[2]) or abs(ag['units_per_pixel'] - gm['units_per_pixel'] / pr['panels'][1]['scale']) > 0.05:
        return f"the after's grid in the pair: {ag}, its box {b}"
    tiles = sh['sheet']['tiles']
    if sh['kind'] != 'sheet' or sh['sheet']['of'] != 'character' or not tiles or not all(t['numbers'][0] == 914 for t in tiles):
        return f'the characters sheet: {sh}'
    if not any(t['picture'] for t in tiles):
        return f'no character of region 914 has a picture: {tiles}'
    if it['sheet']['of'] != 'item' or len(it['sheet']['tiles']) != 48 or it['sheet']['page'] != 1 or it['sheet']['pages'] < 2:
        return f"the items' sheet: {it['sheet']['of']}, {len(it['sheet']['tiles'])} tiles, page {it['sheet']['page']} of {it['sheet']['pages']}"
    if sum(t['picture'] for t in it['sheet']['tiles']) < 20:
        return f"only {sum(t['picture'] for t in it['sheet']['tiles'])} of the items' 48 tiles have pictures"
    # Every item line has its tile, one with no model too, in the catalogue's order (part 71 counts so).
    listed = [json.loads(l) for l in runs['itemlist'][1].splitlines() if l.startswith('{')]
    items = [int(v['line'].split()[1]) for v in listed if v.get('kind') == 'item']
    if [t['numbers'] for t in it['sheet']['tiles']] != [[i] for i in items[:48]] or [t['tile'] for t in it['sheet']['tiles']] != list(range(1, 49)):
        return f"the items' tiles aren't the catalogue's first 48 items in order: {[t['numbers'] for t in it['sheet']['tiles']][:10]} against {items[:10]}"
    # Each of world 909's unnamed models is on the tile of its sheet that part 71 says.
    ms = json.loads(([l for l in runs['models'][1].splitlines() if l.strip()] or ['{}'])[0]).get('sheet')
    if not ms or ms['of'] != 'model' or ms['pack'] != 909:
        return f"world 909's models' sheet: {runs['models'][1][:300]} {runs['models'][2][-300:]}"
    # (--level-catalog model 909 finds lines with the word 909: world 909's are on its sheet, its first page here.)
    unnamed = [json.loads(l) for l in runs['unnamed'][1].splitlines() if l.startswith('{') and '"sheet"' in l]
    unnamed = [u for u in unnamed if u['sheet'] == 'model 909' and u['page'] == 1]
    if not unnamed:
        return f"--unnamed gave no models on world 909's first page: {runs['unnamed'][1][:300]}"
    for u in unnamed:
        tile = ms['tiles'][u['tile'] - 1]
        if tile['numbers'] != [int(n) for n in u['key'].split()[1:]] or tile['tile'] != u['tile'] or tile.get('key') != u['key']:
            return f"part 71 puts {u['key']} on tile {u['tile']}, the sheet has {tile}"
    code, so, se = runs['script']
    said = [json.loads(l[len('aipic '):]) for l in so.splitlines() if l.startswith('aipic ')]
    if [s.get('kind') for s in said] != ['grid', 'pair']:
        return f"the script's pictures: {said} {so[-400:]}"
    if said[0]['grid']['shows'][0] > -30 or said[0]['grid']['shows'][2] < 30:
        return f"the script's grid doesn't show x -30 to 30: {said[0]['grid']}"
    for s in said:
        if png_size(s['file']) != (s['width'], s['height']):
            return f"{s['file']} isn't {s['width']} x {s['height']}"
    problem = grid_lines_drawn(said[0]['file'], said[0]['grid'])
    if problem:
        return problem
    ai_pictures_gone()
    return None


def ai_pictures_gone():
    """The pictures, the test world, the catalogue the sheets made and the versions opening it kept, deleted."""
    for f in AIPICS_FILES + ['91000.txt', 'catalog.txt']:
        if os.path.exists(os.path.join(AIPICS, f)):
            os.remove(os.path.join(AIPICS, f))
    shutil.rmtree(os.path.join(AIPICS, 'versions'), ignore_errors=True)


def png_size(path):
    with open(path, 'rb') as f:
        head = f.read(24)
    return struct.unpack('>II', head[16:24]) if head[:8] == b'\x89PNG\r\n\x1a\n' else None


PY_DRIVERS['aipics'] = lambda env: ai_pictures_checked(ai_pictures(env))
SCENARIOS.append(("pictures for AIs: a world from straight above with a grid, a north arrow, a scale bar and its pieces' ids and names, a piece from four sides, "
                  "a before-and-after pair, contact sheets of a region's characters and of the items, and a script's gridshot and pair; their sizes, "
                  "their JSON lines alone on standard output, and the grid's lines read from the pixels (roadmap part 69)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 69: pictures for AI tools; not the game's)", 0, 91000, ['--py', 'aipics'],
                  {'NEOPETS_LEVELS_DIR': AIPICS, 'NEOPETS_NO_MOVIES': '1'}, ai_pictures_checked))


def text_that_fits(out):
    """Part 76: the dialogue box's lines as the game draws them (the script's `textbox`) are the lines
    --level-text-fit gives, for the short line (which fits) and the long one (which doesn't); --level-check warns of
    the long line only, with the lines it takes, the lines the box shows and where to split it."""
    boxes = []
    for l in out.splitlines():
        if re.match(r'script: textbox \d+ lines$', l):
            boxes.append([])
        elif boxes and l.startswith('script: textbox line '):
            boxes[-1].append(l.split(': ', 2)[2] if l.count(': ') >= 2 else '')
    if len(boxes) != 2 or 'script: textbox closed' not in out:
        return f'the script printed {len(boxes)} open boxes (not 2) or no closed one: {out[-800:]}'
    env = dict(env0, NEOPETS_LEVELS_DIR=os.path.join(LEVELS, 'textfit'))
    fits = []
    for words in (TEXTFIT_SHORT, TEXTFIT_LONG):
        r = subprocess.run([exe, '--level-text-fit', words, '--where', 'dialogue', '--speaker', 'Tor', '--json'], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=120)
        lines = [json.loads(l) for l in r.stdout.splitlines() if l.strip()]
        if len(lines) != 1 or 'error' in lines[0]:
            return f'--level-text-fit answered {r.stdout[:300]} {r.stderr[:300]}'
        fits.append(lines[0])
    short, long = fits
    if not short['fits'] or long['fits']:
        return f"--level-text-fit says the short line fits {short['fits']}, the long one {long['fits']}"
    for name, fit, drawn in (('short', short, boxes[0]), ('long', long, boxes[1])):
        if [l.rstrip() for l in drawn] != fit['lines']:
            return f"the {name} line's box draws {drawn}, --level-text-fit gives {fit['lines']}"
    if not (long['line_count'] > long['most_lines'] and len(long['split']) >= 2 and long['speaker']['fits']):
        return f"the long line's answer: {long}"
    if ' '.join(long['split']).split() != TEXTFIT_LONG.split():
        return f"the long line's pieces aren't its words: {long['split']}"
    r = subprocess.run([exe, '--level-check', '91000'], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=120)
    warned = re.findall(r'91000\.txt:(\d+): warning: ([^\n]*)(?:\n    fix: ([^\n]*))?', r.stdout)
    text_warnings = [(n, m, f) for n, m, f in warned if 'dialogue box' in m or 'font' in m or 'empty' in m or 'character of this world' in m]
    if [w[0] for w in text_warnings] != ['5'] or f"{long['line_count']} lines" not in text_warnings[0][1] or not text_warnings[0][2].startswith('put it in ') or 'put it in' in text_warnings[0][1]:
        return f'--level-check warned of {text_warnings}, not of the long line (line 5) alone: {r.stdout[-600:]}'
    r = subprocess.run([exe, '--level-check', '91000', '--json'], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=120)
    problems = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
    fixed = [p for p in problems if p.get('line') == 5 and 'dialogue box' in p.get('message', '')]
    if len(fixed) != 1 or not (fixed[0].get('fix') or '').startswith('put it in 3 `say` actions'):
        return f'--level-check --json gave the long line {fixed}, not its fix'
    print(f"      the long line: {long['line_count']} lines, {long['most_lines']} shown; the warning: {text_warnings[0][1]}; its fix: {text_warnings[0][2]}")
    return None


SCENARIOS.append(("text that fits (roadmap part 76): a short say of Tor's and a long one each drawn in the dialogue box with the lines --level-text-fit gives, the long one too long for it and --level-check warning of it alone",
                  "SPEC-0022 (Text layout and glyph drawing: the wrap; Dialogue box layout: the box's size by its lines and its prompt row); the measuring tool, the warnings and what counts as too long are this build's own (docs/EDITOR-ROADMAP.md part 76)",
                  0, 91000, ['--level-script', 'textfit'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'textfit'), 'NEOPETS_NO_MOVIES': '1'}, text_that_fits))


# Part 81, quests as outlines: the rebuilt village's quest "The broken sword" (world 91000, as "can it be finished"
# has it) read back as an outline, as JSON and as text; written back over itself (the file unchanged); compiled into a
# fresh world of the user's, its pieces made by the outline's make (each from its line in the reading's refs, with its
# id), where the solver finishes it and it reads back the same; its step 2 changed (the pieces brought: tested, then
# taken) and written over it (that step's talk alone changed); and an outline with a mistake refused with its part and
# fix, the file left as it was. The fresh world, its versions and the outline files are then taken away.
OUTLINES = os.path.abspath(os.path.join(LEVELS, 'outline'))
TEST_LEVELS['outline'] = {91000: REBUILD_LEVEL}
EDITOR_SCRIPTS['outline'] = '''world open 91000
wait 3
quest read The broken sword
quest read No such quest
'''


def quest_outlines(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']

    def run(*args, given=None, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', input=given, stdin=None if given is not None else subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def text_of(pack):
        with open(os.path.join(folder, f'{pack}.txt'), encoding='utf-8') as f:
            return f.read()

    fresh, files = None, [os.path.join(folder, 'outline-new.json'), os.path.join(folder, 'outline-step2.json')]
    try:
        before = text_of(91000)
        code, out, err = run('--level-quest', '91000', 'read', 'The broken sword', '--json')
        lines = jl(out)
        if code != 0 or len(lines) != 1 or len(out.splitlines()) != 1:
            return f'read --json: {code} {out[:300]} {err[-300:]}'
        o = lines[0]
        g, s, frm = o.get('giver', {}), o.get('steps', []), o.get('from', {})
        if o.get('quest') != 'The broken sword' or o.get('reward') != ['money 100'] or o.get('at') != [-95, 27.5, 549] or 'kept' in o:
            return f'the outline read: {o}'
        if g.get('needs') != {'talk': 6} or g.get('speaker') != 'Sir Aldwin' or len(g.get('say', [])) != 2 or [c.get('choice') for c in g.get('ask', [])] != ['Yes', 'Not now'] or g['ask'][0].get('accept') is not True or g['ask'][1].get('accept'):
            return f'the giver read: {g}'
        if len(s) != 3 or s[0].get('needs') != {'pickup': [10, 11, 12], 'count': 'pieces'} or s[0].get('marker') != 11:
            return f'step 1 read: {s[:1]}'
        if s[1].get('needs') != {'talk': 6} or s[1].get('do') != ['take 40 1', 'take 41 1', 'take 43 1'] or s[1].get('after') != ['spawn 20']:
            return f'step 2 read: {s[1:2]}'
        if s[2].get('needs') != {'cleared': 20, 'wave': 2, 'anytime': True} or s[2].get('after') != ['text "The north road is safe again."'] or s[2].get('reward') != ['item 106']:
            return f'step 3 read: {s[2:]}'
        parts = {p['part']: p['ids'] for p in frm.get('parts', [])}
        if frm.get('id') != 21 or parts != {'quest': [21], 'giver': [23], 'step 1': [28, 29, 30, 31], 'step 2': [24], 'step 3': [33]} or [r['id'] for r in frm.get('refs', [])] != [6, 10, 11, 12, 20, 22]:
            return f'the outline\'s from: {frm}'
        code, text, err = run('--level-quest', '91000', 'read', 'The broken sword')
        if code != 0 or 'given by: talk to 6' not in text or 'pick up 10, 11, 12, counted in value pieces' not in text or 'choice "Yes" (starts it)' not in text or text.lstrip().startswith('{'):
            return f'read as text: {code} {text[:400]} {err[-200:]}'
        # Written back over itself: nothing to change, and the solver finishes the world.
        code, out, err = run('--level-quest', '91000', 'write', '-', given=json.dumps(o))
        lines = jl(out)
        head = lines[0] if lines else {}
        if code != 0 or not head.get('ok') or head.get('written') is not False or head.get('replaced') is not True or head.get('finished') is not True or head.get('id') != 21:
            return f'written back over itself: {code} {lines[:2]} {err[-300:]}'
        if text_of(91000) != before:
            return 'writing the outline back over itself changed the file'
        # A fresh world, the outline compiled into it with its pieces made.
        code, out, err = run('--level-new', 'Outline scenario')
        try:
            fresh = int(out.split()[0])
        except (IndexError, ValueError):
            return f'--level-new: {code} {out} {err[-200:]}'
        new = {k: v for k, v in o.items() if k != 'from'}
        new['make'] = [{'line': r['line'], 'name': r.get('name') or f"Piece {r['id']}"} for r in frm['refs']]
        with open(files[0], 'w', encoding='utf-8') as f:
            json.dump(new, f)
        code, out, err = run('--level-quest', str(fresh), 'write', files[0])
        lines = jl(out)
        head = lines[0] if lines else {}
        if code != 0 or not head.get('ok') or not head.get('written') or head.get('replaced') or head.get('errors') != 0 or [m['id'] for m in head.get('made', [])] != [6, 10, 11, 12, 20, 22]:
            return f'the outline into world {fresh}: {code} {lines[:1]} {err[-300:]}'
        solved = lines[1] if len(lines) > 1 else {}
        if head.get('finished') is not True or solved.get('solve') != [fresh] or solved.get('finished') is not True:
            return f'the solver on world {fresh}: {lines[:3]}'
        q, giver, ids = head['id'], head['giver'], [x['id'] for x in head['steps']]
        made = text_of(fresh)
        want = [f'quest {q} "The broken sword" about', f'step {q} 1 "Find the blade, the guard and the tip ({{pieces}}/3)" marker 11', f'talk {giver} 6 ', f'if quest "The broken sword" new\nnode {giver} 1 "Sir Aldwin" "Bandits broke my sword',
                f'event {ids[0]} when ', 'if value pieces >= 3 and step "The broken sword" = 1 do step "The broken sword" next', f'talk {ids[1]} 6 ', f'event {ids[2]} cleared 20 2 ', 'do step "The broken sword" next; text "The north road is safe again."',
                'spawner 20 character 772 3', 'name 6 "Piece 6"']
        missing = [w for w in want if w not in made]
        if missing or len(head['steps'][0].get('counts', [])) != 3:
            return f'world {fresh} has no {missing}: {made}'
        code, out, _ = run('--level-quest', str(fresh), 'read', 'The broken sword', '--json')
        back = (jl(out) or [{}])[0]
        back.pop('from', None)
        if back != {k: v for k, v in new.items() if k != 'make'}:
            return f'world {fresh}\'s quest read back: {back}'
        # Step 2 changed: the pieces brought (tested, then taken) and a line from the hero; written over the quest.
        step2 = json.loads(json.dumps(back))
        step2['steps'][1]['needs'] = {'talk': 6, 'bring': [[40, 1], [41, 1], [43, 1]]}
        del step2['steps'][1]['do']
        step2['steps'][1]['say'].append(['hero', 'Here they are.'])
        with open(files[1], 'w', encoding='utf-8') as f:
            json.dump(step2, f)
        code, out, err = run('--level-quest', str(fresh), 'write', files[1])
        lines = jl(out)
        head = lines[0] if lines else {}
        if code != 0 or not head.get('ok') or not head.get('written') or head.get('replaced') is not True or head.get('removed') != [] or not head.get('version') or head.get('finished') is not True:
            return f'step 2 written over: {code} {lines[:1]} {err[-300:]}'
        if [x['id'] for x in head['steps']] != ids or head['id'] != q:
            return f'step 2 written over gave new ids: {head}'
        after = text_of(fresh)
        t = ids[1]
        mine = lambda l: l.startswith((f'talk {t} ', f'node {t} '))
        if [l for l in made.splitlines() if not mine(l)] != [l for l in after.splitlines() if not mine(l)]:
            return f'writing step 2 over changed other lines: {after}'
        if 'if item 40 >= 1 and item 41 >= 1 and item 43 >= 1 and step "The broken sword" = 2\n' not in after or f'node {t} 2 hero "Here they are." do take 40 1; take 41 1; take 43 1; step "The broken sword" next; spawn 20\n' not in after:
            return f'step 2\'s talk: {[l for l in after.splitlines() if mine(l)]}'
        code, out, _ = run('--level-check', str(fresh), '--json')
        if code != 0 or (jl(out) or [{}])[-1].get('errors') != 0:
            return f'--level-check {fresh}: {code} {out[-400:]}'
        # An outline with a mistake: refused, with the part and a fix, and the file left as it was.
        wrong = json.loads(json.dumps(step2))
        wrong['steps'][0]['needs'] = {'pickup': ['The blade'], 'count': 'pieces'}
        code, out, err = run('--level-quest', str(fresh), 'write', '-', given=json.dumps(wrong))
        lines = jl(out)
        if code != 1 or len(lines) != 2 or lines[0].get('part') != 'step 1' or 'no piece is named "The blade"' not in lines[0].get('error', '') or not lines[0].get('fix') or lines[1].get('ok') is not False or lines[1].get('written') is not False:
            return f'the outline with a mistake: {code} {lines} {err[-200:]}'
        if text_of(fresh) != after:
            return 'the refused outline changed the file'
        return None
    finally:
        if fresh:
            remove_world_files(folder, fresh)
        for f in files:
            if os.path.exists(f):
                os.remove(f)
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)


PY_DRIVERS['outline'] = quest_outlines
SCENARIOS.append(("quests as outlines (roadmap part 81): the rebuilt village's quest read back as an outline (JSON and text), written back over itself unchanged, "
                  "compiled into a fresh world with its pieces made where the solver finishes it and it reads back the same, step 2 changed and written over "
                  "(that step's talk alone changed, the file checked), and an outline with a mistake refused",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 81; not in the original game)", 0, 91000, ['--py', 'outline'], {'NEOPETS_LEVELS_DIR': OUTLINES}, None))
SCENARIOS.append(("quests as outlines (roadmap part 81): the editor's script command quest read gives the open world's quest as one JSON line, and a quest it hasn't as an error with its fix",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 81; not in the original game)", 0, 91000, ['--level-script', 'outline'], {'NEOPETS_LEVELS_DIR': OUTLINES},
                  both(has(r'script: quest \{"about":"Sir Aldwin[^\n]*"giver":\{[^\n]*"needs":\{"talk":6\}[^\n]*"quest":"The broken sword"'), has(r'script: quest \{"error":"the world has no quest line named \\"No such quest\\"","fix":"give one of its quests\' names exactly: \\"The broken sword\\""\}'))))


# Part 124, quests across worlds: a campaign of three worlds made with the tools (a village with the mayor, a farm
# with hay, a wood with an old blade, doors between them), and one quest across them: given by the mayor in the
# village, the hay fetched on the farm, the blade found in the wood, then the hay brought back to him.
ACROSS = os.path.abspath(os.path.join(LEVELS, 'across'))


def across_outline(v=91000, fm=91001, wd=91002):
    return {
        'quest': "The mayor's hay", 'about': 'The mayor needs hay, and his old blade.', 'reward': 'money 100',
        'giver': {'world': v, 'who': 'Mayor', 'say': ['Fetch me hay from the farm?']},
        'steps': [
            {'world': fm, 'text': 'Fetch the hay at the farm', 'marker': 'Hay', 'needs': {'pickup': 'Hay'}},
            {'world': wd, 'text': 'Find the old blade in the wood', 'marker': 'Old blade', 'needs': {'pickup': 'Old blade'}},
            {'world': v, 'text': 'Bring the hay to the mayor', 'marker': 'Mayor', 'needs': {'talk': 'Mayor', 'bring': [[153, 1]]}, 'say': ['Thank you!']},
        ],
    }


ACROSS_OPS = {
    91000: [{'op': 'add', 'line': 'point 1 at 0 0 -4'}, {'op': 'add', 'line': 'add 2 character 1026 3 at 4 0 8 turn 180 0 0'}, {'op': 'rename', 'id': 2, 'name': 'Mayor'},
            {'op': 'add', 'line': 'door 3 go 91001 1 touch at 20 0 0 size 2 4 6'}, {'op': 'add', 'line': 'door 4 go 91002 1 touch at -20 0 0 size 2 4 6'}],
    91001: [{'op': 'add', 'line': 'point 1 at -14 0 0'}, {'op': 'add', 'line': 'add 2 item 153 at 6 0 6'}, {'op': 'rename', 'id': 2, 'name': 'Hay'},
            {'op': 'add', 'line': 'door 3 go 91000 1 touch at -20 0 0 size 2 4 6'}],
    91002: [{'op': 'add', 'line': 'point 1 at 14 0 0'}, {'op': 'add', 'line': 'add 2 item 40 at 0 0 14'}, {'op': 'rename', 'id': 2, 'name': 'Old blade'},
            {'op': 'add', 'line': 'door 3 go 91000 1 touch at 20 0 0 size 2 4 6'}],
}
ACROSS_CAMPAIGN = 'neo-rs campaign 1\nname "The mayor\'s errands"\nworld 91000\nworld 91001\nworld 91002\nstart 91000\n'
# Played through: the campaign started in the village, the mayor talked to, the door to the farm, the hay, back
# through the village to the wood, the blade, and the game saved there (each world's map picture taken on the way,
# before the journal is read there: a world with no map picture has no map for its markers, part 51). Each item's
# first-find box (a Negg's has three pages, a press sometimes only finishing a page's words) is closed with Square
# before the hero goes on: an open box holds him out of the doors.
ACROSS_PLAY = '''campaign new
wait 8
log STEP start
hero
quests
mapshot
wait 1
hero to 4 0 5.5
wait 1
pad SQUARE
wait 2
pad SQUARE
wait 2
log STEP given
quests
holds step "The mayor's hay" = 1
page map
wait 2
page
shot private/shots/p124_village_map.png
page play
wait 1
hero to 20 0 0
wait 10
log STEP farm
hero
mapshot
wait 1
quests
page map
wait 2
page
shot private/shots/p124_farm_map.png
page play
wait 1
hero to 6 0 6
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
textbox
log STEP hay
quests
holds step "The mayor's hay" = 2 and item 153 >= 1
hero to -20 0 0
wait 10
log STEP back
hero
hero to -20 0 0
wait 10
log STEP wood
hero
mapshot
wait 1
quests
hero to 0 0 14
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
textbox
log STEP blade
quests
holds step "The mayor's hay" = 3 and item 40 >= 1
page map
wait 2
page
shot private/shots/p124_wood_map.png
page play
wait 1
save 1
'''
# The game loaded from the save made in the wood: the hero back in the wood on step 3, then home to the mayor.
ACROSS_LOAD = '''world warp 909
wait 3
load 1
wait 10
log STEP loaded
hero
quests
holds step "The mayor's hay" = 3 and item 153 >= 1 and item 40 >= 1
hero to 20 0 0
wait 10
log STEP home
hero
quests
hero to 4 0 5.5
wait 1
pad SQUARE
wait 2
pad SQUARE
wait 2
log STEP done
quests
holds quest "The mayor's hay" done
'''


def across_steps(out):
    steps = {}
    for block in out.split('script: STEP ')[1:]:
        name, _, rest = block.partition('\n')
        steps[name.strip()] = rest
    return steps


def quests_across_worlds(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)
    worlds = [91000, 91001, 91002]
    report_dir = os.path.join(folder, 'report-out')
    names = ['campaign.txt', 'catalog.txt', 'save.bin', 'save.bin.quests.txt', 'across-play.txt', 'across-load.txt', 'outline.json', 'wrong.json']
    names += [f'{w}{e}' for w in worlds for e in ('.txt', '.land', '.map.png', '.map.txt')]
    shots = [os.path.join('private', 'shots', f'p124_{n}_map.png') for n in ('village', 'farm', 'wood')]

    def clean():
        for n in names:
            if os.path.exists(os.path.join(folder, n)):
                os.remove(os.path.join(folder, n))
        for w in worlds:
            remove_world_files_versions(folder, w)
        if os.path.isdir(report_dir):
            for f in os.listdir(report_dir):
                os.remove(os.path.join(report_dir, f))
            os.rmdir(report_dir)

    def run(*args, given=None, wait=600, more=None):
        r = subprocess.run([exe, *args], env=dict(env, **(more or {})), capture_output=True, text=True, errors='replace', input=given, stdin=None if given is not None else subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def text_of(w):
        with open(os.path.join(folder, f'{w}.txt'), encoding='utf-8') as f:
            return f.read()

    def write(name, text):
        with open(os.path.join(folder, name), 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)

    clean()
    try:
        # The three worlds, made and then joined with the tools (--level-new, part 67's --level-op; a door goes only
        # to a world there is), and the campaign.
        for w, name in zip(worlds, ('Village', 'Farm', 'Wood')):
            code, out, err = run('--level-new', name)
            if code != 0 or out.split()[:1] != [str(w)]:
                return f'--level-new {name}: {code} {out[:200]} {err[-200:]}'
        for w in worlds:
            code, out, err = run('--level-op', str(w), '-', given=json.dumps(ACROSS_OPS[w]))
            if code != 0:
                return f'--level-op {w}: {code} {[l for l in out.splitlines() if "error" in l][:2]} {err[-200:]}'
        write('campaign.txt', ACROSS_CAMPAIGN)
        code, out, err = run('--campaign-check')
        if code != 0 or '0 errors' not in out:
            return f'--campaign-check: {code} {out[-400:]} {err[-200:]}'
        before = {w: text_of(w) for w in worlds}
        # The quest written across the campaign: each world its part, the solver finishing it.
        code, out, err = run('--level-quest', 'campaign', 'write', '-', given=json.dumps(across_outline()))
        lines = jl(out)
        head = lines[0] if lines else {}
        files = head.get('files', [])
        if code != 0 or head.get('ok') is not True or head.get('home') != 91000 or head.get('worlds') != worlds or [f.get('world') for f in files] != worlds or not all(f.get('written') and f.get('version') for f in files) or head.get('errors') != 0 or head.get('finished') is not True or head.get('warnings') != []:
            return f'--level-quest campaign write: {code} {lines[:2]} {err[-300:]}'
        solved = lines[1] if len(lines) > 1 else {}
        if solved.get('finished') is not True or sorted(solved.get('solve', [])) != worlds:
            return f'the solver after the write: {lines[1:3]}'
        q = head['id']
        giver = files[0].get('giver')
        wants = {91000: [f'quest {q} "The mayor\'s hay" about "The mayor needs hay, and his old blade." reward money 100 at 4 2 8\n'
                         f'step {q} 1 "Fetch the hay at the farm" in 91001 marker 2\nstep {q} 2 "Find the old blade in the wood" in 91002 marker 2\nstep {q} 3 "Bring the hay to the mayor" marker 2\n',
                         f'talk {giver} 2 at 4 2.5 8 if quest "The mayor\'s hay" new\nnode {giver} 1 "Mayor" "Fetch me hay from the farm?" do step "The mayor\'s hay" 1\n',
                         'if item 153 >= 1 and step "The mayor\'s hay" = 3\n', '"Thank you!" do take 153 1; step "The mayor\'s hay" next\n'],
                 91001: ['pickup 2 at 6 0 6 if step "The mayor\'s hay" = 1 do step "The mayor\'s hay" next\n'],
                 91002: ['pickup 2 at 0 0 14 if step "The mayor\'s hay" = 2 do step "The mayor\'s hay" next\n']}
        written = {w: text_of(w) for w in worlds}
        for w, want in wants.items():
            missing = [x for x in want if x not in written[w]]
            if missing or not written[w].startswith(before[w].rstrip('\n')):
                return f'world {w} has no {missing} (or its own lines changed): {written[w]}'
        # Read back as one outline (JSON, text, and by the worlds' numbers), then written back over itself: no file changes.
        code, out, err = run('--level-quest', 'campaign', 'read', "The mayor's hay", '--json')
        o = (jl(out) or [{}])[0]
        frm = o.get('from', {})
        if code != 0 or o.get('home') != 91000 or o.get('giver', {}).get('world') != 91000 or o['giver'].get('needs') != {'talk': 2} or [s.get('world') for s in o.get('steps', [])] != worlds[1:] + [91000] \
                or [s.get('needs') for s in o['steps']] != [{'pickup': 2}, {'pickup': 2}, {'talk': 2, 'bring': [[153, 1]]}] or [s.get('marker') for s in o['steps']] != [2, 2, 2] or 'kept' in o:
            return f'read back across worlds: {code} {out[:600]} {err[-200:]}'
        if frm.get('home') != 91000 or frm.get('id') != q or frm.get('worlds') != worlds or [b.get('world') for b in frm.get('by_world', [])] != worlds or [r.get('name') for r in frm['by_world'][1].get('refs', [])] != ['Hay']:
            return f'read back across worlds, its from: {frm}'
        code, text, err = run('--level-quest', 'campaign', 'read', "The mayor's hay")
        if code != 0 or 'its line in world 91000' not in text or 'step 1 (in world 91001): "Fetch the hay at the farm" (marker 2 (Hay))' not in text or 'given by (in world 91000): talk to 2 (Mayor)' not in text:
            return f'read back as text: {code} {text[:600]} {err[-200:]}'
        code, out, err = run('--level-quest', '91000,91001,91002', 'read', "The mayor's hay", '--json')
        by_numbers = (jl(out) or [{}])[0]
        if code != 0 or {k: v for k, v in by_numbers.items() if k != 'from'} != {k: v for k, v in o.items() if k != 'from'}:
            return f'read by the worlds\' numbers: {code} {out[:400]}'
        write('outline.json', json.dumps(o))
        code, out, err = run('--level-quest', 'campaign', 'write', os.path.join(folder, 'outline.json'))
        lines = jl(out)
        head = lines[0] if lines else {}
        if code != 0 or head.get('ok') is not True or head.get('written') is not False or head.get('replaced') is not True or any(f.get('written') for f in head.get('files', [])) or any(text_of(w) != written[w] for w in worlds):
            return f'written back over itself: {code} {lines[:1]} {err[-200:]}'
        # A mistake in the wood's part: refused, with its world, and every file as it was.
        wrong = json.loads(json.dumps(o))
        wrong['steps'][1]['needs'] = {'pickup': 'Bear'}
        write('wrong.json', json.dumps(wrong))
        code, out, err = run('--level-quest', 'campaign', 'write', os.path.join(folder, 'wrong.json'))
        lines = jl(out)
        if code != 1 or len(lines) != 2 or lines[0].get('world') != 91002 or lines[0].get('part') != 'step 2' or 'no piece is named "Bear"' not in lines[0].get('error', '') or not lines[0].get('fix') \
                or lines[1].get('ok') is not False or lines[1].get('written') is not False or lines[1].get('worlds') != worlds:
            return f'the outline with a mistake in one world: {code} {lines} {err[-200:]}'
        if any(text_of(w) != written[w] for w in worlds):
            return 'the refused outline changed a file'
        # The solver across the campaign, and the campaign's report: one quest with its worlds.
        code, out, err = run('--level-solve', 'campaign', '--json')
        a = jl(out)
        quests = [x for x in a if x.get('quest') == "The mayor's hay"]
        if code != 0 or not a or a[0].get('finished') is not True or not quests or quests[0].get('done') is not True:
            return f'--level-solve campaign: {code} {out[:600]} {err[-200:]}'
        code, out, err = run('--level-report', 'campaign', '--json', '--out', report_dir, '--no-picture', '--no-bot', wait=900)
        a = jl(out)
        qs = [x for s in a if s.get('section') == 'quests' for x in s.get('quests', [])]
        mine = [x for x in qs if x.get('name') == "The mayor's hay"]
        if code != 0 or len(mine) != 1 or mine[0].get('worlds') != worlds or mine[0].get('giver') != {'world': 91000, 'id': giver} or [s.get('world') for s in mine[0].get('steps', [])] != [91001, 91002, 91000] \
                or [s.get('pieces') for s in mine[0]['steps']][:2] != [[files[1]['steps'][0]['id']], [files[2]['steps'][0]['id']]] or mine[0].get('done') is not True:
            return f'--level-report campaign: {code} {mine or qs} {err[-300:]}'
        md = [f for f in os.listdir(report_dir) if f.endswith('.md')]
        report = ''
        if md:
            with open(os.path.join(report_dir, md[0]), encoding='utf-8') as f:
                report = f.read()
        if f'Across worlds 91000, 91001, 91002; given in world 91000 (piece {giver}).' not in report or '1. Fetch the hay at the farm (in world 91001)' not in report:
            return f'the report\'s Markdown: {report[:1500]}'
        # Played through by script across the worlds, saved in the wood, then loaded in a new run and finished.
        play_env = {'NEOPETS_SAVE_FILE': os.path.join(folder, 'save.bin'), 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1'}
        os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
        for s in shots:
            if os.path.exists(s):
                os.remove(s)
        write('across-play.txt', ACROSS_PLAY)
        code, out1, err1 = run('--level-script', os.path.join(folder, 'across-play.txt'), wait=600, more=play_env)
        write('across-load.txt', ACROSS_LOAD)
        code, out2, err2 = run('--level-script', os.path.join(folder, 'across-load.txt'), wait=600, more=play_env)
        problem = across_played(out1 + err1, out2 + err2)
        if problem:
            return problem
        if not all(os.path.exists(s) for s in shots):
            return f'the map pages\' pictures weren\'t taken: {shots}'
        return None
    finally:
        clean()


def across_played(out1, out2):
    """Part 124: the quest across worlds played through: the journal in each world (its step, the world it is done in,
    and its marker: the way there in this world, or the piece itself in its own), each step moved on by its own world's
    piece, the map pages with the marker as an icon, the save in the wood, then the load there and the end at the
    mayor's."""
    a, b = across_steps(out1), across_steps(out2)
    need = ['start', 'given', 'farm', 'hay', 'back', 'wood', 'blade']
    if not set(need) <= set(a) or not {'loaded', 'home', 'done'} <= set(b):
        return f'the steps printed: {sorted(a)} {sorted(b)} {out1[-800:]} {out2[-800:]}'
    j = r'script: journal "The mayor\'s hay": The mayor needs hay, and his old blade\. / '
    checks = [
        (a['start'], r'script: hero at [-\d. ]+ in world 91000'),
        (a['given'], j + r'Step 1 of 3: Fetch the hay at the farm / In Farm / Quest reward: 100 NP marker Some\(\(1000, 20\.0, 0\.0\)\)'),
        (a['given'], r'script: way "The mayor\'s hay" step 1 in world 91001: piece 3 of world 91000 leads to world 91001'),
        (a['given'], r'script: holds \{"holds":true'),
        (a['given'], r"script: page \d+ \(map area 1000, the user's map of world 91000 with 1 icons"),
        (a['farm'], r'script: hero at [-\d. ]+ in world 91001'),
        (a['farm'], j + r'Step 1 of 3: Fetch the hay at the farm / Quest reward: 100 NP marker Some\(\(1000, 6\.0, 6\.0\)\)'),
        (a['farm'], r"script: page \d+ \(map area 1000, the user's map of world 91001 with 1 icons"),
        (a['hay'], j + r'Step 2 of 3: Find the old blade in the wood / In Wood \(on the way: Village\) / Quest reward: 100 NP marker Some\(\(1000, -20\.0, 0\.0\)\)'),
        (a['hay'], r'script: way "The mayor\'s hay" step 2 in world 91002: piece 3 of world 91001 leads to world 91000'),
        (a['hay'], r'script: holds \{"holds":true'),
        (out1.split('script: STEP hay')[0][-400:], r'script: textbox closed'),
        (a['back'], r'script: hero at [-\d. ]+ in world 91000'),
        (a['wood'], r'script: hero at [-\d. ]+ in world 91002'),
        (a['wood'], j + r'Step 2 of 3: Find the old blade in the wood / Quest reward: 100 NP marker'),
        (a['blade'], j + r'Step 3 of 3: Bring the hay to the mayor / In Village / Quest reward: 100 NP marker Some\(\(1000, 20\.0, 0\.0\)\)'),
        (a['blade'], r'script: holds \{"holds":true'),
        (out1.split('script: STEP blade')[0][-400:], r'script: textbox closed'),
        (a['blade'], r"script: page \d+ \(map area 1000, the user's map of world 91002 with 1 icons"),
        (a['blade'], r'script: saved slot 1 of '),
        (b['loaded'], r'script: hero at [-\d. ]+ in world 91002'),
        (b['loaded'], j + r'Step 3 of 3: Bring the hay to the mayor / In Village / Quest reward: 100 NP marker Some\(\(1000, 20\.0, 0\.0\)\)'),
        (b['loaded'], r'script: holds \{"holds":true'),
        (b['home'], r'script: hero at [-\d. ]+ in world 91000'),
        (b['home'], j + r'Step 3 of 3: Bring the hay to the mayor / Quest reward: 100 NP marker Some\(\(1000, 4\.0, 8\.0\)\)'),
        (b['done'], r'script: journal "The mayor\'s hay" \(done\): Done / Reward: 100 NP marker None'),
        (b['done'], r'script: holds \{"holds":true'),
    ]
    for text, p in checks:
        if not re.search(p, text):
            return f'no {p} in: {text[:1500]}'
    # Each step moved on by its own world's piece, in order.
    at = 0
    for p in [r'QUEST quest "The mayor\'s hay" step 0 to 1', r'QUEST quest "The mayor\'s hay" step 1 to 2', r'QUEST quest "The mayor\'s hay" step 2 to 3']:
        m = re.compile(p).search(out1, at)
        if not m:
            return f'no {p} after the one before: {[l for l in out1.splitlines() if "QUEST" in l]}'
        at = m.end()
    if not re.search(r'QUEST quest "The mayor\'s hay" step 3 to 4 \(done\), given money 100', out2):
        return f'the quest didn\'t end at the mayor\'s: {[l for l in out2.splitlines() if "QUEST" in l]}'
    return None


PY_DRIVERS['across'] = quests_across_worlds
SCENARIOS.append(("quests across worlds (roadmap part 124): a campaign of three worlds made with the tools (a village, a farm, a wood), one quest written across them "
                  "(given in the village, the hay fetched on the farm, a blade found in the wood, back to the giver), each world's part in its file, read back as one "
                  "outline (JSON, text, by the worlds' numbers) and written back unchanged, a mistake in the wood's part refused with every file as it was, the solver "
                  "and the campaign's report treating it as one quest, and a script playing it through the doors with the journal and map read in each world, "
                  "saved in the wood and loaded there to finish it",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 124; not in the original game)", 0, 91000, ['--py', 'across'], {'NEOPETS_LEVELS_DIR': ACROSS}, None))


# Part 86, the quest map: part 124's three worlds and their quest made as its scenario makes them, with a mill no door
# leads to and a fourth step there, and an event in the wood that tests flag 300, which nothing sets. The map (JSON,
# words, Markdown, the picture) lists the two with their fixes; once the fixes' operations are made it lists none and
# the solver finishes the quest; narrowed to the quest and to the flag; a quest there isn't refused; the campaign's
# report has the map; and the editor's page shows it, a click on the farm's pickup opening the farm with it picked.
QMAP = os.path.abspath(os.path.join(LEVELS, 'questmap'))
QMAP_EDITOR = """world open 91000
wait 4
graph open
wait 3
graph shown
shot private/shots/p86_editor_map.png
graph click event:91001:4
wait 8
log STEP picked
graph shown
shot private/shots/p86_editor_picked.png
"""


def quest_map_across(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)
    worlds = [91000, 91001, 91002, 91003]
    names = ['campaign.txt', 'catalog.txt', 'map.md', 'editor-map.txt', 'campaign.notes.md']
    names += [f'{w}{e}' for w in worlds for e in ('.txt', '.land')]
    report_dir = os.path.join(folder, 'report-out')
    shots = {k: os.path.join('private', 'shots', f'p86_{k}.png') for k in ('map_before', 'map_after', 'map_quest', 'map_flag', 'editor_map', 'editor_picked')}
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)

    def clean():
        for n in names:
            if os.path.exists(os.path.join(folder, n)):
                os.remove(os.path.join(folder, n))
        for w in worlds:
            remove_world_files_versions(folder, w)
        if os.path.isdir(report_dir):
            for f in os.listdir(report_dir):
                os.remove(os.path.join(report_dir, f))
            os.rmdir(report_dir)

    def run(*args, given=None, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', input=given, stdin=None if given is not None else subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def write(name, text):
        with open(os.path.join(folder, name), 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)

    def graph(*more):
        code, out, err = run('--level-graph', 'campaign', '--json', *more)
        return code, jl(out), err

    clean()
    try:
        for w, name in zip(worlds, ('Village', 'Farm', 'Wood', 'Mill')):
            code, out, err = run('--level-new', name)
            if code != 0 or out.split()[:1] != [str(w)]:
                return f'--level-new {name}: {code} {out[:200]} {err[-200:]}'
        ops = dict(ACROSS_OPS)
        ops[91003] = [{'op': 'add', 'line': 'point 1 at 0 0 -6'}, {'op': 'add', 'line': 'door 3 go 91000 1 touch at 20 0 0 size 2 4 6'}]
        for w in worlds:
            code, out, err = run('--level-op', str(w), '-', given=json.dumps(ops[w]))
            if code != 0:
                return f'--level-op {w}: {code} {out[-300:]} {err[-200:]}'
        write('campaign.txt', ACROSS_CAMPAIGN.replace('world 91002\n', 'world 91002\nworld 91003\n'))
        write('campaign.notes.md', '# The mayor\'s errands\n\n## Flags and values\n\n- flag 300 "the wolf has left the wood"\n')
        code, out, err = run('--level-quest', 'campaign', 'write', '-', given=json.dumps(across_outline()))
        head = (jl(out) or [{}])[0]
        if code != 0 or head.get('ok') is not True:
            return f'--level-quest campaign write: {code} {out[:600]} {err[-300:]}'
        q = head['id']
        # The mistakes: a fourth step done at the mill (moved on by an event there), and the wood's event on flag 300.
        mistakes = {
            91000: [{'op': 'add_step', 'id': q, 'line': '"Take the hay to the mill" in 91003'}],
            91003: [{'op': 'add', 'line': 'event _ box at 0 0 0 size 4 4 4 if step "The mayor\'s hay" = 4 do step "The mayor\'s hay" next'}],
            91002: [{'op': 'add', 'line': 'event _ box at 0 0 10 size 4 4 4 if step "The mayor\'s hay" = 2 and flag 300 on do text "The wolf has gone from the wood."'}],
        }
        for w, o in mistakes.items():
            code, out, err = run('--level-op', str(w), '-', given=json.dumps(o))
            if code != 0:
                return f'--level-op {w} (the mistakes): {code} {out[-400:]} {err[-200:]}'
        # The map before: both problems, each with its fix and its operation.
        code, lines, err = graph('--picture', shots['map_before'], '--markdown', os.path.join(folder, 'map.md'))
        head = lines[0] if lines else {}
        probs = [l for l in lines if 'problem' in l]
        if code != 0 or head.get('graph') != 'campaign' or head.get('worlds') != worlds or head.get('start') != 91000 or head.get('errors') != 2 or sorted(p.get('problem') for p in probs) != ['unreachable', 'unset']:
            return f'--level-graph campaign before: {code} {lines[:1]} {probs} {err[-300:]}'
        if head.get('picture') != shots['map_before'].replace(os.sep, '/') or not os.path.exists(shots['map_before']) or head.get('markdown') is None:
            return f'--level-graph wrote no picture or Markdown: {head}'
        steps = [(l.get('step'), l.get('world')) for l in lines if l.get('kind') == 'step']
        if steps != [(1, 91001), (2, 91002), (3, 91000), (4, 91003)]:
            return f'the steps and their worlds: {steps}'
        flag = next((l for l in lines if l.get('node') == 'flag:300'), {})
        if flag.get('meaning') != 'the wolf has left the wood' or not any(l.get('edge') == 'reads' and l.get('from') == 'flag:300' and l.get('to', '').startswith('event:91002:') for l in lines):
            return f'flag 300 on the map: {flag} {[l for l in lines if l.get("from") == "flag:300"]}'
        for want in [('door', 'world:91000', 'world:91001'), ('door', 'world:91003', 'world:91000'), ('next', "step:The mayor's hay:3", "step:The mayor's hay:4"), ('moves', 'event:91001:', "step:The mayor's hay:1")]:
            if not any(l.get('edge') == want[0] and l.get('from', '').startswith(want[1]) and l.get('to') == want[2] for l in lines):
                return f'no {want} edge: {[l for l in lines if "edge" in l]}'
        unset = next(p for p in probs if p['problem'] == 'unset')
        farm_pickup = next((l for l in lines if l.get('kind') == 'event' and l.get('world') == 91001), {})
        if unset.get('node') != 'flag:300' or unset.get('world') != 91002 or unset.get('ops') != [{'world': 91001, 'op': 'add_action', 'id': farm_pickup.get('id'), 'action': 'flag 300 on'}] or 'flag 300 on' not in unset.get('fix', ''):
            return f'the unset flag: {unset}'
        far = next(p for p in probs if p['problem'] == 'unreachable')
        if far.get('node') != "step:The mayor's hay:4" or far.get('world') != 91003 or far.get('ops') != [{'world': 91000, 'op': 'add', 'line': 'door _ go 91003 0 at 0 0 6 size 3 4 1'}] or 'world 91000' not in far.get('message', ''):
            return f'the step no door leads to: {far}'
        with open(os.path.join(folder, 'map.md'), encoding='utf-8') as f:
            md = f.read()
        for want in ['# Quest map: campaign "The mayor\'s errands"', '![The quest map](', '## Problems', '**Error** (unset)', '**Error** (unreachable)', '| flag 300 | the wolf has left the wood |']:
            if want not in md:
                return f'the Markdown has no {want!r}: {md[:1500]}'
        # In words.
        code, out, err = run('--level-graph', 'campaign', '--no-solve')
        if code != 0 or 'Quest "The mayor\'s hay" started by talk' not in out or 'Error: flag 300 is tested on' not in out:
            return f'--level-graph in words: {code} {out[-800:]} {err[-200:]}'
        # Narrowed: to the quest, then to the flag.
        code, lines, err = graph('--quest', "The mayor's hay", '--picture', shots['map_quest'])
        if code != 0 or lines[0].get('quest') != "The mayor's hay" or lines[0].get('problems') != 2 or not os.path.exists(shots['map_quest']):
            return f'--level-graph --quest: {code} {lines[:1]} {err[-200:]}'
        code, lines, err = graph('--flag', '300', '--picture', shots['map_flag'])
        kinds = sorted({l['kind'] for l in lines if 'kind' in l})
        if code != 0 or lines[0].get('flag') != '300' or [p.get('problem') for p in lines if 'problem' in p] != ['unset'] or kinds != ['event', 'flag', 'step', 'world'] or lines[0].get('worlds') != [91002]:
            return f'--level-graph --flag 300: {code} {lines} {err[-200:]}'
        code, lines, err = graph('--quest', 'No such quest')
        if code != 2 or 'no quest "No such quest"' not in lines[0].get('error', '') or "The mayor's hay" not in lines[0].get('fix', ''):
            return f'--level-graph --quest of one there isn\'t: {code} {lines}'
        # The fixes made, as the map gives them: no problems, and the solver finishes it.
        by_world = {}
        for p_ in probs:
            for o in p_['ops']:
                o = dict(o)
                by_world.setdefault(o.pop('world'), []).append(o)
        for w, o in by_world.items():
            code, out, err = run('--level-op', str(w), '-', given=json.dumps(o))
            if code != 0:
                return f'--level-op {w} with the map\'s fixes: {code} {out[-400:]} {err[-200:]}'
        code, lines, err = graph('--picture', shots['map_after'])
        if code != 0 or lines[0].get('problems') != 0 or lines[0].get('solved') is not True:
            return f'--level-graph after the fixes: {code} {[l for l in lines if "problem" in l or "graph" in l]} {err[-300:]}'
        if not all(l.get('reached') is True for l in lines if l.get('kind') == 'step') or not any(l.get('edge') == 'door' and l.get('from') == 'world:91000' and l.get('to') == 'world:91003' for l in lines):
            return f'after the fixes, the steps reached and the door to the mill: {[l for l in lines if l.get("kind") == "step" or l.get("edge") == "door"]}'
        if not any(l.get('edge') == 'sets' and l.get('from') == farm_pickup.get('node') and l.get('to') == 'flag:300' for l in lines):
            return f'after the fixes, the farm\'s pickup sets flag 300: {[l for l in lines if l.get("to") == "flag:300"]}'
        # The campaign's report has the map.
        code, out, err = run('--level-report', 'campaign', '--json', '--no-bot', '--no-picture', '--out', report_dir, wait=900)
        section = next((l for l in jl(out) if l.get('section') == 'quest map'), {})
        if code != 0 or section.get('problems') != [] or section.get('graph') != 'campaign' or len(section.get('nodes', [])) < 10:
            return f'the report\'s quest map: {code} {section} {err[-300:]}'
        md = [f for f in os.listdir(report_dir) if f.endswith('.md')]
        with open(os.path.join(report_dir, md[0] if md else 'none.md'), encoding='utf-8') as f:
            if '## Quest map' not in f.read():
                return 'the report\'s Markdown has no Quest map'
        # The editor's page: the map shown over the editor, a click on the farm's pickup opening the farm with it picked.
        write('editor-map.txt', QMAP_EDITOR.replace('event:91001:4', farm_pickup.get('node', 'event:91001:4')))
        code, out, err = run('--level-script', os.path.join(folder, 'editor-map.txt'), wait=600)
        shown = [json.loads(m) for m in re.findall(r'script: graph (\{.*)', out)]
        clicked = re.search(r'script: graph click (\{.*)', out)
        if len(shown) != 2 or shown[0].get('open') is not True or shown[0].get('graph') != 'campaign' or shown[0].get('problems') != 0 or shown[0].get('nodes', 0) < 10:
            return f'the editor\'s page: {shown} {out[-1500:]} {err[-300:]}'
        c = json.loads(clicked.group(1)) if clicked else {}
        if c.get('node') != farm_pickup.get('node') or c.get('world') != 91001 or c.get('id') != farm_pickup.get('id') or 'Going to world 91001' not in c.get('said', ''):
            return f'the click on the farm\'s pickup: {c} {out[-1500:]}'
        if shown[1].get('open') is not False or shown[1].get('editing') != 91001 or shown[1].get('picked') != farm_pickup.get('id'):
            return f'after the click, the farm open with its pickup picked: {shown[1]} {out.split("script: STEP picked")[-1][-1200:]}'
        for k in ('editor_map', 'editor_picked'):
            if not os.path.exists(shots[k]):
                return f'no picture {shots[k]}'
        return None
    finally:
        clean()


PY_DRIVERS['questmap'] = quest_map_across
SCENARIOS.append(("a quest map across a campaign (roadmap part 86): part 124's three worlds and their quest with a fourth step in a mill no door leads to and an event "
                  "in the wood testing a flag nothing sets; the map (JSON, words, Markdown, pictures) lists both with their fixes and operations, narrowed to the quest "
                  "and to the flag, a quest there isn't refused; the fixes made, it lists none and the solver reaches every step; the campaign's report has it; "
                  "the editor's page shows it and a click on the farm's pickup opens the farm",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 86; not in the original game)", 0, 91000, ['--py', 'questmap'], {'NEOPETS_LEVELS_DIR': QMAP}, None))


def guide_examples_run(env):
    """Part 72: the guide's worked examples (docs/LEVEL-AI.md, the sections headed "Worked example: ...") run as they
    stand by scripts/guide_examples.py in a fresh folder: every command ends well, every file it should have written
    reads as the guide shows, every output the guide shows is printed, and the pictures it takes are there."""
    import guide_examples
    root = os.path.abspath(os.path.join(LEVELS, 'guide-examples'))
    catalog = os.path.join(env['NEOPETS_LEVELS_DIR'], 'catalog.txt')
    try:
        names, problems = guide_examples.run_examples(exe, root, catalog if os.path.exists(catalog) else None)
        if names != ['a quest across worlds', 'a dressed village']:
            return f'the worked examples found: {names}'
        if problems:
            return '\n'.join(problems[:4])
        shots = [os.path.join(root, 'shots', n) for n in ('village-grid.png', 'village-street.png')]
        keep = os.environ.get('NEOPETS_SCEN_KEEP_PICTURES')
        missing = [s for s in shots if not os.path.exists(s)]
        if missing:
            return f'the pictures weren\'t taken: {missing}'
        if keep:
            os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
            for s in shots:
                shutil.copy(s, os.path.join('private', 'shots', 'guide-' + os.path.basename(s)))
        return None
    finally:
        shutil.rmtree(root, ignore_errors=True)


PY_DRIVERS['guide'] = guide_examples_run
SCENARIOS.append(("the guide's worked examples (roadmap part 72): docs/LEVEL-AI.md's two worked examples run as the guide writes them, from an empty levels "
                  "folder: a quest across three worlds (made, written, joined in a campaign, checked, its quest written as an outline, solved and played "
                  "through to done) and a village laid out and dressed like Meridell Village (looked at before and after, checked, pictured and walked)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 72; not in the original game)", 0, 91000, ['--py', 'guide'], {'NEOPETS_LEVELS_DIR': QMAP}, None))


def region_rebuilt(env):
    """Part 110: part of the Meridell region rebuilt with the level tools only (scripts/rebuild_region.py) in a fresh
    folder: three worlds laid out and dressed like the game's farm, road and village, joined both ways, a quest across
    them written as an outline, checked, solved, played through by a script and its fight won by the bot."""
    import rebuild_region
    root = os.path.abspath(os.path.join(LEVELS, 'region'))
    catalog = os.path.join(env['NEOPETS_LEVELS_DIR'], 'catalog.txt')
    try:
        problems = rebuild_region.rebuild(exe, root, catalog if os.path.exists(catalog) else None)
        if problems:
            return '\n'.join(problems[:4])
        shots = [os.path.join(root, 'shots', n) for n in ('play-farm.png', 'play-road.png', 'play-village.png', '91000-grid.png', '91001-grid.png', '91002-grid.png')]
        missing = [x for x in shots if not os.path.exists(x)]
        if missing:
            return f"the pictures weren't taken: {missing}"
        if os.environ.get('NEOPETS_SCEN_KEEP_PICTURES'):
            os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
            for x in shots:
                shutil.copy(x, os.path.join('private', 'shots', 'region-' + os.path.basename(x)))
        return None
    finally:
        shutil.rmtree(root, ignore_errors=True)


PY_DRIVERS['region'] = region_rebuilt
SCENARIOS.append(("rebuild a region (roadmap part 110): part of the Meridell region rebuilt with the level tools only, from an empty levels folder: "
                  "Ellis Farm, Farm Road and Meridell Village laid out and dressed in the style of the game's own (its buildings copied onto the "
                  "plots), joined both ways by doors in a campaign, the game's \"Deliver Package\" rewritten across them as an outline (the package "
                  "given with a sword, snatched by two thieves on the road, won back, delivered to the recruiter), checked with no errors and no "
                  "fight too strong, solved with no lock, played through to done by a script and both thieves beaten by the player bot",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 110; not in the original game)", 0, 91000, ['--py', 'region'], {'NEOPETS_LEVELS_DIR': QMAP}, None))


# Part 84, the story notes: a campaign of two worlds (the bell's world sets flag 300 and tests 301; the mill's tests
# 300 and sets 302) and a world in no campaign. The campaign's notes read before there are any, written an entry at a
# time and as a list of changes (one refused, nothing written), read back as the file and as JSON; a world in the
# campaign writes to the campaign's notes, the lone world to its own; --level-check warns of flag 301 (tested, no
# meaning) and not of 300 once there are notes, and of none before; the report gives each flag's meaning; the flag
# browser shows the meanings (its picture taken, its flags print checked), and the script's notes command reads and
# changes them. Every file it made is then taken away.
NOTES = os.path.abspath(os.path.join(LEVELS, 'notes'))
TEST_LEVELS['notes'] = {
    91000: 'name "Bell tower"\nstart at 0 0 0\nevent 1 enter once do flag 300 on; set rung 1\nevent 2 when if flag 301 on do heal',
    91001: 'name "Mill"\nstart at 0 0 0\nevent 1 enter if flag 300 on do flag 302 on',
    91002: 'name "Lone isle"\nstart at 0 0 0\nevent 1 enter do flag 5 on',
}
TEST_CAMPAIGNS['notes'] = 'neo-rs campaign 1\nname "Reed Tales"\nworld 91000\nworld 91001\nstart 91000\n'


def story_notes(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    notes = os.path.join(folder, 'campaign.notes.md')
    lone = os.path.join(folder, '91002.notes.md')
    changes = os.path.join(folder, 'notes-changes.json')
    script = os.path.join(folder, 'notes-script.txt')
    shot = os.path.join(folder, 'notes-flags.png')
    out_dir = os.path.join(folder, 'notes-report')
    made = [notes, lone, changes, script, shot] + [os.path.join(out_dir, f'91000{e}') for e in ('.md', '.json', '-grid.png', '-reach.png')]

    def run(*args, given=None, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', input=given, stdin=None if given is not None else subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def file_text(path):
        with open(path, encoding='utf-8') as f:
            return f.read()

    for f in made:
        if os.path.exists(f):
            os.remove(f)
    try:
        # Before there are notes: empty, what the campaign's worlds use unnoted, and no warning from the check.
        code, out, err = run('--level-notes', 'campaign', '--json')
        n = jl(out)
        if code != 0 or len(n) != 1 or n[0].get('exists') is not False or n[0].get('worlds') != [91000, 91001] or n[0].get('unnoted', {}).get('flags') != [300, 301, 302] or n[0].get('unnoted', {}).get('values') != ['rung']:
            return f'--level-notes campaign --json with none: {code} {out[:400]} {err[-300:]}'
        code, out, err = run('--level-check', '91000', '--json')
        if any('story notes' in p.get('message', '') for p in jl(out)):
            return f'--level-check warned of the notes with none: {out[:400]}'
        # An entry at a time: the campaign's, then world 91000's (the campaign's too).
        code, out, err = run('--level-notes', 'campaign', 'set', 'flag', '300', 'the bell is rung')
        a = jl(out)
        if code != 0 or not a or a[0].get('ok') is not True or a[0].get('made') is not True or a[0].get('done') != ['flag 300\'s meaning set'] or not os.path.exists(notes):
            return f'set flag 300: {code} {out[:400]} {err[-300:]}'
        code, out, err = run('--level-notes', '91000', 'set', 'character', 'Lucy', '"The baker\'s daughter, worried about her neggs."')
        a = jl(out)
        if code != 0 or a[0].get('notes') != 'campaign' or a[1].get('characters') != [{'name': 'Lucy', 'line': 'The baker\'s daughter, worried about her neggs.', 'who': '', 'talks': '', 'knows': '', 'lives': None}]:
            return f'world 91000\'s character: {code} {out[:400]}'
        # A list of changes with one refused: nothing written, and the refusal says which.
        before = file_text(notes)
        good = [{'story': 'The hero came to find the bell ringer.', 'add': True}, {'place': 91001, 'line': 'The old mill north of the tower.'}, {'value': 'rung', 'meaning': 'how many times the bell rang'}, 'set flag 302 "the mill wheel turns"']
        with open(changes, 'w', encoding='utf-8') as f:
            json.dump(good + [{'flag': 900, 'meaning': 'past the last flag'}], f)
        code, out, err = run('--level-notes', 'campaign', 'write', changes)
        a = jl(out)
        if code != 1 or not a or a[0].get('change') != 4 or 'flag 900' not in a[0].get('error', '') or '0 to 742' not in a[0].get('fix', '') or a[-1].get('ok') is not False or file_text(notes) != before:
            return f'a list with a refused change: {code} {out[:400]}'
        code, out, err = run('--level-notes', 'campaign', 'write', '-', given=json.dumps(good))
        a = jl(out)
        if code != 0 or a[0].get('ok') is not True or len(a[0].get('done', [])) != 4 or a[0].get('made') is not False:
            return f'a list of changes: {code} {out[:400]} {err[-300:]}'
        n = a[1]
        if [f['flag'] for f in n.get('flags', [])] != [300, 302] or n.get('values') != [{'value': 'rung', 'meaning': 'how many times the bell rang'}] or n.get('places') != [{'world': 91001, 'name': 'Mill', 'line': 'The old mill north of the tower.'}] or n.get('unnoted') != {'flags': [301], 'values': []}:
            return f'the notes after the list: {n}'
        # The file as it is, Markdown with its sections.
        code, text, err = run('--level-notes', 'campaign')
        for want in ['<!-- neo-rs notes 1 -->', '## The story so far\n\nThe hero came to find the bell ringer.', '- world 91001 "The old mill north of the tower."', '- character "Lucy" "The baker\'s daughter, worried about her neggs."', '## Flags and values\n\n- flag 300 "the bell is rung"\n- flag 302 "the mill wheel turns"\n- value rung "how many times the bell rang"']:
            if want not in text:
                return f'the notes file has no {want!r}: {text}'
        # The lone world keeps its own.
        code, out, err = run('--level-notes', '91002', 'set', 'flag', '5', 'the isle is reached')
        a = jl(out)
        if code != 0 or a[0].get('notes') != 91002 or not os.path.exists(lone) or 'flag 5' in file_text(notes):
            return f'the lone world\'s notes: {code} {out[:300]}'
        code, out, err = run('--level-notes', '91000', 'set', 'colour', 'red')
        a = jl(out)
        if code != 1 or not a[0].get('error') or 'set flag N TEXT' not in a[0].get('fix', ''):
            return f'words that aren\'t a change: {code} {out[:300]}'
        # The check: flag 301 is tested with no meaning (its fix the command to write one); 300 has one.
        code, out, err = run('--level-check', '91000', '--json')
        warned = [p for p in jl(out) if 'story notes' in p.get('message', '')]
        if len(warned) != 1 or 'story flag 301 is tested' not in warned[0].get('message', '') or warned[0].get('line') != 5 or '--level-notes campaign set flag 301' not in warned[0].get('fix', '') or warned[0].get('level') != 'warning':
            return f'the check\'s notes warnings: {warned} {out[:400]}'
        # The report: each flag's meaning, and the notes' file.
        code, out, err = run('--level-report', '91000', '--json', '--no-bot', '--no-picture', '--out', out_dir)
        by = {l.get('section'): l for l in jl(out)}
        fl = {f.get('flag'): f.get('meaning') for f in by.get('flags', {}).get('flags', [])}
        if code != 0 or fl != {300: 'the bell is rung', 301: None} or by['flags'].get('values', [{}])[0].get('meaning') != 'how many times the bell rang' or not by['flags'].get('story_notes', '').endswith('campaign.notes.md'):
            return f'the report\'s meanings: {code} {by.get("flags")} {err[-300:]}'
        md = file_text(os.path.join(out_dir, '91000.md'))
        if '| Meaning (story notes) |' not in md or '| the bell is rung |' not in md:
            return f'the report\'s Markdown: {md[:600]}'
        # The flag browser and the script's notes command.
        with open(script, 'w', encoding='utf-8', newline='\n') as f:
            f.write('world open 91000\nwait 6\neditor\nwait 3\nflags\nwait 1\nnotes\nnotes set flag 301 "the bell rope is mended"\nnotes 91002 set flag 5 "x\nflags print\n'
                    f'wait 2\nshot {shot}\nwait 1\n')
        code, out, err = run('--level-script', script, wait=400)
        said = [l for l in out.splitlines() if l.startswith('script: ')]
        reads = [json.loads(l[len('script: notes '):]) for l in said if l.startswith('script: notes {')]
        if len(reads) != 4 or reads[0].get('notes') != 'campaign' or [f['flag'] for f in reads[0].get('flags', [])] != [300, 302] or reads[1].get('done') != ['flag 301\'s meaning set'] or reads[2].get('unnoted') != {'flags': [], 'values': []} or not reads[3].get('error'):
            return f'the script\'s notes: {reads} {out[-600:]} {err[-300:]}'
        rows = {l[len('script: '):].split(':')[0]: l for l in said if l.startswith('script: flag ') or l.startswith('script: value ')}
        if 'story notes' not in ''.join(l for l in said if l.startswith('script: flags: ')) or 'meaning "the bell is rung"' not in rows.get('flag 300 off', rows.get('flag 300 on', '')) or 'meaning "the bell rope is mended"' not in rows.get('flag 301 off', '') or 'meaning "the mill wheel turns"' not in rows.get('flag 302 off', ''):
            return f'flags print: {said}'
        if not [r for k, r in rows.items() if k.startswith('value rung') and 'meaning "how many times the bell rang"' in r]:
            return f'flags print\'s values: {said}'
        if not os.path.exists(shot):
            return f'the flag browser\'s picture wasn\'t taken: {out[-400:]}'
        with open(shot, 'rb') as f:
            bad = png_problem(f.read())
        if bad:
            return f'the flag browser\'s picture: {bad}'
        return None
    finally:
        # (NEOPETS_SCEN_KEEP=1 keeps the flag browser's picture, to look at.)
        for f in made:
            if os.path.exists(f) and not (f == shot and os.environ.get('NEOPETS_SCEN_KEEP')):
                os.remove(f)
        if os.path.isdir(out_dir) and not os.listdir(out_dir):
            os.rmdir(out_dir)
        # The version the editor kept as it opened the world.
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['notes'] = story_notes
SCENARIOS.append(("story notes (roadmap part 84): a campaign's notes read before there are any, written an entry at a time and as a list (one change refused, nothing written), "
                  "read back as Markdown and JSON, a lone world's own; the check warns of a flag tested with no meaning, the report gives each flag's meaning, "
                  "and the flag browser shows them (its flags print, its picture) while the script's notes command reads and changes them",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 84; not in the original game)", 0, 91000, ['--py', 'notes'], {'NEOPETS_LEVELS_DIR': NOTES}, None))


# Part 82, characters with a voice: Lucy (the guardsman's look, named in the Hierarchy) and a quest of hers. A
# conversation of three choices written as an outline (the first sets a flag and goes on to a part, the second gives
# an item and money and goes there too, the third starts her quest), then talked through in a script, each choice
# picked in turn and its effect checked; read back and written back unchanged; a line too long refused with its
# pieces as the fix (and nothing written), then accepted split; her sheet in the story notes read with her talk. The
# files it made are then taken away.
VOICE = os.path.abspath(os.path.join(LEVELS, 'voice'))
TEST_LEVELS['voice'] = {91000: 'name "Voice"\nstart at 0 0 0\nadd 1 character 1026 3 at 0 0 2.5 turn 180 0 0\nname 1 "Lucy"\n'
                                'quest 2 "Lucy\'s neggs" side about "Find her neggs." reward money 10\nstep 2 1 "Find the neggs"'}
VOICE_OUTLINE = {
    'talk': 'Lucy',
    'say': ['Hello, love.', 'What will it be?'],
    'ask': [
        {'choice': 'The bell', 'say': ["I'll ring it for you."], 'do': [{'flag': 300}], 'go': 'thanks'},
        {'choice': 'A negg', 'do': [{'give': 153}, {'money': 25}], 'go': 'thanks'},
        {'choice': 'Work', 'say': [['hero', 'Any work going?'], 'Find my neggs!'], 'do': [{'quest': "Lucy's neggs"}]},
    ],
    'parts': [{'part': 'thanks', 'say': ['There you are.'], 'do': [{'add': 'thanked'}]}],
}


def characters_with_a_voice(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    level = os.path.join(folder, '91000.txt')
    notes = os.path.join(folder, '91000.notes.md')
    script = os.path.join(folder, 'voice-script.txt')
    made = [notes, script]

    def run(*args, given=None, wait=600, more=None):
        r = subprocess.run([exe, *args], env=dict(env, **(more or {})), capture_output=True, text=True, errors='replace', input=given, stdin=None if given is not None else subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def text_of():
        with open(level, encoding='utf-8') as f:
            return f.read()

    for f in made:
        if os.path.exists(f):
            os.remove(f)
    try:
        # Her sheet first, in the world's own notes.
        code, out, err = run('--level-notes', '91000', 'write', '-', given=json.dumps([{'character': 'Lucy', 'line': "The baker's daughter.", 'who': 'Nineteen; bakes while her mother is ill.', 'talks': 'Quick and warm; calls the hero love.', 'knows': 'Where the neggs went.', 'lives': 91000}]))
        if code != 0:
            return f'the sheet: {code} {out[:300]} {err[-300:]}'
        # The outline compiled.
        code, out, err = run('--level-talk', '91000', 'write', '-', given=json.dumps(VOICE_OUTLINE))
        a = jl(out)
        head = a[0] if a else {}
        if code != 0 or head.get('ok') is not True or head.get('written') is not True or head.get('replaced') is not False or head.get('nodes') != 7 or head.get('parts') != [{'part': 'start', 'node': 1}, {'part': 'thanks', 'node': 7}] or head.get('errors') != 0:
            return f'the outline written: {code} {out[:500]} {err[-300:]}'
        talk = head['talk']
        text = text_of()
        for want in [f'talk {talk} 1 at 0 2.5 2.5', f'node {talk} 2 "Lucy" "What will it be?" ask "The bell" 3 "A negg" 4 "Work" 5', f'node {talk} 4 none "" then 7 do give 153 1; money 25',
                     f'node {talk} 6 "Lucy" "Find my neggs!" do step "Lucy\'s neggs" 1', f'node {talk} 7 "Lucy" "There you are." do add thanked 1']:
            if want not in text:
                return f'no {want!r} in the world:\n{text}'
        # Read back (with her sheet), and written back unchanged.
        code, out, err = run('--level-talk', '91000', 'read', 'Lucy', '--json')
        a = jl(out)
        if code != 0 or len(a) != 1 or a[0].get('id') != talk or a[0].get('speaker') != 'Lucy' or [c.get('choice') for c in a[0].get('ask', [])] != ['The bell', 'A negg', 'Work'] or a[0].get('sheet', {}).get('talks') != 'Quick and warm; calls the hero love.' or a[0].get('from', {}).get('nodes') != 7:
            return f'read back: {code} {out[:600]} {err[-300:]}'
        if a[0]['ask'][1].get('do') != ['give 153 1', 'money 25'] or a[0]['ask'][1].get('go') != 'node 7' or [p.get('part') for p in a[0].get('parts', [])] != ['node 7']:
            return f'read back, the second choice: {a[0]}'
        code, out, err = run('--level-talk', '91000', 'write', '-', given=json.dumps(a[0]))
        b = jl(out)
        if code != 0 or not b or b[0].get('ok') is not True or b[0].get('written') is not False or b[0].get('replaced') is not True or text_of() != text:
            return f'written back over itself: {code} {out[:400]}'
        code, words, err = run('--level-talk', '91000', 'read', 'Lucy')
        if code != 0 or 'choice "A negg":' not in words or 'goes to node 7' not in words:
            return f'read as text: {code} {words[:400]}'
        # A line too long: refused with its pieces, nothing written; then split.
        long = dict(VOICE_OUTLINE, say=['Hello, love. ' * 20 + 'And what will it be today, now that you are here at last?', 'What will it be?'], **{'if': ['flag 9 on']})
        code, out, err = run('--level-talk', '91000', 'write', '-', given=json.dumps(long))
        a = jl(out)
        if code != 1 or not a or a[0].get('part') != 'start' or 'doesn\'t fit in the dialogue box' not in a[0].get('error', '') or not a[0].get('fix', '').startswith('say it in ') or a[-1].get('ok') is not False or text_of() != text:
            return f'a line too long: {code} {out[:500]}'
        code, out, err = run('--level-talk', '91000', 'write', '-', given=json.dumps(dict(long, split=True)))
        a = jl(out)
        if code != 0 or a[0].get('ok') is not True or a[0].get('talk') == talk or len(a[0].get('split', [])) != 1 or len(a[0]['split'][0].get('into', [])) < 2:
            return f'a line too long, split: {code} {out[:500]}'
        with open(level, 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)
        # Talked through: each choice picked in turn, its effect looked at after it.
        with open(script, 'w', encoding='utf-8', newline='\n') as f:
            f.write('world open 91000\nwait 6\nplay at 0 0 0 0\nwait 4\n'
                    'pad SQUARE\nwait 2\npad SQUARE\nwait 2\npad SQUARE\nwait 2\npad SQUARE\nwait 2\npad SQUARE\nwait 2\n'
                    'holds flag 300 on and value thanked = 1 and item 153 < 1\n'
                    'pad SQUARE\nwait 2\npad SQUARE\nwait 2\npad WALK_DOWN 0.3\nwait 1\npad SQUARE\nwait 2\npad SQUARE\nwait 2\n'
                    'holds item 153 >= 1 and money >= 25 and value thanked = 2 and quest "Lucy\'s neggs" new\n'
                    'pad SQUARE\nwait 2\npad SQUARE\nwait 2\npad WALK_DOWN 0.3\nwait 1\npad WALK_DOWN 0.3\nwait 1\npad SQUARE\nwait 2\npad SQUARE\nwait 2\npad SQUARE\nwait 2\n'
                    'holds step "Lucy\'s neggs" = 1 and value thanked = 2\n')
        code, out, err = run('--level-script', script, wait=400, more={'NEOPETS_TRACE_EVENTS': '1'})
        holds = [json.loads(l[len('script: holds '):]) for l in out.splitlines() if l.startswith('script: holds {')]
        # (A line of holds answers each of its tests.)
        if len(holds) != 9 or not all(h.get('holds') is True for h in holds):
            talks = [l for l in (out + err).splitlines() if 'TALK' in l]
            return f'talked through: {holds} {talks[-30:]} {out[-600:]} {err[-300:]}'
        trace = out + err
        steps = [rf'TALK {talk} starts', rf'TALK {talk} node 2 answered Some\(0\)', r'Flag \{ flag: 300, on: true \}', rf'TALK {talk} ends', rf'TALK {talk} starts', rf'TALK {talk} node 2 answered Some\(1\)',
                 r'Give \{ item: 153, n: 1 \}', r'Money\(25\)', rf'TALK {talk} ends',
                 rf'TALK {talk} starts', rf'TALK {talk} node 2 answered Some\(2\)', rf'TALK {talk} ends']
        at = 0
        for p in steps:
            m = re.compile(p).search(trace, at)
            if not m:
                return f'no {p} after the one before: {[l for l in trace.splitlines() if "TALK" in l][-30:]}'
            at = m.end()
        return None
    finally:
        for f in made:
            if os.path.exists(f):
                os.remove(f)
        remove_world_files_versions(folder, 91000)


def remove_world_files_versions(folder, pack):
    """A scenario's kept versions of a world it wrote (its level file stays, written again at each run)."""
    versions = os.path.join(folder, 'versions', str(pack))
    if os.path.isdir(versions):
        for f in os.listdir(versions):
            os.remove(os.path.join(versions, f))
        os.rmdir(versions)
    if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
        os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['voice'] = characters_with_a_voice
SCENARIOS.append(("characters with a voice (roadmap part 82): a three-choice conversation written as an outline, talked through in a script with each choice picked "
                  "and its effect checked (a flag, an item and money, a quest started; two choices going on to the same part), read back with the character's sheet "
                  "and written back unchanged, and a line too long refused with its pieces as the fix, then split",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 82; not in the original game)", 0, 91000, ['--py', 'voice'], {'NEOPETS_LEVELS_DIR': VOICE}, None))


# Part 78, the level report and tests kept with a world: the rebuilt village (world 91000, as "can it be finished" has
# it: the sword's pieces lowered where part 74 says the hero gets to them) reported with --level-report (its sections, where the hero can go with its picture as part 74 maps it, its
# Markdown and JSON files and its grid picture); tests kept beside
# it, four passing (the solver, the check, a script whose blade counts once the arrival cutscene is skipped and Sir
# Aldwin's greeting closed, a short walk by the player bot, the sword's pieces got to) and one failing
# (three blades counted after one), answered by --level-test as JSON and in words; then a smaller tests file across a
# breaking change (event 28's count taken out: the solver's test fails, saying why) and its fix (passes again), run
# within the report too; and a world with no tests file and a report of no world, each refused. The tests files and
# the report's files are then taken away.
REPORTS = os.path.abspath(os.path.join(LEVELS, 'report'))
TEST_LEVELS['report'] = {91000: REBUILD_REACHABLE}
REPORT_TESTS = ('neo-rs tests 1\n'
                '# The broken sword stays finishable, its blades count, and the bot can walk off.\n'
                '"finishable": solve => finished\n'
                'check => no errors\n'
                '"a blade counts": script play; wait 3; pad SQUARE; wait 5; pad SQUARE; wait 2; fire 28; wait 1 => value pieces = 1 and quest "The broken sword" new\n'
                '"three blades": script play; wait 3; pad SQUARE; wait 5; pad SQUARE; wait 2; fire 28; wait 1 => value pieces >= 3\n'
                '"a short walk": playtest reach -30 27.6 522 ticks 7200 => reached within 120\n'
                '"the sword\'s pieces": reach => 10 11 12\n')
EDITOR_SCRIPTS['report'] = '''world open 91000
wait 6
editor
wait 3
report
play
wait 3
pad SQUARE
wait 5
pad SQUARE
wait 2
fire 28
wait 1
holds value pieces = 1 and flag 300 off and quest "The broken sword" new
holds weather sunny
'''


def level_report(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    out_dir = os.path.join(folder, 'report-out')
    tests_file = os.path.join(folder, '91000.tests.txt')
    made = [tests_file] + [os.path.join(out_dir, f'91000{e}') for e in ('.md', '.json', '-grid.png', '-reach.png')]

    def run(*args, wait=900):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.strip()]

    def write(path, text):
        with open(path, 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)

    level = os.path.join(folder, '91000.txt')
    with open(level, encoding='utf-8') as f:
        world = f.read()
    try:
        # The report, with the player bot (no time trials here) and the picture; no tests kept yet.
        code, out, err = run('--level-report', '91000', '--json', '--out', out_dir)
        lines = jl(out)
        if code != 0 or not lines:
            return f'--level-report: {code} {out[:300]} {err[-400:]}'
        head, by = lines[0], {l.get('section'): l for l in lines[1:]}
        names = [l.get('section') for l in lines[1:]]
        if head.get('report') != [91000] or head.get('of') != 'world' or head.get('name') != 'World 1 (Meridell Village)' or names != ['world', 'pieces', 'quests', 'flags', 'check', 'text', 'reach', 'looks', 'picture', 'tests', 'solve', 'balance']:
            return f'the report\'s head and sections: {head} {names}'
        sm = head.get('summary', {})
        if sm.get('pieces') != 33 or sm.get('quests') != 1 or sm.get('errors') != 0 or sm.get('finished') is not True or sm.get('tests') != 0 or sm.get('tests_passed') is not None:
            return f'the summary: {sm}'
        k = by['pieces'].get('kinds', {})
        if by['pieces'].get('count') != 33 or k.get('event') != 7 or k.get('character') != 10 or k.get('item') != 7 or k.get('quest') != 1 or k.get('talk') != 2 or k.get('camera') != 2:
            return f'pieces by kind: {k}'
        q = by['quests'].get('quests', [])
        if len(q) != 1 or q[0].get('name') != 'The broken sword' or q[0].get('reward') != ['money 100'] or [st.get('step') for st in q[0].get('steps', [])] != [1, 2, 3] or q[0]['steps'][2].get('reward') != ['item 106 1'] or q[0].get('done') is not True:
            return f'the quests: {q}'
        v = [x for x in by['flags'].get('values', []) if x.get('value') == 'pieces']
        if not v or v[0].get('set') is not True or v[0].get('tested') is not True or v[0].get('shown') is not True or 'event 28 adds to it' not in v[0].get('uses', []) or 'meaning' not in v[0]:
            return f'the values: {by["flags"]}'
        if by['check'].get('errors') != 0 or any('from' not in x for x in by['check'].get('problems', [])):
            return f'the check: {by["check"]}'
        # Where the hero can go (part 74): the map made once, given to the check (a warning from reach for each piece out
        # of reach), summed up, and its picture.
        r = by['reach']
        lost = r.get('unreached')
        if r.get('checked') is not True or not r.get('places') or not isinstance(lost, list) or sm.get('unreached') != len(lost) or sm.get('traps') != r.get('traps'):
            return f'the reach: {r} {sm}'
        if len([x for x in by['check'].get('problems', []) if x.get('from') == 'reach']) != len(lost) or [x.get('id') for x in r.get('problems', []) if x.get('problem') == 'unreached'] != lost:
            return f'the reach in the check: {r} {by["check"]}'
        rp = r.get('picture', {})
        reach_png = os.path.join(out_dir, '91000-reach.png')
        if 'error' in rp or rp.get('kind') != 'reach' or not os.path.exists(reach_png):
            return f'the reach picture: {rp}'
        with open(reach_png, 'rb') as f:
            bad = png_problem(f.read(), rp.get('width'), rp.get('height'))
        if bad:
            return f'the reach picture: {bad}'
        if by['solve'].get('finished') is not True or not by['solve'].get('way') or [x.get('quest') for x in by['solve'].get('quests', [])] != ['The broken sword']:
            return f'the solver\'s section: {by["solve"]}'
        fights = [x for x in by['balance'].get('fights', []) if x.get('id') == 20]
        if not fights or fights[0].get('fight') != 'spawner' or not fights[0].get('verdict'):
            return f'the balance\'s section: {by["balance"]}'
        pic = by['picture']
        grid = os.path.join(out_dir, '91000-grid.png')
        if 'error' in pic or not os.path.exists(grid) or not pic.get('grid') or not pic.get('pieces'):
            return f'the picture: {pic}'
        with open(grid, 'rb') as f:
            bad = png_problem(f.read(), pic.get('width'), pic.get('height'))
        if bad:
            return f'the grid picture: {bad}'
        with open(os.path.join(out_dir, '91000.md'), encoding='utf-8') as f:
            md = f.read()
        for want in ('# Level report: world 91000 "World 1 (Meridell Village)"', '## Summary', '### Pieces by kind', '| event | 7 |', '### Quests', '**"The broken sword"** (id 21)',
                     '1. Find the blade, the guard and the tip', '### Story flags and values', '| pieces |', '### Problems (`--level-check`)', '### Text that fits',
                     '### Where the hero can go', 'He gets to ', '](91000-reach.png)', '### Picture', '](91000-grid.png)', '### Tests kept with the world', '## Can it be finished (the solver)',
                     'It can be finished (', 'states looked at). The way through:', '## Fair fights and prices', '| spawner 20'):
            if want not in md:
                return f'the Markdown has no {want!r}: {md[:1500]}'
        with open(os.path.join(out_dir, '91000.json'), encoding='utf-8') as f:
            whole = json.load(f)
        if whole.get('report') != [91000] or [x.get('section') for x in whole.get('sections', [])] != names or whole.get('summary') != sm:
            return f'the JSON file: {str(whole)[:400]}'
        # The tests kept with it: five pass, one fails (as JSON, then in words).
        write(tests_file, REPORT_TESTS)
        code, out, err = run('--level-test', '91000', '--json')
        lines = jl(out)
        res = {l.get('line'): l for l in lines if 'pass' in l}
        last = lines[-1] if lines else {}
        if code != 1 or set(res) != {3, 4, 5, 6, 7, 8} or last.get('tests') != 6 or last.get('passed') != 5 or last.get('failed') != 1 or last.get('unreadable') != 0:
            return f'--level-test: {code} {lines} {err[-600:]}'
        want = {3: ('solve', True), 4: ('check', True), 5: ('script', True), 6: ('script', False), 7: ('playtest', True), 8: ('reach', True)}
        for n, (kind, ok) in want.items():
            if res[n].get('kind') != kind or res[n].get('pass') is not ok:
                return f'test {n} answered {res[n]}'
        if res[3].get('name') != 'finishable' or res[5].get('holds', [{}])[0].get('now') != 'pieces is 1' or [h.get('holds') for h in res[5].get('holds', [])] != [True, True]:
            return f'the passing tests: {res[3]} {res[5]}'
        if 'pieces is 1' not in res[6].get('got', '') or "doesn't hold" not in res[6].get('got', '') or res[6].get('holds', [{}])[0].get('holds') is not False:
            return f'the failing test: {res[6]}'
        if res[7].get('ended') != 'all goals reached' or not res[7].get('game_seconds'):
            return f'the playtest test: {res[7]}'
        if not {10, 11, 12} <= set(res[8].get('reached', [])) or res[8].get('unreached') != lost:
            return f'the reach test: {res[8]} (the report: {lost})'
        # A breaking change and its fix, with only the solver's test kept (fast).
        write(tests_file, 'neo-rs tests 1\n"finishable": solve => finished\n')
        write(level, world.replace('event 28 pickup 10 do add pieces 1', 'event 28 pickup 10 do text "The blade!"'))
        code, out, err = run('--level-test', '91000')
        if code != 1 or 'FAIL line 2 "finishable": solve => finished: can\'t be finished' not in out or 'World 91000: 1 tests, 0 passed, 1 failed' not in out:
            return f'--level-test after the breaking change: {code} {out[-600:]} {err[-300:]}'
        write(level, world)
        code, out, err = run('--level-test', '91000')
        if code != 0 or 'PASS line 2 "finishable": solve => finished: can be finished' not in out:
            return f'--level-test after the fix: {code} {out[-600:]} {err[-300:]}'
        # The report runs them too (no picture, no bot).
        code, out, err = run('--level-report', '91000', '--json', '--out', out_dir, '--tests', '--no-picture', '--no-bot')
        lines = jl(out)
        t = [l for l in lines if l.get('section') == 'tests']
        if code != 0 or not t or t[0].get('kept') != 1 or t[0].get('passed') != 1 or t[0].get('failed') != 0 or 'picture' in [l.get('section') for l in lines] or lines[0].get('summary', {}).get('tests_passed') != 1:
            return f'the report with its tests: {code} {lines[:1]} {t} {err[-300:]}'
        # Nothing to run, and nothing to report.
        os.remove(tests_file)
        code, out, err = run('--level-test', '91000', '--json')
        if code != 2 or 'no tests file' not in out:
            return f'--level-test with no tests file: {code} {out} {err[-300:]}'
        code, out, err = run('--level-report', '91999', '--json', '--out', out_dir)
        if code != 2 or 'error' not in (jl(out) or [{}])[0]:
            return f'--level-report of no world: {code} {out} {err[-300:]}'
        return None
    finally:
        write(level, world)
        for f in made:
            if os.path.exists(f):
                os.remove(f)
        if os.path.isdir(out_dir) and not os.listdir(out_dir):
            os.rmdir(out_dir)
        # The versions the editor kept of the world as it opened it (the script tests open it).
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)


PY_DRIVERS['report'] = level_report
SCENARIOS.append(("level report (roadmap part 78): the rebuilt village reported (its pieces by kind, quest, values, problems, the solver's and balance's sections, where "
                  "the hero can go (part 74's map, given to the check, and its picture), its Markdown and JSON files and its grid picture); its kept tests answered by --level-test (five pass, one fails, each saying what "
                  "happened); the solver's test failing after a breaking change and passing after its fix, and run by the report; no tests file and no world refused",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 78; not in the original game)", 0, 91000, ['--py', 'report'], {'NEOPETS_LEVELS_DIR': REPORTS}, None))
SCENARIOS.append(("level report (roadmap part 78): the editor's script commands report (the open world's sections as JSON lines) and holds (the level's tests looked at in play "
                  "after a blade's event: the count 1, a flag off, the quest new; a test that isn't one refused with its fix)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 78; not in the original game)", 0, 91000, ['--level-script', 'report'], {'NEOPETS_LEVELS_DIR': REPORTS},
                  both(both(both(has(r'script: report \{"name":"World 1 \(Meridell Village\)","of":"world","report":\[91000\],"summary":\{[^\n]*"pieces":33'),
                                 has(r'script: report \{"count":33,"kinds":\{[^\n]*"event":7')),
                            both(has(r'script: report \{[^\n]*"section":"solve"'),
                                 has(r'script: holds \{"holds":true,"now":"pieces is 1","test":"value pieces = 1"\}'))),
                       both(both(has(r'script: holds \{"holds":true,"now":"flag 300 is off","test":"flag 300 off"\}'),
                                 has(r'script: holds \{"holds":true,"now":"quest \\"The broken sword\\" is new","test":"quest \\"The broken sword\\" new"\}')),
                            has(r'script: holds \{"error":"[^\n]*isn\'t a test[^\n]*","fix":"holds TEST')))))

# Part 87 (buttons and modes): a counting game. Walking into event 3's box turns mode 2 on (a fixed camera 20 over the
# box looking straight down, the controls taking nothing) and shows the count; each Jump adds one, the attack held half
# a second adds one to held, three Jumps end the mode. Modes 7, 8 and 9 (above, side, and follow with the hero hidden)
# are turned on by the script for their pictures; boxes stand round to see them by.
TEST_LEVELS['buttons'] = {91000: 'name "Buttons"\nground grass\nstart at 0 0 0\n'
                                 'mode 2 camera fixed controls none at 0 20 4 turn 0 90 0\n'
                                 'event 3 box at 0 0 6 size 4 4 4 once do mode 2 on; counter presses "Presses"\n'
                                 'event 4 button jump mode 2 do add presses 1\n'
                                 'event 5 when once if value presses >= 3 do mode 2 off; counter presses off\n'
                                 'event 6 button attack hold 0.5 mode 2 do add held 1\n'
                                 'mode 7 camera above 25\n'
                                 'mode 8 camera side 14 turn 90 10 0\n'
                                 'mode 9 camera follow 10 controls aim hide turn 0 25 0\n'
                                 'solid 10 box at 6 0 6 size 2 2 2\nsolid 11 box at -6 0 10 size 2 4 2\nsolid 12 box at 0 0 16 size 6 3 1'}
# The hero put in the box (the area runs: he walked in, as far as the events know), two Jumps, the stick and the attack
# held (none of them moving him), the third Jump ending the mode, the stick walking him again; then each kind of mode
# camera's picture, and the hero's own camera back.
EDITOR_SCRIPTS['buttons'] = '''world open 91000
wait 4
play
wait 3
test panel off
log STEP start
mode
eye
hero
hero to 0 0 6
wait 2
log STEP on
mode
eye
hero
shot private/shots/p87_counting.png
pad JUMP
wait 0.6
pad JUMP
wait 0.6
pad WALK_UP 1
wait 0.5
pad ATTACK 1
wait 0.5
log STEP two
test watch
hero
mode
eye
pad CROSS
wait 1.5
log STEP off
mode
eye
hero
test watch
pad WALK_UP 1
wait 0.5
log STEP walked
hero
mode 7 on
wait 1.5
log STEP above
mode
eye
hero
shot private/shots/p87_above.png
mode 8 on
wait 1.5
log STEP side
mode
eye
hero
shot private/shots/p87_side.png
mode 9 on
wait 2.5
log STEP follow
mode
eye
hero
shot private/shots/p87_follow.png
mode 2 on
wait 1
log STEP fixed
mode
eye
shot private/shots/p87_fixed.png
mode 2 off
wait 1
log STEP own
mode
eye
shot private/shots/p87_own.png
'''


def buttons_and_modes(out):
    """Part 87: the mode comes on as the hero walks into the box, its fixed camera over the box looking down; two Jumps
    count two, the attack held counts once, and neither they nor the stick move the hero; the third Jump ends the mode,
    the view the hero's own camera kept behind it, and the stick walks him again; each kind of mode camera stands where
    its line says."""
    steps = {}
    for block in out.split('script: STEP ')[1:]:
        name, _, rest = block.partition('\n')
        steps[name.strip()] = rest
    if set(steps) != {'start', 'on', 'two', 'off', 'walked', 'above', 'side', 'follow', 'fixed', 'own'}:
        return f'the steps printed: {sorted(steps)}'
    num = r'(-?\d+\.\d+)'

    def eye(s):
        m = re.search(rf'script: eye at {num} {num} {num} looking {num} {num} {num}', steps[s])
        return [float(v) for v in m.groups()] if m else None

    def hero(s):
        m = re.search(rf'script: hero at {num} {num} {num}', steps[s])
        return [float(v) for v in m.groups()] if m else None

    def mode(s):
        m = re.search(r'script: (mode none|mode (\d+) on \| ([^|]*) \| follow way [-\d.]+ \| own eye ' + rf'{num} {num} {num})', steps[s])
        if not m:
            return None
        return ('none', None, None) if m.group(1) == 'mode none' else (int(m.group(2)), m.group(3).strip(), [float(m.group(k)) for k in (4, 5, 6)])

    def values(s):
        m = re.search(r'script: watch Values: (.*)', steps[s])
        return dict((k.strip(), int(v)) for k, v in (p.split('=') for p in m.group(1).split(',') if '=' in p)) if m else {}

    def near(a, b, d=0.05):
        return a is not None and b is not None and all(abs(x - y) <= d for x, y in zip(a, b))

    if mode('start') != ('none', None, None):
        return f'a mode was on at the start: {steps["start"][:200]}'
    on = mode('on')
    if not on or on[:2] != (2, 'camera fixed controls none'):
        return f'mode 2 didn\'t come on as the hero walked into the box: {steps["on"][:300]}'
    if not near(eye('on'), [0, 20, 4, 0, -1, 0], 0.02):
        return f'the view while mode 2 is on: {eye("on")}, not its fixed camera at 0 20 4 looking down'
    if values('two').get('presses') != 2 or values('two').get('held') != 1:
        return f'after two Jumps and the attack held: {values("two")}'
    if not near(hero('on'), hero('two')) or not near(hero('on'), hero('off')):
        return f'the hero moved while the mode was on: {hero("on")}, {hero("two")}, {hero("off")}'
    two = mode('two')
    if not two or two[0] != 2:
        return f'mode 2 wasn\'t still on after two Jumps: {steps["two"][:300]}'
    if mode('off') != ('none', None, None) or values('off').get('presses') != 3:
        return f'the third Jump didn\'t end the mode: {mode("off")}, {values("off")}'
    if not near(eye('off')[:3], two[2], 0.02):
        return f'the view after the mode, {eye("off")}, isn\'t the hero\'s own camera it kept behind it, {two[2]}'
    walked = hero('walked')
    if not walked or math.dist(walked, hero('off')) < 1.0:
        return f'the stick didn\'t walk the hero after the mode: {hero("off")} to {walked}'
    # Each camera: above 25 over his middle (1.75 up), side 14 from his middle looking along yaw 90 and down 10 degrees,
    # follow 10 from his middle, fixed at its place.
    h = hero('above')
    if mode('above')[0] != 7 or not near(eye('above'), [h[0], h[1] + 1.75 + 25, h[2], 0, -1, 0], 0.05):
        return f'the above camera: {eye("above")} for the hero at {h}'
    h = hero('side')
    c, s = math.cos(math.radians(10)), math.sin(math.radians(10))
    if mode('side')[0] != 8 or not near(eye('side'), [h[0] - 14 * c, h[1] + 1.75 + 14 * s, h[2], c, -s, 0], 0.05):
        return f'the side camera: {eye("side")} for the hero at {h}'
    h, e = hero('follow'), eye('follow')
    if mode('follow')[0] != 9 or abs(math.dist(e[:3], [h[0], h[1] + 1.75, h[2]]) - 10) > 0.05 or abs(e[4] + math.sin(math.radians(25))) > 0.01:
        return f'the follow camera: {e} for the hero at {h}'
    if mode('fixed')[0] != 2 or not near(eye('fixed'), [0, 20, 4, 0, -1, 0], 0.02):
        return f'mode 2 again: {eye("fixed")}'
    if mode('own') != ('none', None, None) or near(eye('own')[:3], [0, 20, 4], 1.0):
        return f'the hero\'s own camera didn\'t come back: {mode("own")} {eye("own")}'
    return None


SCENARIOS.append(("buttons and modes: a mode turned on by an area takes the camera (fixed, looking down) and the controls (none); "
                  "a button trigger counts three Jumps into a counter and a held attack once while the hero stays where he is; "
                  "the mode ends with the view and the controls as they were; each kind of mode camera (above, side, follow, fixed) "
                  "where its line puts it (the level editor's roadmap part 87)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 87: minigames anyone can make; the game's minigames are "
                  "fixed code, nothing here is the game's); the buttons are read from the virtual pad (bindings.rs)",
                  0, 91000, ['--level-script', 'buttons'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'buttons'), 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1'},
                  buttons_and_modes))


# Part 88 (score and lives): a snapping game. Walking into event 3's box starts a round (no snaps, three lives, the
# score and lives on the HUD, mode 2 on with lives); each Jump scores (and adds 1 or 2 to bonus, at random), the attack
# takes a life by an action, Square hurts the hero to death (a life lost, he is spared and put back); the lives
# running out end the mode, keep the best and roll a die. List 9's pick of points 10 and 11 is the one `near` sees.
TEST_LEVELS['score'] = {91000: 'name "Snaps"\nground grass\nstart at 0 0 0\n'
                               'mode 2 camera fixed controls none lives lives at 0 20 4 turn 0 90 0\n'
                               'point 10 at 4 0 12\npoint 11 at -4 0 12\nlist 9 10 11\n'
                               'event 3 box at 0 0 6 size 4 4 4 do set snaps 0; set lives 3; counter snaps "Snaps" score; counter lives "Lives" lives; mode 2 on\n'
                               'event 4 button jump mode 2 do add snaps 1; choose; add bonus 1; or; add bonus 2; end\n'
                               'event 5 button attack mode 2 do add lives -1\n'
                               'event 6 button talk mode 2 do hurt 999\n'
                               'event 7 out lives do if best snaps beaten; add beaten 1; end; best snaps; mode 2 off; random roll 1 6; pick 9\n'
                               'event 8 when if near 9 3 do add near 1\n'
                               'solid 12 box at 6 0 6 size 2 2 2'}
# The hero stands at each of the list's points (only the picked one is near), then two rounds: three snaps, a life
# taken by the attack, one by a death, the last by the attack (the best kept: 3); then one snap and three attacks (the
# best stays 3, not beaten).
EDITOR_SCRIPTS['score'] = """world open 91000
wait 4
play
wait 3
test panel off
log STEP start
score
hero to 4 0 12
wait 1
hero to -4 0 12
wait 1
log STEP near
score
test watch
hero to 0 0 6
wait 2
log STEP on
mode
score
hero
pad JUMP
wait 0.6
pad JUMP
wait 0.6
pad JUMP
wait 0.6
log STEP three
score
test watch
shot private/shots/p88_hud.png
pad ATTACK
wait 0.8
log STEP action
score
pad TALK
wait 2
log STEP died
score
hero
mode
test watch
pad ATTACK
wait 1.5
log STEP out
score
mode
test watch
hero to 0 0 20
wait 1
hero to 0 0 6
wait 2
log STEP again
score
shot private/shots/p88_best.png
pad JUMP
wait 0.6
pad ATTACK
wait 1.2
pad ATTACK
wait 1.2
pad ATTACK
wait 1.5
log STEP out2
score
mode
test watch
"""


def score_steps(out, names):
    steps = {}
    for block in out.split('script: STEP ')[1:]:
        name, _, rest = block.partition('\n')
        steps[name.strip()] = rest
    return steps if set(names) <= set(steps) else None


def score_line(step):
    m = re.search(r'script: score (none|(.+?) (\S+) best (none|-?\d+)) \| lives (none|(.+?) (\d+)) \| bests (.*?) \| picks (.*)', step)
    if not m:
        return None
    score = None if m.group(1) == 'none' else (m.group(2), m.group(3), None if m.group(4) == 'none' else int(m.group(4)))
    lives = None if m.group(5) == 'none' else (m.group(6), int(m.group(7)))
    return score, lives, m.group(8).strip(), m.group(9).strip()


def watch_values(step):
    m = re.search(r'script: watch Values: (.*)', step)
    return dict((k.strip(), int(v)) for k, v in (p.split('=') for p in m.group(1).split(',') if '=' in p)) if m else {}


def score_and_lives(out):
    """Part 88: the HUD's score and lives as the counters say; a life lost by an action and one by a death (the hero
    spared, his health full, back where the mode came on); the lives running out run the out event (the best kept,
    the mode ended, a die rolled and the list picking again); a second, lower round leaves the best; `near` of the list
    sees only its pick."""
    names = ['start', 'near', 'on', 'three', 'action', 'died', 'out', 'again', 'out2']
    steps = score_steps(out, names)
    if steps is None:
        return f'the steps printed: {re.findall(r"script: STEP (\w+)", out)}'
    sc = {k: score_line(steps[k]) for k in names}
    if any(v is None for v in sc.values()):
        return f'a score line is missing: {[k for k, v in sc.items() if v is None]}'
    if sc['start'][:2] != (None, None):
        return f'a score or lives before the round: {sc["start"]}'
    pick = re.fullmatch(r'9=(10|11)', sc['start'][3])
    if not pick:
        return f'list 9 didn\'t pick one of its points when the hero came in: {sc["start"][3]}'
    if watch_values(steps['near']).get('near') != 1:
        return f'near 9 held {watch_values(steps["near"]).get("near")} times for the hero at both points (its pick {pick.group(1)} only: 1)'
    if not re.search(r'script: mode 2 on', steps['on']) or sc['on'][:2] != (('Snaps', '0', None), ('Lives', 3)):
        return f'the round didn\'t start: {sc["on"]} {steps["on"][:200]}'
    if sc['three'][:2] != (('Snaps', '3', None), ('Lives', 3)):
        return f'after three Jumps: {sc["three"]}'
    v = watch_values(steps['three'])
    if not 3 <= v.get('bonus', 0) <= 6:
        return f'three choices of 1 or 2 made bonus {v.get("bonus")}'
    if not re.search(r'script: watch Counters: Snaps: 3 \(score\), Lives: 3 \(lives\)', steps['three']):
        return f'the watch\'s counters: {re.findall(r"script: watch Counters: .*", steps["three"])}'
    if sc['action'][1] != ('Lives', 2):
        return f'the attack didn\'t take a life: {sc["action"]}'
    if sc['died'][1] != ('Lives', 1) or not re.search(r'script: mode 2 on', steps['died']):
        return f'the death didn\'t take a life and spare him in the mode: {sc["died"]} {steps["died"][:300]}'
    hp = re.search(r'script: watch Hero at .*?HP (\d+)/(\d+)', steps['died'])
    if not hp or hp.group(1) != hp.group(2):
        return f'the spared hero\'s health isn\'t full: {hp.group(0)}'
    at = re.search(r'script: hero at (-?[\d.]+) (-?[\d.]+) (-?[\d.]+)', steps['died'])
    if not at or math.dist([float(at.group(1)), float(at.group(3))], [0, 6]) > 1.0:
        return f'the spared hero isn\'t back where the mode came on (0 0 6): {at.group(0) if at else steps["died"][:200]}'
    if sc['out'][:3] != (('Snaps', '3', 3), ('Lives', 0), 'snaps 3') or not re.search(r'script: mode none', steps['out']):
        return f'the lives running out: {sc["out"]}, {re.findall(r"script: mode.*", steps["out"])}'
    v = watch_values(steps['out'])
    if v.get('beaten') != 1 or not 1 <= v.get('roll', 0) <= 6:
        return f'the out event\'s if and roll: {v}'
    if sc['again'][:2] != (('Snaps', '0', 3), ('Lives', 3)):
        return f'the second round, its best shown: {sc["again"]}'
    if sc['out2'][:3] != (('Snaps', '1', 3), ('Lives', 0), 'snaps 3') or watch_values(steps['out2']).get('beaten') != 1:
        return f'a lower round changed the best, or beat it: {sc["out2"]} {watch_values(steps["out2"])}'
    if not all(os.path.exists(os.path.join('private', 'shots', f)) for f in ('p88_hud.png', 'p88_best.png')):
        return 'no pictures of the HUD'
    return None


SCENARIOS.append(("score and lives: a snapping game's score and lives on the HUD (counters shown as score and lives), Jumps scoring, a life "
                  "lost by an action and one by a death (the hero spared and put back), the lives running out (an out event keeping the "
                  "best, a best test, a die rolled, a list's pick and a choose), the best kept across a lower round (the level "
                  "editor's roadmap part 88)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 88: minigames anyone can make; the game's minigames are "
                  "fixed code, nothing here is the game's)",
                  0, 91000, ['--level-script', 'score'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'score'), 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1'},
                  score_and_lives))


# Part 91 (winning and losing): a snap race. Walking into event 3's box starts a round (no snaps, two lives, the score
# and lives on the HUD, a 10 s round timer, mode 2 on with its score and prizes: 25 NeoPoints for 2 snaps or more, item
# 57 for 4 or more); each Jump scores, the attack loses a life by an action; the timer running out wins the round, the
# lives running out lose it (the timer stopped, a text waiting after the loss).
TEST_LEVELS['end'] = {91000: 'name "Snap race"\nground grass\nstart at 0 0 0\n'
                             'mode 2 camera fixed controls none lives lives score snaps prize 2 money 25 prize 4 item 57 at 0 20 4 turn 0 90 0\n'
                             'event 3 box at 0 0 6 size 4 4 4 do set snaps 0; set lives 2; counter snaps "Snaps" score; counter lives "Lives" lives; timer round 10; mode 2 on\n'
                             'event 4 button jump mode 2 do add snaps 1\n'
                             'event 5 button attack mode 2 do add lives -1\n'
                             'event 6 out lives do timer round off; mode 2 lose; text "Try again?"\n'
                             'event 7 timer round do mode 2 win\n'
                             'solid 12 box at 6 0 6 size 2 2 2'}
# Run 1: four snaps before the timer (a win: both prizes, a new best); Circle retries (the round again, its best
# shown); one snap and two attacks (a loss: no prize, the best kept); Triangle closes it (the text waiting after the
# loss shows); the game saved into slot 1 of a test save file. Run 2, from a disc world, loads slot 1 (the hero is
# put back in the snap race): the best is there.
EDITOR_SCRIPTS['end'] = """world open 91000
wait 4
play
wait 3
test panel off
log STEP start
end
test watch
hero to 0 0 6
wait 2
log STEP on
mode
score
end
pad JUMP
wait 0.6
pad JUMP
wait 0.6
pad JUMP
wait 0.6
pad JUMP
wait 0.3
log STEP early
end
wait 8
log STEP won
end
mode
score
test watch
shot private/shots/p91_win.png
pad CIRCLE
wait 1
log STEP retry
end
mode
score
hero
pad JUMP
wait 0.6
pad ATTACK
wait 0.8
pad ATTACK
wait 0.3
log STEP lost
end
mode
wait 1.5
log STEP lostready
end
score
test watch
shot private/shots/p91_lose.png
pad TRIANGLE
wait 1
log STEP closed
end
mode
textbox
save 1
"""
TOOL_FRESH['end'] = ['save.bin', 'save.bin.quests.txt']
EDITOR_SCRIPTS['endload'] = """world warp 909
wait 3
load 1
wait 8
log STEP open
hero
score
end
"""


def end_steps(out):
    steps = {}
    for block in out.split('script: STEP ')[1:]:
        name, _, rest = block.partition('\n')
        steps[name.strip()] = rest
    return steps


def end_line(step):
    m = re.search(r'script: (end none|end mode (\d+) (won|lost) \| score (.*?) \| best (\S+)( new)? \| prizes (.*?) \| (ready|waiting))', step)
    if not m:
        return None
    if m.group(1) == 'end none':
        return 'none'
    return {'mode': int(m.group(2)), 'won': m.group(3) == 'won', 'score': m.group(4), 'best': m.group(5), 'new': bool(m.group(6)), 'prizes': m.group(7), 'ready': m.group(8) == 'ready'}


def end_np(step):
    m = re.search(r'script: watch Hero at .*?, (\d+) NP', step)
    return int(m.group(1)) if m else None


def winning_and_losing(out):
    """Part 91: the timer's win (the end screen with the score, a new best and both prizes given, its buttons waiting
    a second, the stinger), Circle's retry (the round again from its event, the best shown), the lives' loss (no prize,
    the best kept, not new), Triangle closing it (the actions after the loss go on), the save."""
    steps = end_steps(out)
    names = ['start', 'on', 'early', 'won', 'retry', 'lost', 'lostready', 'closed']
    if not set(names) <= set(steps):
        return f'the steps printed: {sorted(steps)}'
    e = {k: end_line(steps[k]) for k in names}
    if any(v is None for v in e.values()):
        return f'an end line is missing: {[k for k, v in e.items() if v is None]}'
    if e['start'] != 'none' or e['on'] != 'none' or e['early'] != 'none':
        return f'an end screen before the round ended: {e["start"]} {e["on"]} {e["early"]}'
    if not re.search(r'script: mode 2 on', steps['on']):
        return f'the round didn\'t start: {steps["on"][:200]}'
    np0 = end_np(steps['start'])
    won = e['won']
    if won == 'none' or not won['won'] or won['score'] != 'Snaps 4' or won['best'] != 'none' or not won['new'] or not won['ready']:
        return f'the win\'s end screen: {won}'
    if not won['prizes'].startswith('25 NP, ') or len(won['prizes']) <= len('25 NP, '):
        return f'the win\'s prizes: {won["prizes"]}'
    if not re.search(r'script: mode none', steps['won']) or end_np(steps['won']) != (np0 or 0) + 25:
        return f'the win left the mode on, or didn\'t give 25 NP: {re.findall(r"script: mode.*", steps["won"])} {np0} {end_np(steps["won"])}'
    if not re.search(r'END mode 2 won: score Snaps 4, best before none \(a new best\)', out):
        return 'no END trace of the win'
    if not re.search(r'script: score Snaps 4 best 4 \| lives Lives 2 \| bests snaps 4', steps['won']):
        return f'the win\'s best: {re.findall(r"script: score .*", steps["won"])}'
    if e['retry'] != 'none' or not re.search(r'script: mode 2 on', steps['retry']) or not re.search(r'script: score Snaps 0 best 4 \| lives Lives 2', steps['retry']):
        return f'Circle didn\'t start the round over: {e["retry"]} {re.findall(r"script: (?:mode|score) .*", steps["retry"])}'
    at = re.search(r'script: hero at (-?[\d.]+) (-?[\d.]+) (-?[\d.]+)', steps['retry'])
    if not at or math.dist([float(at.group(1)), float(at.group(3))], [0, 6]) > 1.0:
        return f'the retry didn\'t put the hero back where the round began: {at.group(0) if at else None}'
    lost = e['lost']
    if lost == 'none' or lost['won'] or lost['score'] != 'Snaps 1' or lost['best'] != '4' or lost['new'] or lost['prizes'] != 'none' or lost['ready']:
        return f'the loss\'s end screen (buttons not yet taken): {lost}'
    ready = e['lostready']
    if ready == 'none' or not ready['ready']:
        return f'the loss\'s end screen didn\'t take its buttons after a second: {ready}'
    if end_np(steps['lostready']) != end_np(steps['won']):
        return f'a prize for a score under 2: {end_np(steps["won"])} to {end_np(steps["lostready"])}'
    if not re.search(r'script: score Snaps 1 best 4 \| lives Lives 0 \| bests snaps 4', steps['lostready']):
        return f'the loss changed the best: {re.findall(r"script: score .*", steps["lostready"])}'
    if e['closed'] != 'none' or not re.search(r'script: textbox line 1: Try again\?', steps['closed']):
        return f'Triangle didn\'t close it, or the text after the loss didn\'t show: {e["closed"]} {re.findall(r"script: textbox.*", steps["closed"])}'
    if not re.search(r'script: saved slot 1 of ', steps['closed']):
        return f'the save: {re.findall(r"script: save.*", steps["closed"])}'
    # The jingles: 7 for the win, 3 for the loss (asked for, or refused by the game's own rule when the Sound page's
    # Master or Jingles level is 0 or another is playing).
    if not re.search(r'END mode 2 won: .* on tick \d+; stinger 7 (asked for|refused)', out) or not re.search(r'END mode 2 lost: .* on tick \d+; stinger 3 (asked for|refused)', out):
        return f'the win\'s stinger 7 or the loss\'s 3 wasn\'t chosen: {re.findall(r"END mode 2 .*", out)}'
    if not all(os.path.exists(os.path.join('private', 'shots', f)) for f in ('p91_win.png', 'p91_lose.png')):
        return 'no pictures of the end screens'
    return None


def best_loaded(out):
    """Part 91: the best kept in run 1 comes back with its saved game."""
    steps = end_steps(out)
    if 'open' not in steps:
        return f'the steps printed: {sorted(steps)}'
    if not re.search(r'script: loading slot 1', out) or not re.search(r'script: hero at [-\d. ]+ in world 91000', steps['open']):
        return f'the load didn\'t bring the hero back into the snap race: {re.findall(r"script: (?:loading|slot|hero).*", out)}'
    if not re.search(r'script: score none \| lives none \| bests snaps 4 \|', steps['open']):
        return f'the loaded game\'s bests: {re.findall(r"script: score .*", steps["open"])}'
    return None


END_ENV = {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'end'), 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_SAVE_FILE': os.path.join(LEVELS, 'end', 'save.bin')}
SCENARIOS.append(("winning and losing: a snap race's end screens: the round timer's win (the score, a new best kept, 25 NeoPoints and an item "
                  "given by the score's prizes, the win stinger), Circle's retry starting the round over, the lives' loss (no prize under "
                  "its least score, the best kept), Triangle closing it and the actions after the loss going on, the game saved (the level "
                  "editor's roadmap part 91)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 91: minigames anyone can make; the game's minigames are "
                  "fixed code, nothing here is the game's; the stingers are SPEC-0009's, 7 the item showcase's and 3 the death's)",
                  0, 91000, ['--level-script', 'end'], END_ENV, winning_and_losing))
SCENARIOS.append(("winning and losing: the best kept across a save and load (the level editor's roadmap part 91)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 91); the quests and values kept beside a saved slot (part 49)",
                  0, 91000, ['--level-script', 'endload'], END_ENV, best_loaded))


# Part 74, where the hero can go (docs/LEVEL-AI.md "Where the hero can go"): an island in deep water with a chest on
# it and an item on the near shore; the same with a bridge to it, and with a platform sliding to it and back; a copy
# of the rebuilt village (part 58) whose sword pieces 10, 11 and 12 lie 9 to 18 above the road; and the picture.
REACH = os.path.join(LEVELS, 'reach')
REACH_ISLAND = ('name "Island"\nstart at 0 0 -20\nwater 1 deep at 0 1 30 size 60 2 40\nsolid 2 box at 0 0 30 size 8 2 8\n'
                'chest 3 1023 1 item 40 1 at 0 2 30\nadd 4 item 41 at 10 0 -10')
TEST_LEVELS['reach'] = {
    91000: REACH_ISLAND,
    91001: REACH_ISLAND + '\nsolid 5 box at 0 0 18 size 4 1.5 18',
    91002: REBUILD_LEVEL,
    91003: REACH_ISLAND + '\nsolid 5 box at 0 0 7 size 4 1 4\nmover 6 slide 0 0 18 3 things 5 at 0 0 7',
}
EDITOR_SCRIPTS['reach'] = '''world open 91002
wait 6
editor
wait 3
reach
solve
'''
REACH_PICTURE = os.path.abspath(os.path.join(REACH, 'island-reach.png'))


def reach_json(out):
    """The JSON lines of `--level-reach --json` (part 74): its head, its problems and every line, or a problem."""
    import json
    lines = []
    for l in out.splitlines():
        if l.startswith('{'):
            try:
                lines.append(json.loads(l))
            except ValueError as e:
                return None, f'a line that is not JSON ({e}): {l[:120]}'
    head = next((l for l in lines if 'reach' in l and 'problem' not in l and 'kind' not in l), None)
    if head is None:
        return None, 'no {"reach": ...} line: ' + out[-300:]
    return (head, [l for l in lines if 'problem' in l], lines), None


def reach_island(out):
    got, problem = reach_json(out)
    if problem:
        return problem
    head, problems, _ = got
    if head['unreached'] != [3] or head['reached'] != [4] or head['places'] < 100 or abs(head['jump']['height'] - 3.2) > 0.05 or abs(head['jump']['distance'] - 14) > 0.5:
        return f'not the chest alone out of reach: {head}'
    p = problems[0]
    if p['problem'] != 'unreached' or p['id'] != 3 or p['kind'] != 'chest' or "can't be got to" not in p['message'] or 'bridge' not in p['fix']:
        return f'the chest: {p}'
    if not p.get('nearest') or not 5 < p['nearest'][2] < 10.5 or p.get('via') != ['walk']:
        return f'the chest\'s nearest place is not the near shore, walked to: {p}'
    traps = [q for q in problems if q['problem'] == 'trap']
    if traps:
        return f'a trap on the island level: {traps}'
    return None


def reach_joined(way):
    def test(out):
        got, problem = reach_json(out)
        if problem:
            return problem
        head, problems, _ = got
        if head['unreached'] or sorted(head['reached']) != [3, 4] or problems:
            return f'not everything got to: {head} {problems}'
        if not head['ways'].get(way):
            return f'no {way} among the ways: {head["ways"]}'
        return None
    return test


def reach_rebuild(out):
    got, problem = reach_json(out)
    if problem:
        return problem
    head, problems, _ = got
    if not {10, 11, 12} <= set(head['unreached']) or 6 not in head['reached']:
        return f'pieces 10, 11 and 12 are not all out of reach (with Sir Aldwin got to): reached {head["reached"]}, not {head["unreached"]}'
    for n in (10, 11, 12):
        p = next((q for q in problems if q.get('id') == n), {})
        if 'above the ground he can get to under it' not in p.get('message', '') or not p.get('fix', '').startswith(f'lower piece {n} to the ground at') or len(p.get('to') or []) != 3:
            return f'piece {n}: {p}'
    return None


def reach_solved(out):
    got, problem = solve_json(out)
    if problem:
        return problem
    head, lines = got
    if head['finished']:
        return 'finished, though the sword\'s pieces are out of reach'
    steps = [l for l in lines if l.get('finding') == 'step']
    if not steps:
        return 'no step finding: ' + '; '.join(l.get('message', '') for l in lines if 'finding' in l)[:500]
    f = steps[0]
    for want in ('quest "The broken sword" can\'t reach step 2', "the hero can't get to", 'piece 10 (an item to pick up)', 'piece 11 (', 'piece 12 ('):
        if want not in f['message']:
            return f'the step finding has no "{want}": {f["message"]}'
    if 'lower piece 10 to the ground at' not in f['fix']:
        return f'the fix does not lower piece 10: {f["fix"]}'
    return None


def reach_checked(out):
    lines = REBUILD_LEVEL.split('\n')
    for n in (10, 11, 12):
        line = 2 + lines.index(next(l for l in lines if l.startswith(f'add {n} ')))
        m = re.search(rf"91002\.txt:{line}: warning: the hero can't get to it: piece {n} [^\n]*\n    fix: lower piece {n} to the ground at", out)
        if not m:
            return f'no warning on piece {n}\'s line {line} with its fix: ' + '; '.join(re.findall(r'warning: [^\n]*', out))[:600]
    if not re.search(r'warning: quest "The broken sword" can\'t reach step 2 [^\n]*piece 10', out):
        return 'no warning for step 2 naming piece 10: ' + '; '.join(re.findall(r'warning: [^\n]*', out))[:600]
    return None


def reach_pictured(out):
    """The island's picture: its JSON line last (kind reach, the map's head, the chest ringed where it is), the
    file a whole PNG of that size, green where he goes and red on the island. The picture is then taken away."""
    try:
        got, problem = reach_json(out)
        if problem:
            return problem
        _, _, lines = got
        line = lines[-1]
        if line.get('kind') != 'reach' or line.get('reach', {}).get('unreached') != [3] or [u.get('id') for u in line.get('unreached', [])] != [3]:
            return f'the picture\'s line: {str(line)[:400]}'
        px = line['unreached'][0].get('px')
        if not px or not os.path.exists(REACH_PICTURE):
            return f'the chest is not on the picture, or there is no picture: {line["unreached"]}'
        w, h, bpp, rows = png_rows(REACH_PICTURE)
        if (w, h) != (line['width'], line['height']):
            return f'the picture is {w} by {h}, its line says {line["width"]} by {line["height"]}'

        def rgb(x, y):
            r = rows[int(y)]
            return tuple(r[int(x) * bpp:int(x) * bpp + 3])
        g = line['grid']
        to_px = lambda x, z: (g['origin_px'][0] + x / g['units_per_pixel'], g['origin_px'][1] + z / g['units_per_pixel'])
        greenish = lambda c: c[1] > c[0] + 30 and c[1] > c[2] + 30
        reddish = lambda c: c[0] > c[1] + 40 and c[0] > c[2] + 40
        # The near shore (by the start, off its dot and the grid's lines) green; the island's top, off the chest's ring
        # and the labels over it, red.
        shore = [rgb(*to_px(x, z)) for x, z in ((-6, -14), (6, -14), (-8, -4), (8, 4))]
        island = [rgb(*to_px(x, z)) for x, z in ((-2.5, 33), (2.5, 33))]
        if not all(greenish(c) for c in shore):
            return f'the near shore is not green: {shore}'
        if not all(reddish(c) for c in island):
            return f'the island is not red: {island}'
        return None
    finally:
        if os.path.exists(REACH_PICTURE):
            os.remove(REACH_PICTURE)


SCENARIOS.extend([
    ("where the hero can go (roadmap part 74): an island in deep water, its chest out of the hero's reach with a bridge, steps, a platform or a ladder as the fix, the item on the near shore got to",
     "this build's own level tool (docs/EDITOR-ROADMAP.md part 74, docs/LEVEL-AI.md Where the hero can go; the jump from SPEC-0033 Behavior 50, the rest this build's own, specs/REQUESTS.md R-0362)",
     0, 91000, ['--level-reach', '91000', '--json'], {'NEOPETS_LEVELS_DIR': REACH}, reach_island),
    ("where the hero can go (roadmap part 74): the island with a bridge to it, everything got to",
     "this build's own level tool (docs/EDITOR-ROADMAP.md part 74)", 0, 91001, ['--level-reach', '91001', '--json'], {'NEOPETS_LEVELS_DIR': REACH}, reach_joined('walk')),
    ("where the hero can go (roadmap part 74): the island with a platform sliding to it and back, everything got to by riding it",
     "this build's own level tool (docs/EDITOR-ROADMAP.md part 74)", 0, 91003, ['--level-reach', '91003', '--json'], {'NEOPETS_LEVELS_DIR': REACH}, reach_joined('ride')),
    ("where the hero can go (roadmap part 74): a copy of the rebuilt village, the sword's pieces 10, 11 and 12 above the road out of reach, each with its fix to lower it",
     "this build's own level tool (docs/EDITOR-ROADMAP.md parts 58 and 74)", 0, 91002, ['--level-reach', '91002', '--json'], {'NEOPETS_LEVELS_DIR': REACH}, reach_rebuild),
    ("where the hero can go (roadmap part 74): --level-solve on the copy, the quest's step 2 waiting on pieces 10, 11 and 12 that the hero can't get to, with the fix",
     "this build's own level tool (docs/EDITOR-ROADMAP.md parts 73 and 74)", 0, 91002, ['--level-solve', '91002', '--json'], {'NEOPETS_LEVELS_DIR': REACH}, reach_solved),
    ("where the hero can go (roadmap part 74): --level-check on the copy, each piece out of reach a warning on its line with its fix, and step 2's naming them",
     "this build's own level tool (docs/EDITOR-ROADMAP.md parts 73 and 74)", 0, 91002, ['--level-check', '91002'], {'NEOPETS_LEVELS_DIR': REACH}, reach_checked),
    ("where the hero can go (roadmap part 74): the island's picture from straight above, green where the hero goes, the island red and the chest ringed",
     "this build's own level tool (docs/EDITOR-ROADMAP.md parts 69 and 74)", 0, 91000, ['--level-reach', '91000', '--json', '--picture', REACH_PICTURE],
     {'NEOPETS_LEVELS_DIR': REACH, 'NEOPETS_NO_MOVIES': '1'}, reach_pictured),
    ("where the hero can go (roadmap part 74): the editor's script commands reach and solve on the open copy, the pieces out of reach named",
     "this build's own level editor (docs/EDITOR-ROADMAP.md part 74)", 0, 91002, ['--level-script', 'reach'], {'NEOPETS_LEVELS_DIR': REACH},
     both(has(r"script: can't get to: piece 10 \(an item to pick up\)[^\n]*\nscript:     fix: lower piece 10 "), has(r'script: step: quest "The broken sword" can\'t reach step 2 [^\n]*piece 10'))),
])


# Part 79: put it by something. A well (a solid cylinder) with a low round hill beside it under the ring's east lamp, a
# box, a character facing +x, a path, a pond of deep water, and a pen of four boxes 6 high (his jump is 3.2) shut on
# every side.
PLACE = os.path.join(LEVELS, 'place')
PLACE_LEVEL = ('name "Put it by something"\nstart at 0 0 -20 turn 0 0 0\n'
               'solid 1 cylinder at 0 0 0 size 3 1.2 3\nname 1 "Well"\n'
               'solid 2 box at 30 0 0 size 8 4 8\n'
               'add 3 character 914 0 at -20 0 10 turn 90 0 0\n'
               'path 4 dirt width 2 at -30 0 -30 points 0 0 0 20 0 0\n'
               'water 5 deep at 0 1 25 size 6 2 6\n'
               'hill 6 round at 6 0 0 size 8 1 8\n'
               'solid 7 box at 45 0 -45.5 size 12 6 1\nsolid 8 box at 45 0 -34.5 size 12 6 1\n'
               'solid 9 box at 39.5 0 -40 size 1 6 10\nsolid 10 box at 50.5 0 -40 size 1 6 10\n')
TEST_LEVELS['place'] = {91000: PLACE_LEVEL}
# A chest of the disc's to put against the box (`--level-catalog chest`).
PLACE_CHEST = [790, 1]


def put_it_by_something(env):
    """Part 79: a dry run in words (a ring of 8 lamps round the well facing in: where each would go, nothing written),
    a dry run in JSON (a lamp asked for in the pond: moved out of it, and why; strict, refused; one in the pen, where
    part 74's map says the hero can't get to, with its warning, and one outside it he can), then one batch of
    operations with places written (a ring of 8 lamps round the well at radius 6 facing out, a chest against the
    nearest wall of the box, a character in front of the other facing it, a lamp along the path every 5), each piece
    checked where it went: on the ground (the world asked again, `height`), 6 from the well and facing out, against
    the box's west side facing away from it, 2 from the character's front facing it, 5 apart along the path facing the
    way it runs; then the grid picture of the ring. Its files are taken away after."""
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    level = os.path.join(folder, '91000.txt')
    made = [os.path.join(folder, f) for f in ('place-ops.json', 'place-queries.txt', 'place-ring.png')]

    def run(*args):
        r = subprocess.run([exe] + list(args), env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
        lines = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
        return r.returncode, lines, r.stdout + r.stderr

    def out_of(x, z):
        return math.degrees(math.atan2(x, z))

    def same_angle(a, b):
        return abs((a - b + 180) % 360 - 180) < 0.1

    try:
        with open(level, encoding='utf-8') as f:
            before = f.read()
        # The dry run in words: facing in, nothing written.
        code, lines, text = run('--level-place', '91000', 'lamp', 'ring', '8', 'round', '1', 'radius', '6', 'facing', 'in', '--json')
        if code != 0 or len(lines) != 2 or not lines[0].get('ok') or lines[0].get('written') is not False or lines[1].get('dry') is not True or lines[1].get('written') is not False:
            return f'--level-place of a ring facing in: exit {code}: {text[-800:]}'
        placed = lines[0].get('placed', [])
        if len(placed) != 8 or lines[0].get('ids') != [p['id'] for p in placed]:
            return f'the dry ring placed {len(placed)}: {lines[0]}'
        for p in placed:
            x, y, z = p['at']
            if abs(math.hypot(x, z) - 6) > 0.02 or not same_angle(p['turn'][0], out_of(x, z) + 180):
                return f'a lamp of the ring facing in: {p}'
        with open(level, encoding='utf-8') as f:
            if f.read() != before:
                return 'the dry run changed the file'
        # The dry run in JSON: a lamp asked for in the pond goes to the nearest dry spot, saying why; strict, refused.
        code, lines, text = run('--level-place', '91000', '{"kind": "lamp", "place": {"at": [0, 0, 25]}}', '--json')
        moved = (lines[0].get('placed') or [{}])[0].get('moved') if lines else None
        if code != 0 or not moved or 'water' not in moved.get('why', '') or [moved.get('asked', [])[k] for k in (0, 2)] != [0, 25]:
            return f'a lamp asked for in the pond: exit {code}: {text[-600:]}'
        x, y, z = lines[0]['placed'][0]['at']
        if -3.5 + 0.02 < x < 3.5 - 0.02 and 25 - 3.5 + 0.02 < z < 25 + 3.5 - 0.02:
            return f'the lamp moved out of the pond is still over it: {lines[0]}'
        code, lines, text = run('--level-place', '91000', '{"kind": "lamp", "place": {"at": [0, 0, 25], "strict": true}}', '--json')
        if code != 1 or not lines or 'error' not in lines[0] or 'strict' not in lines[0].get('fix', ''):
            return f'a strict lamp in the pond: exit {code}: {text[-600:]}'
        # Part 74's map: a lamp in the pen is where the hero can't get to (said, and warned of), one by it is.
        code, lines, text = run('--level-place', '91000', '[{"kind": "lamp", "place": {"at": [45, 0, -40]}}, {"kind": "lamp", "place": {"at": [45, 0, -50]}}]', '--json')
        pen, by = ((l.get('placed') or [{}])[0] for l in lines[:2]) if len(lines) == 3 else ({}, {})
        if code != 0 or pen.get('at') != [45, 0, -40] or pen.get('reaches') is not False or not any("can't get to" in w for w in lines[0].get('warnings', [])) or by.get('reaches') is not True:
            return f'lamps in and by the pen: exit {code}: {text[-800:]}'
        # The batch, written.
        ops = [
            {'op': 'add', 'kind': 'lamp', 'place': {'ring': 8, 'round': 1, 'radius': 6, 'facing': 'out'}},
            {'op': 'add', 'kind': 'chest', 'chest': PLACE_CHEST, 'at': [20, 0, 2], 'place': {'wall': True}},
            {'op': 'add', 'kind': 'character', 'character': [914, 0], 'name': 'Visitor', 'place': {'near': 3, 'side': 'front', 'gap': 2, 'facing': 3}},
            {'op': 'add', 'kind': 'lamp', 'place': {'along': 4, 'every': 5, 'facing': 'along'}},
        ]
        with open(made[0], 'w', encoding='utf-8', newline='\n') as f:
            json.dump(ops, f)
        code, lines, text = run('--level-op', '91000', made[0])
        if code != 0 or len(lines) != 5 or not all(l.get('ok') for l in lines[:4]) or lines[4].get('written') is not True:
            return f'--level-op with places: exit {code}: {text[-1200:]}'
        ring, chest, visitor, along = (l.get('placed', []) for l in lines[:4])
        if len(ring) != 8 or len(chest) != 1 or len(visitor) != 1 or len(along) != 5:
            return f'placed {len(ring)}, {len(chest)}, {len(visitor)}, {len(along)}: {lines[:4]}'
        for p in ring:
            x, y, z = p['at']
            if abs(math.hypot(x, z) - 6) > 0.02 or not same_angle(p['turn'][0], out_of(x, z)) or p.get('moved') or p.get('reaches') is not True:
                return f'a lamp of the ring facing out: {p}'
        east = min(ring, key=lambda p: abs(p['at'][0] - 6) + abs(p['at'][2]))
        if east['at'][1] < 0.5:
            return f"the ring's east lamp isn't up on the hill: {east}"
        c = chest[0]
        if abs(c['at'][0] - (26 - 1.5 - 0.1)) > 0.05 or abs(c['at'][2] - 2) > 0.05 or not same_angle(c['turn'][0], -90) or c.get('against') != 'piece 2 (box)':
            return f"the chest isn't against the box's west side facing away from it: {c}"
        v = visitor[0]
        if abs(v['at'][0] - (-20 + 1.2 + 2 + 1.2)) > 0.02 or abs(v['at'][2] - 10) > 0.02 or not same_angle(v['turn'][0], -90):
            return f"the visitor isn't 2 in front of the character facing it: {v}"
        for k, p in enumerate(along):
            if abs(p['at'][0] - (-30 + 5 * k)) > 0.02 or abs(p['at'][2] + 30) > 0.02 or not same_angle(p['turn'][0], 90):
                return f'lamp {k} along the path: {p}'
        with open(level, encoding='utf-8') as f:
            after = f.read()
        if any(l not in after for l in before.splitlines()) or after.count('\nlamp ') != 13 or '\nchest ' not in after or 'name ' + str(v['id']) + ' "Visitor"' not in after:
            return f'the file after the batch: {after}'
        # Each piece on the ground: the world asked again where the ground is under it.
        everything = ring + chest + visitor + along
        with open(made[1], 'w', encoding='utf-8', newline='\n') as f:
            for p in everything:
                f.write(f"height {p['at'][0]} {p['at'][2]}\n")
        code, heights, text = run('--level-query', '91000', '--from', made[1], '--json')
        if code != 0 or len(heights) != len(everything):
            return f'--level-query of the pieces: exit {code}: {text[-600:]}'
        for p, h in zip(everything, heights):
            if h.get('is') != 'floor' or abs(h['at'][1] - p['at'][1]) > 0.05:
                return f"piece {p['id']} at {p['at']} isn't on the ground ({h})"
        # The ring from above, on the grid.
        code, lines, text = run('--level-shot', '91000', 'grid', '-12', '-12', '12', '12', made[2], '--json')
        line = lines[-1] if lines else {}
        dots = {q['id']: q.get('px') for q in line.get('pieces', [])}
        if code != 0 or line.get('kind') != 'grid' or not os.path.exists(made[2]) or any(not dots.get(p['id']) for p in ring):
            return f'the grid picture of the ring: exit {code}: {text[-600:]}'
        with open(made[2], 'rb') as f:
            problem = png_problem(f.read(), line.get('width'), line.get('height'))
        if problem:
            return f'the grid picture: {problem}'
        # Its dots round the well's: 6 units out, at the grid's scale.
        g = line['grid']
        cx, cy = g['origin_px'][0], g['origin_px'][1]
        for p in ring:
            px = dots[p['id']]
            if abs(math.hypot(px[0] - cx, px[1] - cy) * g['units_per_pixel'] - 6) > 0.6:
                return f"lamp {p['id']}'s dot {px} isn't 6 from the well's {[cx, cy]} on the picture"
        return None
    finally:
        keep = os.environ.get('NEOPETS_SCEN_KEEP_PICTURES')
        for f in made:
            if os.path.exists(f) and not (keep and f.endswith('.png')):
                os.remove(f)
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['place'] = put_it_by_something
SCENARIOS.append(("put it by something (roadmap part 79): a ring of 8 lamps round a well at radius 6 (each on the ground, 6 from it, facing out, where the hero gets to; a dry run facing in), a chest against the nearest wall of a box, a character in front of another facing it, a lamp along a path every 5, a lamp asked for in a pond moved out of it, one in a shut pen where he can't get to, and the ring's grid picture",
                  "this build's own tool for AIs (docs/EDITOR-ROADMAP.md part 79, docs/LEVEL-AI.md Put it by something), placed on the game's ground probe, walls and solids as part 68's queries read them",
                  0, 91000, ['--py', 'place'], {'NEOPETS_LEVELS_DIR': os.path.abspath(PLACE)}, None))


# Part 80 (templates): the sixteen templates that come with the game (its folder's templates; part 92's eight minigames
# among them) listed with their blanks; each made with its defaults in a fresh world, checked, and its quest (where it
# has one: not the shop's, the square's or the minigames') finished by the solver; the fetch quest made into a world
# whose character Hector stands in for its giver and played through by the player bot, as the treasure hunt is; the
# locked door made turned a quarter; a value of the wrong type, a blank the template hasn't, a piece the world hasn't
# and a needed blank left out refused with their blank and fix, the file left as it was; a user's template (the levels
# folder's templates folder) listed first, one with a mistake listed with its line. Then in the editor: the Project
# panel's Templates folder, the treasure hunt put in by the script, and the world solved.
TEMPLATE_LEVELS = os.path.abspath(os.path.join(LEVELS, 'templates'))
TEMPLATE_NAMES = ['arena', 'catch', 'defend', 'door', 'escort', 'fetch', 'hunt', 'maze', 'pattern', 'race', 'seek', 'shop', 'square', 'targets', 'trial', 'whack']
# Part 125's five quest templates across worlds (outline templates), made over a campaign, not into one world.
QUEST_TEMPLATE_NAMES = ['errand', 'favours', 'gather', 'opening', 'reply']
SHIPPED_TEMPLATES = sorted(TEMPLATE_NAMES + QUEST_TEMPLATE_NAMES)
TEMPLATE_QUESTS = {'arena': 'The arena', 'door': 'The locked door', 'escort': 'Safe passage', 'fetch': 'Lost and found', 'hunt': 'Treasure hunt', 'trial': 'Beat the clock'}
TEST_LEVELS['templates'] = {
    91000: 'name "Hector\'s field"\nground grass\nstart at 0 0 0\nadd 1 character 914 0 at 6 0 4 turn 180 0 0\nname 1 "Hector"',
    91001: 'name "Template editor"\nground grass\nstart at 0 0 0',
}
EDITOR_SCRIPTS['templates'] = '''world open 91001
wait 3
project Templates
add print
wait 2
shot private/shots/p80_templates.png
template place hunt 0 0 20
wait 3
shot private/shots/p80_hunt.png
solve
template place nothing 0 0 0
template list
template make fetch at 30 0 0 with count=zero
'''
# A user's template: one needed blank (no default), a thing named by its catalogue name.
TEMPLATE_NEED = '''neo-rs template 1
about "A sign that needs its words."
blank words text "what the sign says"
blank height number default 0 min 0 max 20 "how high it stands"
sign 1 "{words}" at 0 {height} 0
'''
TEMPLATE_BROKEN = '''neo-rs template 1
about "A template with a mistake on its fourth line: a blank of a type there isn't."
blank count whole default 2 "how many"
blank size huge default 2 "how big"
repeat count
point {10 + n} at {n * size} 0 0
end
'''


def templates_made(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    mine = os.path.join(folder, 'templates')
    made, files = [], [os.path.join(mine, 'need.txt'), os.path.join(mine, 'broken.txt')]

    def run(*args, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def text_of(pack):
        with open(os.path.join(folder, f'{pack}.txt'), encoding='utf-8') as f:
            return f.read()

    def fresh(name):
        code, out, err = run('--level-new', name)
        try:
            w = int(out.split()[0])
        except (IndexError, ValueError):
            raise ValueError(f'--level-new: {code} {out} {err[-200:]}')
        made.append(w)
        return w

    def playtest(world, quest):
        code, out, err = run('--level-playtest', str(world), 'quest', quest, '--json', wait=900)
        lines = jl(out)
        end = lines[-1] if lines else {}
        if code != 0 or end.get('ended') != 'all goals reached' or end.get('reached') != 1:
            return f'the bot on world {world}\'s quest "{quest}": {code} {[l for l in lines if l.get("did") != "target"][-6:]} {err[-300:]}'
        return None

    try:
        # The list: the twenty-one that come with the game (part 125's five quests across worlds among them), each with
        # its blanks.
        code, out, err = run('--level-templates', '--json')
        lines = jl(out)
        if code != 0 or [l.get('template') for l in lines] != SHIPPED_TEMPLATES or any(not l.get('blanks') or not l.get('about') or 'error' in l for l in lines):
            return f'--level-templates --json: {code} {out[:600]} {err[-300:]}'
        giver = next((b for b in next(l for l in lines if l['template'] == 'fetch')['blanks'] if b['name'] == 'giver'), {})
        if giver.get('type') != 'character' or giver.get('default') != '914 0' or giver.get('piece') != 1 or giver.get('needed') is not False or not giver.get('about'):
            return f'the fetch quest\'s giver blank: {giver}'
        code, text, _ = run('--level-templates')
        if code != 0 or 'fetch' not in text or 'giver' not in text or text.lstrip().startswith('{'):
            return f'--level-templates as text: {code} {text[:400]}'
        # Each made with its defaults in a fresh world, checked, its quest finished by the solver.
        worlds = {}
        for name in TEMPLATE_NAMES:
            w = fresh(f'Template {name}')
            worlds[name] = w
            code, out, err = run('--level-make', name, str(w), 'at', '0', '0', '20', '--json')
            lines = jl(out)
            head = lines[0] if lines else {}
            if code != 0 or not head.get('ok') or not head.get('written') or head.get('errors') != 0 or head.get('template') != name or head.get('world') != w or not head.get('made') or head.get('ids') != [m['id'] for m in head['made']]:
                return f'--level-make {name} {w}: {code} {lines[:2]} {err[-300:]}'
            solved = lines[1] if len(lines) > 1 else {}
            if name in TEMPLATE_QUESTS and (head.get('finished') is not True or solved.get('finished') is not True or f'"{TEMPLATE_QUESTS[name]}"' not in text_of(w)):
                return f'the solver on {name} in world {w}: {lines[:3]}'
            code, out, _ = run('--level-check', str(w), '--json')
            if code != 0 or (jl(out) or [{}])[-1].get('errors') != 0:
                return f'--level-check of {name} in world {w}: {code} {out[-400:]}'
        # The fetch quest made into Hector's field, Hector its giver (a piece of the world stands in for the
        # template's piece 1), two to find; then played through by the bot, as the treasure hunt is.
        before = text_of(91000)
        code, out, err = run('--level-make', 'fetch', '91000', 'at', '0', '0', '12', 'with', 'giver=Hector', 'count=2', 'item=Speckled', 'Negg', '--json')
        lines = jl(out)
        head = lines[0] if lines else {}
        if code != 0 or not head.get('ok') or head.get('stand_ins') != [{'piece': 1, 'id': 1, 'blank': 'giver'}] or head.get('blanks', {}).get('count') != '2' or head.get('finished') is not True:
            return f'fetch into Hector\'s field: {code} {lines[:2]} {err[-300:]}'
        after = text_of(91000)
        if not after.startswith(before.rstrip('\n')) or after.count('character 914 0') != 1 or not re.search(r'^talk \d+ 1 ', after, re.M):
            return f'Hector\'s field after the fetch quest: {after}'
        problem = playtest(91000, 'Lost and found') or playtest(worlds['hunt'], 'Treasure hunt')
        if problem:
            return problem
        # The locked door turned a quarter about its point: its gate turned, its key (template 15 ahead and 8 aside)
        # where the turn puts it.
        w = fresh('Template turned')
        code, out, err = run('--level-make', 'door', str(w), 'at', '0', '0', '20', 'turn', '90', '--json')
        head = (jl(out) or [{}])[0]
        turned = text_of(w)
        if code != 0 or not head.get('ok') or head.get('turn') != 90 or 'turn 90 0 0' not in turned.split('gate ', 1)[1].split('\n', 1)[0] or 'item 16 at -15 0 28' not in turned:
            return f'the door turned: {code} {head} {turned}'
        # Mistakes: each refused with its blank and fix, the world's file as it was.
        before = text_of(w)
        for words, blank, said in ((['count=zero'], 'count', 'whole'), (['colour=red'], 'colour', 'no blank'), (['giver=Nobody'], 'giver', 'Nobody'), (['item=99999'], 'item', '99999')):
            code, out, err = run('--level-make', 'fetch', str(w), 'at', '30', '0', '0', 'with', *words, '--json')
            lines = jl(out)
            bad = [l for l in lines if l.get('blank') == blank]
            if code != 1 or not bad or said not in bad[0].get('error', '') or not bad[0].get('fix') or lines[-1].get('ok') is not False or lines[-1].get('written') is not False:
                return f'--level-make with {words}: {code} {lines} {err[-200:]}'
            if text_of(w) != before:
                return f'the refused make with {words} changed the file'
        # A user's templates: listed first; the broken one with its line; the needed blank refused when left out,
        # and made when given.
        os.makedirs(mine, exist_ok=True)
        for f, text in zip(files, (TEMPLATE_NEED, TEMPLATE_BROKEN)):
            with open(f, 'w', encoding='utf-8', newline='\n') as out_file:
                out_file.write(text)
        code, out, _ = run('--level-templates', '--json')
        lines = jl(out)
        names = [l.get('template') for l in lines]
        if names[:2] != ['broken', 'need'] or names[2:] != SHIPPED_TEMPLATES or 'error' not in lines[0] or lines[0].get('line') != 4 or 'error' in lines[1]:
            return f'the list with the user\'s templates: {lines[:3]}'
        need = next((b for b in lines[1]['blanks'] if b['name'] == 'words'), {})
        if need.get('needed') is not True or 'default' in need:
            return f'the needed blank: {lines[1]}'
        code, out, _ = run('--level-make', 'need', str(w), 'at', '30', '0', '0', '--json')
        lines = jl(out)
        if code != 1 or not any(l.get('blank') == 'words' and l.get('fix') for l in lines) or text_of(w) != before:
            return f'the needed blank left out: {code} {lines}'
        code, out, _ = run('--level-make', 'need', str(w), 'at', '30', '0', '0', 'with', 'words=Welcome to the', 'field', 'height=2', '--json')
        head = (jl(out) or [{}])[0]
        if code != 0 or not head.get('ok') or 'sign ' not in text_of(w) or '"Welcome to the field" at 30 2 0' not in text_of(w):
            return f'the user\'s template made: {code} {head} {text_of(w)[-300:]}'
        return None
    finally:
        for w in made:
            remove_world_files(folder, w)
        for f in files:
            if os.path.exists(f):
                os.remove(f)
        if os.path.isdir(mine) and not os.listdir(mine):
            os.rmdir(mine)
        for pack in (91000, 91001):
            versions = os.path.join(folder, 'versions', str(pack))
            if os.path.isdir(versions):
                for f in os.listdir(versions):
                    os.remove(os.path.join(versions, f))
                os.rmdir(versions)
        for f in os.listdir(os.path.join(folder, 'playtest')) if os.path.isdir(os.path.join(folder, 'playtest')) else []:
            os.remove(os.path.join(folder, 'playtest', f))


PY_DRIVERS['templates'] = templates_made
SCENARIOS.append(("templates (roadmap part 80): the twenty-one that come with the game listed with their blanks, the sixteen of pieces each made with its defaults in a fresh world, checked "
                  "and its quest finished by the solver; the fetch quest made with a piece of the world (Hector) standing in for its giver and played through "
                  "by the player bot, as the treasure hunt is; the locked door turned a quarter; values of the wrong type, a blank it hasn't, a piece and a "
                  "thing that aren't, and a needed blank left out refused with their blank and fix and the file left as it was; a user's templates listed "
                  "first (one with a mistake, with its line)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 80; not in the original game)", 0, 91000, ['--py', 'templates'], {'NEOPETS_LEVELS_DIR': TEMPLATE_LEVELS}, None))
SCENARIOS.append(("templates (roadmap part 80) in the editor: the Project panel's Templates folder lists the twenty-one, the script's template place puts the "
                  "treasure hunt in with its defaults and the world can be finished; a template it hasn't, the script's template list, and a refused template make",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 80; not in the original game)", 0, 91001, ['--level-script', 'templates'], {'NEOPETS_LEVELS_DIR': TEMPLATE_LEVELS},
                  lambda out: (has(r'add window: hunt \| template: A treasure hunt')(out) or has(r'add window: fetch \| template: ')(out)
                               or has(r'script: template hunt put \[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11\] into world 91001')(out)
                               or has(r'script: world 91001: can be finished')(out) or has(r'script: quest "Treasure hunt" \(quest 2 in world 91001\): can be finished')(out)
                               or has(r"script: template nothing: there's no template of that name")(out)
                               or count(r'script: template \{"about"', 21)(out)
                               or has(r'script: template \{"blank":"count","error":[^\n]*"fix"')(out) or has(r'script: template \{"ok":false,"template":"fetch","world":91001,"written":false\}')(out))))


# Part 83 (laying out a place): a village laid out in a fresh world of the user's in one layout (--level-layout): the
# ground from a description (a wide valley north to south with a river in it, hills to the east, a low hill to the
# northwest, a deep lake to the southwest), a sketch of two streets crossing with a hall of Market Town's kit (its
# walls, floor and roof; its door toward the street) and plots along the streets, paths between two plots, from the
# hall's door across the river, and round the lake, trees scattered (kept off the paths, out of the plots and away
# from the water, on gentle ground, apart) and lamps along the street. Then: part 74's map says the hero gets to every
# plot (the layout's answer, and --level-reach), part 75's bot walks along every path, and the grid picture
# and a picture from above the village are taken (and looked at). A dry run first writes nothing; the trees' step
# again gives the same places from the same seed; a layout whose last step can't go in writes nothing; a word a
# description doesn't take is refused with the words it takes.
LAYOUT = os.path.join(LEVELS, 'layout')
TEST_LEVELS['layout'] = {91000: 'name "Laid out"\nground grass\nstart at -6 0 -24 turn 0 0 0',
                         91001: 'name "Layout editor"\nground grass\nstart at 0 0 -10 turn 0 0 0'}
# The script's layout in the editor: a path and lamps beside it laid out in the open world (its answers printed, the
# file written and read again), then a step it doesn't take and a line that isn't JSON refused.
EDITOR_SCRIPTS['layout'] = '''world open 91001
wait 3
layout {"steps": [{"step": "path", "from": [0, 0], "to": [30, 20], "name": "Mill path", "look": "gravel"}, {"step": "scatter", "thing": {"kind": "lamp"}, "count": 3, "seed": 2, "area": [-10, -10, 40, 30], "near": [["Mill path", 3]], "apart": 6, "size": 0.5}]}
wait 3
shot private/shots/p83_layout.png
layout {"steps": [{"step": "dig", "at": [0, 0]}]}
layout this isn't JSON
'''
LAYOUT_KIT = {'wall': {'scenery': [KIT_PACK, KIT_WALL[0], KIT_WALL[1], KIT_WALL[2]], 'size': list(KIT_WALL[3:])},
              'floor': {'scenery': [KIT_PACK, KIT_FLOOR[0], KIT_FLOOR[1], KIT_FLOOR[2]], 'size': list(KIT_FLOOR[3:])},
              'roof': {'scenery': [KIT_PACK, KIT_ROOF[0], KIT_ROOF[1], KIT_ROOF[2]], 'size': list(KIT_ROOF[3:])}}
# The Farm Road pine (the 'trees' level's foliage).
LAYOUT_TREE = {'kind': 'plants', 'world': 934, 'key': 4}
LAYOUT_TREES = {'step': 'scatter', 'thing': LAYOUT_TREE, 'count': 30, 'seed': 7, 'area': [-70, -60, 30, 60], 'apart': 7, 'size': 2, 'slope': 18, 'water': {'away': 4}}
LAYOUT_LAKE = (-100, 100, 14)
LAYOUT_STEPS = [
    {'step': 'ground', 'describe': 'valley north-south wide, river in it at 40 0, hills east, hill northwest low, lake southwest radius 14 deep', 'cell': 4},
    {'step': 'sketch', 'at': [-6, 0], 'cell': 4, 'street': {'look': 'cobbles', 'width': 4},
     'grid': ['........|........'] * 4 + ['--------+--------'] + ['........|........'] * 4,
     'rooms': [{'rect': [2, 6, 18, 18]}], 'kit': LAYOUT_KIT, 'roof': True,
     'plots': {'size': [10, 10], 'gap': 2, 'every': 13}},
    {'step': 'path', 'from': 'Plot 2', 'to': 'Plot 4', 'via': [[-26, 24]], 'look': 'dirt', 'width': 2},
    {'step': 'path', 'from': 'Room 1', 'to': [52, 20], 'look': 'gravel', 'width': 2.5},
    {'step': 'path', 'from': [-70, 100], 'to': [-130, 100], 'look': 'dirt', 'width': 2, 'name': 'Lake path'},
    LAYOUT_TREES,
    {'step': 'scatter', 'thing': {'kind': 'lamp'}, 'count': 6, 'seed': 3, 'area': [-40, -18, 28, 18], 'near': [['Street 1', 3]], 'apart': 12, 'size': 0.5, 'path_gap': 0.5, 'tries': 1000},
]


def laying_out_a_place(env):
    """Part 83: the village laid out (LAYOUT_STEPS) in the 'layout' world, each step's answer and the file checked;
    then where the hero can go, the bot along the paths and the pictures. Its files are taken away after (the
    pictures kept with NEOPETS_SCEN_KEEP_PICTURES)."""
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    level = os.path.join(folder, '91000.txt')
    made = [os.path.join(folder, f) for f in ('layout.json', 'layout-again.json', 'layout-bad.json', 'layout-grid.png', 'layout-view.png')]

    def run(*args, wait=900):
        r = subprocess.run([exe] + list(args), env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        lines = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
        return r.returncode, lines, r.stdout + r.stderr

    def write(f, v):
        with open(f, 'w', encoding='utf-8', newline='\n') as h:
            json.dump(v, h)

    def read(f):
        with open(f, encoding='utf-8') as h:
            return h.read()

    try:
        before = read(level)
        write(made[0], {'steps': LAYOUT_STEPS})
        # A dry run: every step would go in; nothing written.
        code, lines, text = run('--level-layout', '91000', made[0], '--dry')
        if code != 0 or len(lines) != len(LAYOUT_STEPS) + 1 or not all(l.get('ok') for l in lines) or lines[-1].get('dry') is not True or lines[-1].get('written') is not False:
            return f'the dry run: exit {code}: {text[-1500:]}'
        if read(level) != before or os.path.exists(os.path.join(folder, '91000.land')):
            return 'the dry run wrote the world'
        # The layout, written.
        code, lines, text = run('--level-layout', '91000', made[0])
        if code != 0 or len(lines) != len(LAYOUT_STEPS) + 1 or not all(l.get('ok') for l in lines):
            return f'the layout: exit {code}: {text[-2000:]}'
        ground, sketch, p1, p2, p3, trees, lamps, summary = lines
        if summary.get('written') is not True or not summary.get('land') or summary.get('errors') != 0 or not summary.get('version'):
            return f'the summary: {summary}'
        # The ground: the valley, the river (waded) and the lake (deep), the start on the valley's floor.
        shapes = [s['shape'] for s in ground.get('shapes', [])]
        if shapes != ['valley', 'river', 'hill', 'hill', 'hill', 'hill', 'lake'] or ground.get('cell') != 4 or ground['shapes'][-1].get('at') != list(LAYOUT_LAKE[:2]):
            return f'the ground\'s shapes: {ground}'
        rivers = [w for w in ground['water'] if w['name'] == 'River']
        lake = [w for w in ground['water'] if w['name'] == 'Lake']
        if len(rivers) < 6 or any(w['deep'] for w in rivers) or len(lake) != 1 or not lake[0]['deep'] or ground.get('lowest', 0) > -9 or ground.get('highest', 0) < 10:
            return f'the ground\'s water and heights: {ground}'
        if abs(ground.get('start', [0, 0, 0])[1] + 12) > 0.2:
            return f'the start isn\'t on the valley\'s floor: {ground.get("start")}'
        # The sketch: two streets, the hall (its door north, toward the street), the plots facing the streets.
        if [s['street'] for s in sketch['streets']] != ['Street 1', 'Street 2'] or len(sketch['rooms']) != 1 or sketch['rooms'][0]['door'] != 'north' or len(sketch['rooms'][0]['ids']) < 8:
            return f'the sketch\'s streets and room: {sketch}'
        plots = sketch['plots']
        if len(plots) < 5 or [p['plot'] for p in plots] != [f'Plot {k + 1}' for k in range(len(plots))] or sketch.get('levelled') is not True:
            return f'the sketch\'s plots: {plots}'
        for p in plots:
            x, y, z = p['at']
            if p['facing'] not in (0, 180) or abs(abs(z) - 9) > 0.01:
                return f'a plot not facing the street 2 back from it: {p}'
        # Part 74: the hero gets to every plot.
        reached = summary.get('plots', [])
        if len(reached) != len(plots) or not all(r.get('reached') is True for r in reached) or summary.get('unreached_plots') != 0:
            return f'the plots the hero gets to: {reached}'
        # The paths: ends on the ground; the lake path round the lake, never over its water.
        for p in (p1, p2, p3):
            if p.get('points', 0) < 2 or p.get('tight') or p.get('length', 0) <= 0:
                return f'a path: {p}'
        if p2.get('wading', 0) <= 0:
            return f'the path from the hall over the river doesn\'t wade it: {p2}'
        cx, cz, r = LAYOUT_LAKE
        file = read(level)

        def points(id):
            """A path's points in the world, from its line in the file."""
            line = next((l for l in file.splitlines() if l.startswith(f'path {id} ')), '')
            if ' at ' not in line or ' points ' not in line:
                return []
            at = [float(v) for v in line.split(' at ')[1].split()[:3]]
            pts = [float(v) for v in line.split(' points ')[1].split()]
            return [[round(at[i] + pts[k + i], 2) for i in range(3)] for k in range(0, len(pts) - 2, 3)]

        # (Its water's edge is 11.5 from its middle: the bed is 0.3 deep there.)
        way = [(q[0], q[2]) for q in points(p3['id'])]
        lake_line = way
        along = [(a[0] + (b[0] - a[0]) * t / 20, a[1] + (b[1] - a[1]) * t / 20) for a, b in zip(way, way[1:]) for t in range(21)]
        if len(way) < 3 or any(math.hypot(x - cx, z - cz) < 11 for x, z in along):
            return f'the lake path goes over the lake: {lake_line}'
        if p3['length'] < 60 + 4:
            return f'the lake path is no longer than straight across: {p3}'
        # Trees: apart, their solid trunks (and the hero's width) off the paths, out of the plots and the hall, away
        # from the water; lamps by the street.
        if trees.get('placed') != 30 or lamps.get('placed') != 6 or abs(trees.get('footprint', 0) - 2 * (5.5 + 1.175)) > 0.01:
            return f'the scatters: {trees} {lamps}'
        spots, r = trees['at'], trees['footprint'] / 2

        def off_box(a, x0, z0, x1, z1):
            return math.hypot(max(x0 - a[0], a[0] - x1, 0), max(z0 - a[2], a[2] - z1, 0))

        for i, a in enumerate(spots):
            if any(math.hypot(a[0] - b[0], a[2] - b[2]) < 7 - 0.01 for b in spots[i + 1:]):
                return f'two trees closer than 7: {a}'
            if any(off_box(a, p['at'][0] - 5, p['at'][2] - 5, p['at'][0] + 5, p['at'][2] + 5) < r - 0.01 for p in plots):
                return f"a tree's trunk in a plot: {a}"
            if off_box(a, -40, 0, 28, 0) < 2 + 1 + r - 0.01 or off_box(a, -6, -18, -6, 18) < 2 + 1 + r - 0.01:
                return f"a tree's trunk on a street: {a}"
            if off_box(a, 2, 6, 18, 18) < r - 0.01:
                return f"a tree's trunk in the hall: {a}"
        for a in lamps['at']:
            if not 2 + 0.75 - 0.01 <= abs(a[2]) <= 2 + 3 + 0.01:
                return f'a lamp not beside the street: {a}'
        if 'terrain 4' not in file or file.count('\nlamp ') != 6 or '"Plot 1"' not in file or '"Room 1"' not in file or '"Lake path"' not in file or '\nplants ' not in file:
            return f'the file after the layout: {file[:1500]}'
        # The same seed, the same places: the trees' step again (dry) on the world as it is now.
        write(made[1], {'steps': [LAYOUT_TREES], 'dry': True, 'reach': False})
        code, again, text = run('--level-layout', '91000', made[1])
        # (The same places across; heights within the land file's rounding.)
        same = len(again[0].get('at', [])) == len(spots) and all(a[0] == b[0] and a[2] == b[2] and abs(a[1] - b[1]) < 0.05 for a, b in zip(again[0]['at'], spots)) if again else False
        if code != 0 or len(again) != 2 or not same:
            return f'the trees again from the same seed: exit {code}: {text[-800:]}'
        # All or none: a layout whose second step can't go in (lamps in the lake: every place is in its water) writes
        # nothing.
        write(made[2], {'steps': [{'step': 'scatter', 'thing': {'kind': 'lamp'}, 'count': 2, 'area': [-40, -18, 28, 18]},
                                  {'step': 'scatter', 'thing': {'kind': 'lamp'}, 'count': 3, 'area': {'round': [cx, cz], 'radius': 5}}]})
        code, bad, text = run('--level-layout', '91000', made[2])
        if code != 1 or len(bad) != 3 or 'error' not in bad[1] or bad[1].get('step') != 1 or 'no place' not in bad[1]['error'] or bad[0].get('written') is not False or bad[2].get('written') is not False or read(level) != file:
            return f'a layout with a step that can\'t go in: exit {code}: {text[-800:]}'
        write(made[2], {'steps': [{'step': 'ground', 'describe': 'a mountain north'}]})
        code, bad, text = run('--level-layout', '91000', made[2])
        if code != 1 or 'mountain' not in bad[0].get('error', '') or 'valley' not in bad[0].get('fix', '') or bad[0].get('step') != 0:
            return f'a word a description doesn\'t take: exit {code}: {text[-800:]}'
        # Part 74 on the world as written.
        code, reach, text = run('--level-reach', '91000', '--json')
        if code != 0 or not reach:
            return f'--level-reach: exit {code}: {text[-800:]}'
        # Part 75's bot walks every path the layout made, the streets too: along each from one end to the other, to
        # each of its points in turn and places on it between them (8 apart at most), with no fall and no stop.
        goals = []
        for id in [s['id'] for s in sketch['streets']] + [p1['id'], p2['id'], p3['id']]:
            way = points(id)
            if len(way) < 2:
                return f'path {id} has no points in the file'
            along = [way[0]]
            for a, b in zip(way, way[1:]):
                n = max(1, math.ceil(math.hypot(b[0] - a[0], b[2] - a[2]) / 8))
                along += [[a[i] + (b[i] - a[i]) * t / n for i in range(3)] for t in range(1, n + 1)]
            for q in along:
                goals += ['reach'] + [str(round(v, 2)) for v in q]
        code, play, text = run('--level-playtest', '91000', *goals, '--ticks', '72000', '--json', wait=1800)
        last = play[-1] if play else {}
        stops = [l for l in play if 'stuck' in l]
        if code != 0 or last.get('ended') != 'all goals reached' or last.get('reached') != len(goals) // 4 or last.get('deaths') != 0 or stops:
            return f'the bot along the paths: exit {code}: {stops} {text[-1500:]}'
        # The pictures: the grid from above (each plot's point on it) and the village from the south, above.
        code, shot, text = run('--level-shot', '91000', 'grid', '-140', '-60', '60', '130', made[3], '--json')
        line = shot[-1] if shot else {}
        dots = {q['id']: q.get('px') for q in line.get('pieces', [])}
        if code != 0 or line.get('kind') != 'grid' or any(not dots.get(p['id']) for p in plots):
            return f'the grid picture: exit {code}: {text[-800:]}'
        with open(made[3], 'rb') as f:
            problem = png_problem(f.read(), line.get('width'), line.get('height'))
        if problem:
            return f'the grid picture: {problem}'
        code, _, text = run('--level-shot', '91000', '-6', '40', '75', '-6', '-8', '0', made[4])
        if code != 0 or not os.path.exists(made[4]):
            return f'the picture of the village: exit {code}: {text[-800:]}'
        with open(made[4], 'rb') as f:
            problem = png_problem(f.read())
        return f'the picture of the village: {problem}' if problem else None
    finally:
        keep = os.environ.get('NEOPETS_SCEN_KEEP_PICTURES')
        for f in made:
            if os.path.exists(f) and not (keep and f.endswith('.png')):
                os.remove(f)
        if os.path.exists(os.path.join(folder, '91000.land')):
            os.remove(os.path.join(folder, '91000.land'))
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))
        stuck = os.path.join(folder, 'playtest')
        if os.path.isdir(stuck):
            for f in os.listdir(stuck):
                if f.startswith('91000-stuck-'):
                    os.remove(os.path.join(stuck, f))
            if not os.listdir(stuck):
                os.rmdir(stuck)


PY_DRIVERS['layout'] = laying_out_a_place
SCENARIOS.append(("laying out a place (roadmap part 83): a village laid out in a fresh world in one layout: the ground from a description (a valley "
                  "north to south with a river in it, hills east, a low hill northwest, a deep lake southwest), a sketch of two streets with a hall of Market "
                  "Town's kit and plots along them, paths between plots, from the hall over the river and round the lake, trees and lamps scattered by rules; "
                  "every plot reached (part 74), the bot along every path from end to end (part 75), the grid picture and one from above; a dry run, the same seed "
                  "again, a layout with a step that can't go in and a word a description doesn't take, each writing nothing",
                  "this build's own tool for AIs (docs/EDITOR-ROADMAP.md part 83, docs/LEVEL-AI.md Laying out a place; not in the original game)",
                  0, 91000, ['--py', 'layout'], {'NEOPETS_LEVELS_DIR': os.path.abspath(LAYOUT)}, None))
SCENARIOS.append(("laying out a place (roadmap part 83) in the editor: the script's layout puts a path and lamps beside it into the open world "
                  "(each step's answer and the summary printed, the file written); a step it doesn't take and a line that isn't JSON refused",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 83; not in the original game)", 0, 91001, ['--level-script', 'layout'],
                  {'NEOPETS_LEVELS_DIR': os.path.abspath(LAYOUT)},
                  lambda out: (has(r'script: layout \{"ends":\[\[0\.0,0\.0,0\.0\],\[30\.0,0\.0,20\.0\]\],"id":\d+,"ids":\[\d+\],"kind":"path",[^\n]*"ok":true')(out)
                               or has(r'script: layout \{"apart":6\.0,[^\n]*"kind":"scatter","ok":true,"placed":3,')(out)
                               or has(r'script: layout \{[^\n]*"errors":0,[^\n]*"ok":true,[^\n]*"world":91001,"written":true\}')(out)
                               or has(r'script: layout \{"error":"[^\n]*dig[^\n]*"fix":"[^\n]*"step":0\}')(out)
                               or has(r'script: layout \{"error":"the layout isn\'t JSON[^\n]*"fix"')(out))))


# Part 89 (things that come and go): a hidden model, item, character and effect copied by events. Coming into the
# world turns mode 2 on (its score the value gone). Jump drops a copy of model 3 from 12 up (5 seconds, falling at 6 a
# second at most), brings a copy of character 5 that chases the hero (20 seconds) and a copy of item 4 that runs from
# him; when the model's copy goes, its gone event scores and puts a copy of effect 6 where it went (4 seconds). Square, while fewer than 4 copies of
# 3 stand, spawns one bouncing at the hero and one following points 7 and 8. The attack takes the item's copies away
# and wins the mode; the end screen's retry takes every copy away.
TEST_LEVELS['spawns'] = {91000: 'name "Falling things"\nground grass\nstart at 0 0 0\n'
                                'mode 2 camera fixed controls none score gone at 0 6 -14 turn 0 12 0\n'
                                'add 3 model 909 14 at 0 -50 0 hide\n'
                                'add 4 item 50 at 0 -50 0 hide\n'
                                'add 5 character 1026 3 at 0 -50 0 hide\n'
                                'effect 6 113 off at 0 -50 0\n'
                                'point 7 at -6 0 12\npoint 8 at 6 0 12\n'
                                'event 1 enter do set gone 0; counter gone "Gone" score; mode 2 on\n'
                                'event 10 button jump mode 2 do spawn 3 at -5 12 10 for 5 fall speed 6; spawn 5 at 12 0 20 for 20 chase speed 3; spawn 4 at 3 0 5 flee speed 4\n'
                                'event 11 gone 3 do add gone 1; spawn 6 at 3 for 4\n'
                                'event 12 button talk mode 2 if spawned 3 < 4 do spawn 3 at hero for 5 bounce; spawn 3 at 7 follow 7 8 speed 2\n'
                                'event 13 button attack mode 2 do despawn 4; mode 2 win'}
EDITOR_SCRIPTS['spawns'] = """world open 91000
wait 4
play
wait 3
test panel off
log STEP start
spawned
mode
pad JUMP
wait 0.5
log STEP falling
spawned
shot private/shots/p89_falling.png
wait 1.7
log STEP landed
spawned
characters
shot private/shots/p89_landed.png
wait 1.5
log STEP gone
spawned
score
wait 3
log STEP later
spawned
hero
pad TALK
wait 0.4
log STEP more
spawned
shot private/shots/p89_more.png
pad ATTACK
wait 1.5
log STEP won
spawned
end
pad CIRCLE
wait 1
log STEP retry
spawned
end
mode
score
"""

SPAWN_RE = re.compile(r'(\d+) of (\d+) at (-?[\d.]+) (-?[\d.]+) (-?[\d.]+) (for good|[\d.]+s left)(?: (fall|bounce|follow|chase|flee)( landed)?)?(?: in (\d+))?')


def spawned_things(step):
    """The copies a script's `spawned` printed in a step: (id, source, [x, y, z], left, mover, landed), or None when
    it printed none."""
    m = re.search(r'script: (spawned none|spawned (\d+): (.*))', step)
    if not m:
        return None
    if m.group(1) == 'spawned none':
        return []
    out = []
    for part in m.group(3).split('; '):
        s = SPAWN_RE.fullmatch(part.strip())
        if not s:
            return None
        out.append({'id': int(s.group(1)), 'source': int(s.group(2)), 'at': [float(s.group(k)) for k in (3, 4, 5)], 'left': s.group(6),
                    'mover': s.group(7), 'landed': bool(s.group(8))})
    return out


def things_come_and_go(out):
    """Part 89: copies spawned by an event (a falling model, a chasing character, a running item), the model's landing
    and its going after its lifetime (its gone event scoring and putting an effect where it went, that effect gone
    after its second), a bouncer and a follower, the attack's despawn, and the retry taking every copy away."""
    steps = end_steps(out)
    names = ['start', 'falling', 'landed', 'gone', 'later', 'more', 'won', 'retry']
    if not set(names) <= set(steps):
        return f'the steps printed: {sorted(steps)}'
    s = {k: spawned_things(steps[k]) for k in names}
    if any(v is None for v in s.values()):
        return f'a spawned line is missing or unread: {[k for k, v in s.items() if v is None]} {re.findall(r"script: spawned.*", out)[:4]}'
    if s['start'] != [] or not re.search(r'script: mode 2 on', steps['start']):
        return f'things before the jump, or the mode off: {s["start"]}'
    of = lambda k, src: [t for t in s[k] if t['source'] == src]
    fall, chase, flee = of('falling', 3), of('falling', 5), of('falling', 4)
    if len(fall) != 1 or len(chase) != 1 or len(flee) != 1 or len(s['falling']) != 3:
        return f'the jump didn\'t spawn one of each: {s["falling"]}'
    f = fall[0]
    if f['id'] < 3000000000 or f['mover'] != 'fall' or f['landed'] or not (0.5 < f['at'][1] < 11) or abs(f['at'][0] + 5) > 0.01 or abs(f['at'][2] - 10) > 0.01:
        return f'the model\'s copy isn\'t falling from 12 at -5 10: {f}'
    lf = of('landed', 3)
    if len(lf) != 1 or not lf[0]['landed'] or abs(lf[0]['at'][1]) > 0.05:
        return f'the model\'s copy didn\'t land on the ground: {lf}'
    ch0, ch1 = chase[0], of('landed', 5)
    d = lambda t: math.hypot(t['at'][0], t['at'][2])
    # (At 3 a second for the time between: the seconds it has left say how long that was.)
    went = lambda a, b: 3 * (float(a['left'][:-6]) - float(b['left'][:-6]))
    if ch0['mover'] != 'chase' or len(ch1) != 1 or abs((d(ch0) - d(ch1[0])) - went(ch0, ch1[0])) > 0.5:
        return f'the character\'s copy didn\'t chase the hero at 3 a second: {ch0} then {ch1}'
    # The character itself, brought in and put where its copy is.
    near = [c for c in re.findall(r'script: character ".*?" at (-?[\d.]+) (-?[\d.]+) (-?[\d.]+) \(added\)', steps['landed'])
            if math.dist([float(c[0]), float(c[2])], [ch1[0]['at'][0], ch1[0]['at'][2]]) < 1.5]
    if not near:
        return f'no added character where the chasing copy is: {re.findall(r"script: character.*", steps["landed"])} {ch1}'
    fl = of('landed', 4)
    if flee[0]['mover'] != 'flee' or len(fl) != 1 or not (11.5 < d(fl[0]) < 12.5):
        return f'the item\'s copy didn\'t run from the hero until 12 off: {flee} then {fl}'
    if of('gone', 3):
        return f'the model\'s copy didn\'t go after its 5 seconds: {s["gone"]}'
    puff = of('gone', 6)
    if len(puff) != 1 or math.dist(puff[0]['at'], [-5, 0, 10]) > 0.05 or not puff[0]['left'].endswith('s left'):
        return f'the gone event put no effect where the copy went: {s["gone"]}'
    if not re.search(rf'GONE copy {f["id"]} of 3 on tick', out) or not re.search(r'script: score Gone 1 ', steps['gone']):
        return f'no GONE trace, or the gone event didn\'t score: {re.findall(r"script: score.*", steps["gone"])}'
    if of('later', 6) or len(of('later', 5)) != 1 or len(of('later', 4)) != 1:
        return f'the effect\'s copy didn\'t go after its second, or the others went: {s["later"]}'
    more = of('more', 3)
    bounce = [t for t in more if t['mover'] == 'bounce']
    follow = [t for t in more if t['mover'] == 'follow']
    # (At the hero's feet as he stood: the chaser may have pushed him from where he started.)
    h = re.findall(r'script: hero at (-?[\d.]+) (-?[\d.]+) (-?[\d.]+)', steps['later'])
    if not h or len(bounce) != 1 or not (0 <= bounce[0]['at'][1] <= 2.1) or math.dist([bounce[0]['at'][0], bounce[0]['at'][2]], [float(h[-1][0]), float(h[-1][2])]) > 2.0:
        return f'no copy bouncing at the hero: {more} {h}'
    # The follower came with the bouncer: the bouncer's seconds left say how long it has gone at 2 a second.
    gone_by = 5 - float(bounce[0]['left'][:-6])
    if len(follow) != 1 or abs(follow[0]['at'][0] - (-6 + 2 * gone_by)) > 0.3 or abs(follow[0]['at'][2] - 12) > 0.05:
        return f'no copy following from point 7 toward 8 at 2 a second: {more}'
    if of('won', 4) or not of('won', 3) or not re.search(r'script: end mode 2 won', steps['won']):
        return f'the attack didn\'t take the item\'s copies away and win: {s["won"]} {re.findall(r"script: end.*", steps["won"])}'
    if s['retry'] != [] or not re.search(r'script: end none', steps['retry']) or not re.search(r'script: mode 2 on', steps['retry']):
        return f'the retry didn\'t take every copy away: {s["retry"]} {re.findall(r"script: (?:end|mode).*", steps["retry"])}'
    if not re.search(r'script: score Gone 0 ', steps['retry']):
        return f'the retry didn\'t run the mode\'s event again: {re.findall(r"script: score.*", steps["retry"])}'
    if not all(os.path.exists(os.path.join('private', 'shots', f)) for f in ('p89_falling.png', 'p89_landed.png', 'p89_more.png')):
        return 'no pictures of the things spawned'
    return None


SCENARIOS.append(("things that come and go: copies spawned by an event (a falling model landing and going after its lifetime, its "
                  "gone event scoring and putting an effect where it went, a character chasing the hero, an item running from "
                  "him, a bouncer and a follower), a despawn, and every copy taken away by the end screen's retry (the level "
                  "editor's roadmap part 89)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 89: minigames anyone can make; the game's "
                  "minigames are fixed code, nothing here is the game's)",
                  0, 91000, ['--level-script', 'spawns'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'spawns'), 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1'},
                  things_come_and_go))


# Part 90 (hits and touches): a frame in front of the hero (model 909 14) and a hidden one to copy. The hero is
# given a weapon (item 100, as the minigames scenario's `--give 100`: without one the game takes no attack). Three
# of his attacks hit the frame: each runs `hit 20` (a blow counted on the HUD) and the third `hit 20 times 3`, which
# hides it and drops two copies of model 30, one onto the hero's head (`touch hero 30` catches it: it scores, through
# part 88's counter, and goes) and one beside him (it lands, and its going after its time ends the game won). The end
# screen's retry forgets the hits.
TEST_LEVELS['hits'] = {91000: 'name "Hits and touches"\nground grass\nstart at 0 0 0\n'
                              'mode 2 camera fixed score caught at 0 6 -14 turn 0 12 0\n'
                              'add 20 model 909 14 at 0 0 3\n'
                              'add 30 model 909 14 at 0 -50 0 hide\n'
                              'event 1 enter do set caught 0; set blows 0; set missed 0; counter caught "Caught" score; counter blows "Blows"; mode 2 on\n'
                              'event 21 hit 20 times 3 do hide 20; spawn 30 at 0 12 0 for 8 fall speed 6; spawn 30 at 6 12 0 for 6 fall speed 6\n'
                              'event 22 hit 20 do add blows 1\n'
                              'event 32 touch hero 30 do add caught 1; despawn 30\n'
                              'event 33 gone 30 if hits 20 >= 3 do add missed 1; mode 2 win'}
EDITOR_SCRIPTS['hits'] = """world open 91000
wait 4
play
wait 3
test panel off
give 100
wait 0.5
log STEP start
hits
score
pad ATTACK 0.1
wait 1.5
log STEP one
hits
test watch
shot private/shots/p90_hit.png
pad ATTACK 0.1
wait 1.5
log STEP two
hits
test watch
pad ATTACK 0.1
log STEP three
hits
spawned
shot private/shots/p90_falling.png
wait 1.9
log STEP caught
hits
spawned
score
test watch
shot private/shots/p90_caught.png
wait 3
log STEP missed
spawned
score
end
pad CIRCLE
wait 1
log STEP retry
hits
spawned
score
end
"""

HITS_RE = re.compile(r'script: hits (.*?) \| touching (.*)')


def hits_seen(step):
    """The `hits` line's counts ({piece: n}) and its touching words, or None."""
    m = HITS_RE.search(step)
    if not m:
        return None
    counts = {} if m.group(1) == 'none' else {int(k): int(v) for k, v in (w.split('=') for w in m.group(1).split())}
    return counts, m.group(2).strip()


def hits_and_touches(out):
    """Part 90: three attacks on the frame, each a blow counted (`hit 20`) and the third running `hit 20 times 3`
    (not before it); its two falling copies, the one that touches the hero caught (scoring through the counter, and
    the despawn taking that copy, not the other), the other gone after its time (its gone event's `hits 20 >= 3`
    holding, which wins); the retry forgetting the hits."""
    steps = end_steps(out)
    names = ['start', 'one', 'two', 'three', 'caught', 'missed', 'retry']
    if not set(names) <= set(steps):
        return f'the steps printed: {sorted(steps)}'
    h = {k: hits_seen(steps[k]) for k in ['start', 'one', 'two', 'three', 'caught', 'retry']}
    if any(v is None for v in h.values()):
        return f'a hits line is missing: {[k for k, v in h.items() if v is None]} {re.findall(r"script: hits.*", out)[:4]}'
    if h['start'][0] != {} or h['one'][0] != {20: 1} or h['two'][0] != {20: 2} or h['three'][0] != {20: 3}:
        return f'the attacks weren\'t each one hit on 20: {[(k, h[k][0]) for k in ["start", "one", "two", "three"]]}'
    hit_lines = re.findall(r'HIT piece 20: (\d+) on tick (\d+)', out)
    if [int(n) for n, _ in hit_lines] != [1, 2, 3]:
        return f'the HIT traces: {hit_lines}'
    # The counted blows on the HUD's second counter, and the times event only on the third.
    ran = lambda e: [int(t) for t in re.findall(rf'EVENT {e} of 91000 ran on tick (\d+)', out)]
    if len(ran(22)) != 3 or len(ran(21)) != 1 or ran(21)[0] < int(hit_lines[2][1]):
        return f'event 22 ran {ran(22)}, event 21 ran {ran(21)} (once, after hit 3 on tick {hit_lines[2][1]})'
    if not re.search(r'Blows.*\b2\b', steps['two']):
        return f'the Blows counter after two: {re.findall(r"script: watch.*", steps["two"])}'
    falling = spawned_things(steps['three'])
    if falling is None or len([t for t in falling if t['source'] == 30 and t['mover'] == 'fall']) != 2:
        return f'the third hit didn\'t drop two copies: {falling}'
    touch = re.findall(r'TOUCH event 32: hero with (\d+) on tick (\d+)', out)
    over_head = [t for t in falling if abs(t['at'][0]) < 0.01]
    if len(touch) != 1 or not over_head or int(touch[0][0]) != over_head[0]['id']:
        return f'the copy over his head didn\'t touch him once: {touch} {falling}'
    left = spawned_things(steps['caught'])
    if left is None or len(left) != 1 or abs(left[0]['at'][0] - 6) > 0.01:
        return f'the caught copy wasn\'t taken away, or the other was: {left}'
    if not re.search(r'script: score Caught 1 ', steps['caught']):
        return f'the catch didn\'t score: {re.findall(r"script: score.*", steps["caught"])}'
    if spawned_things(steps['missed']) != [] or not re.search(r'script: end mode 2 won', steps['missed']):
        return f'the other copy didn\'t go and win: {re.findall(r"script: (?:spawned|end).*", steps["missed"])}'
    if h['retry'] != ({}, 'none') or not re.search(r'script: score Caught 0 ', steps['retry']):
        return f'the retry didn\'t forget the hits: {h["retry"]} {re.findall(r"script: score.*", steps["retry"])}'
    if not all(os.path.exists(os.path.join('private', 'shots', f)) for f in ('p90_hit.png', 'p90_falling.png', 'p90_caught.png')):
        return 'no pictures of the hits and the catch'
    return None


SCENARIOS.append(("hits and touches: three of the hero's attacks on a target each counted, the third running its "
                  "hit 20 times 3 event; a falling copy that touches the hero caught and scored through part 88's "
                  "counter, the other landing and going; the retry forgetting the hits (the level editor's roadmap "
                  "part 90)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 90: minigames anyone can make; the game's "
                  "minigames are fixed code, nothing here is the game's)",
                  0, 91000, ['--level-script', 'hits'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'hits'), 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1'},
                  hits_and_touches))


# Part 85: changes to look at first. A field with two boxes, an entry point and Hector; a proposal of six changes made
# on the command line (a character Lucy added, a talk event on her, the east box moved, the point deleted, the north
# box made bigger, a lamp added), nothing written into the level; then the editor open on it, the proposal shown over
# the world (a picture), the panel's Reject clicked for the deletion, the talk and the move accepted (Lucy taken along:
# the talk needs her), the file then holding exactly those, the rest rejected (the proposal's file taken away), and one
# Undo taking the accepted changes all back out; a proposal made by the script while the editor is open, shown at once.
PROPOSAL = os.path.join(LEVELS, 'proposal')
PROPOSAL_LEVEL = ('name "Look first"\nground grass\nstart at 0 0 -10 turn 0 0 0\n'
                  'solid 1 box at 0 0 10 size 2 2 2\nsolid 2 box at 10 0 0 size 2 2 2\npoint 3 at -8 0 0\n'
                  'add 4 character 914 0 at -4 0 8 turn 180 0 0\nname 4 "Hector"\n')
TEST_LEVELS['proposal'] = {91000: PROPOSAL_LEVEL}
PROPOSAL_OPS = [
    {'op': 'add', 'kind': 'character', 'id': 10, 'character': [914, 0], 'at': [4, 0, 6], 'turn': [180, 0, 0], 'name': 'Lucy'},
    {'op': 'add_event', 'trigger': 'talk 10', 'once': True, 'do': 'say "Lucy" "Have a look first."'},
    {'op': 'move', 'id': 2, 'to': [14, 0, 4]},
    {'op': 'delete', 'id': 3},
    {'op': 'set', 'id': 1, 'field': 'size', 'value': [3, 3, 3]},
    {'op': 'add', 'line': 'lamp _ at -4 3 -4'},
]
EDITOR_SCRIPTS['proposal'] = '''world open 91000
wait 3
proposal shown
history
view all
wait 2
shot private/shots/p85_proposal.png
proposal click reject 4
wait 1
proposal shown
proposal accept 2 3
wait 1
log check the file now
wait 2
proposal shown
shot private/shots/p85_accepted.png
proposal reject all
wait 1
proposal shown
undo
wait 1
history
propose {"op": "add", "line": "point _ at 2 0 -4", "about": "A point by the start"}
wait 1
proposal shown
shot private/shots/p85_script.png
proposal clear
wait 1
proposal shown
'''


def changes_to_look_at_first(env):
    """Part 85: the proposal made with --level-op --propose (six changes, the talk needing Lucy; nothing written),
    read back with --level-proposal, a change it hasn't refused; then the editor (EDITOR_SCRIPTS['proposal']): shown
    over the world, the deletion rejected by the panel's own button, the talk and the move accepted with Lucy taken
    along, the level file then (read while the editor waits) holding exactly them, the rest rejected and the proposal's
    file gone, one Undo taking them all back; a proposal made by the script shown at once, then cleared. Its files are
    taken away after (the pictures kept in private/shots)."""
    import json
    import threading
    folder = env['NEOPETS_LEVELS_DIR']
    level = os.path.join(folder, '91000.txt')
    proposal = os.path.join(folder, '91000.proposal.json')
    made = [os.path.join(folder, f) for f in ('proposal-ops.json', 'proposal-script.txt')]

    def run(*args):
        r = subprocess.run([exe] + list(args), env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
        lines = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
        return r.returncode, lines, r.stdout + r.stderr

    def text_of():
        with open(level, encoding='utf-8') as f:
            return f.read()

    def said(out, word):
        return [json.loads(m) for m in re.findall(r'^script: ' + word + r' (\{.*\})\s*$', out, re.M)]

    try:
        before = text_of()
        with open(made[0], 'w', encoding='utf-8', newline='\n') as f:
            json.dump(PROPOSAL_OPS, f)
        code, lines, text = run('--level-op', '91000', made[0], '--propose', '--about', 'A friend for Hector')
        summary = lines[-1] if lines else {}
        if code != 0 or len(lines) != 7 or summary.get('proposed') is not True or summary.get('written') is not False or summary.get('changes') != 6 or summary.get('replaced') != 0 or 'shown' not in summary:
            return f'--level-op --propose: exit {code}: {text[-1500:]}'
        if [l.get('change') for l in lines[:6]] != [1, 2, 3, 4, 5, 6] or any(l.get('written') is not False for l in lines[:6]):
            return f'the changes of the proposal: {lines[:6]}'
        lucy, talk, move, gone, size, lamp = lines[:6]
        if lucy.get('adds') != [10] or talk.get('needs') != [{'change': 1, 'why': 'it names piece 10, which change 1 adds'}] or move.get('changes') != [2] or gone.get('removes') != [3] or size.get('changes') != [1] or len(lamp.get('adds', [])) != 1:
            return f'what each change does: {lines[:6]}'
        if any(l.get('needs') for l in (lucy, move, gone, size, lamp)) or 'Lucy' not in lucy.get('what', '') or 'move box 2 to 14 0 4' != move.get('what'):
            return f'the changes\' needs and words: {lines[:6]}'
        if text_of() != before:
            return 'the proposal wrote into the level'
        if not os.path.exists(proposal):
            return f'no proposal file at {proposal}'
        code, lines, text = run('--level-proposal', '91000')
        head = lines[0] if lines else {}
        if code != 0 or head.get('changes') != 6 or head.get('by') != 'cli' or head.get('about') != 'A friend for Hector' or len(lines) != 7 or lines[1].get('ops') != [{'op': 'add', 'line': 'add 10 character 914 0 at 4 0 6 turn 180 0 0\nname 10 "Lucy"'}]:
            return f'--level-proposal read: exit {code}: {text[-1500:]}'
        code, lines, text = run('--level-proposal', '91000', 'accept', '9')
        if code != 1 or 'no change 9' not in (lines[0].get('error', '') if lines else '') or text_of() != before:
            return f'--level-proposal accept of a change it hasn\'t: exit {code}: {text[-600:]}'
        # The editor: the file read when its script says so, while it waits.
        with open(made[1], 'w', encoding='utf-8', newline='\n') as f:
            f.write(EDITOR_SCRIPTS['proposal'])
        p = subprocess.Popen([exe, '--level-script', made[1]], env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace')
        timer = threading.Timer(400, p.kill)
        timer.start()
        out, mid = [], None
        try:
            for line in p.stdout:
                out.append(line)
                if 'script: check the file now' in line:
                    mid = text_of()
            p.wait(timeout=60)
        finally:
            timer.cancel()
        out = ''.join(out)
        if 'panicked' in out:
            return 'the game panicked: ' + out[out.index('panicked'):][:300]
        shown = said(out, 'proposal')
        views = [s for s in shown if 'shown' in s]
        if len(views) != 6:
            return f'proposal shown {len(views)} times: {out[-2500:]}'
        first, after_reject, after_accept, emptied, scripted, cleared = views
        if first.get('shown') is not True or first.get('changes') != 6 or first.get('new') != [10, 11, 12] or first.get('changed') != [1, 2] or first.get('moved') != [2] or first.get('removed') != [3] or first.get('cant'):
            return f'the proposal over the world: {first}'
        clicked = said(out, 'proposal click')
        if not clicked or clicked[0].get('rejected') != [4] or clicked[0].get('left') != 5 or after_reject.get('changes') != 5 or after_reject.get('removed') != []:
            return f'the panel\'s Reject of change 4: {clicked} {after_reject}'
        accepted = [s for s in shown if 'accepted' in s]
        if not accepted or accepted[0].get('accepted') != [2, 3] or accepted[0].get('with') != [1] or accepted[0].get('written') is not True or accepted[0].get('left') != 2:
            return f'accept 2 3: {accepted} {out[-1500:]}'
        if after_accept.get('changes') != 2 or after_accept.get('new') != [12] or after_accept.get('changed') != [1]:
            return f'the proposal after the accept: {after_accept}'
        # Exactly the accepted changes in the file: Lucy and her talk, the box moved; the point, the other box's size
        # and no lamp as they were.
        if mid is None:
            return f'the script never said to check the file: {out[-1500:]}'
        want_in = ['add 10 character 914 0 at 4 0 6 turn 180 0 0', 'name 10 "Lucy"', 'event 11 talk 10 once do say "Lucy" "Have a look first."', 'solid 2 box at 14 0 4 size 2 2 2', 'point 3 at -8 0 0', 'solid 1 box at 0 0 10 size 2 2 2']
        if any(w not in mid for w in want_in) or 'lamp ' in mid or 'at 10 0 0' in mid:
            return f'the file after accept 2 3: {mid}'
        rejected = [s for s in shown if 'rejected' in s]
        if len(rejected) != 1 or rejected[0].get('rejected') != [5, 6] or rejected[0].get('left') != 0 or rejected[0].get('proposal') is not None or emptied.get('shown') is not False or emptied.get('changes') != 0:
            return f'reject all: {rejected} {emptied}'
        # One undo took the accepted changes back out.
        history = re.findall(r'^script: history undo (\d+) redo (\d+) \| pieces ([\d ]*)$', out, re.M)
        if len(history) != 2 or history[0][2].split() != ['1', '2', '3', '4'] or history[1][2].split() != ['1', '2', '3', '4'] or history[1][1] != '1':
            return f'the history before and after the undo: {history}'
        end = text_of()
        if 'Lucy' in end or 'event ' in end or 'solid 2 box at 10 0 0 size 2 2 2' not in end or 'point 3 at -8 0 0' not in end or 'lamp ' in end or 'point 13' in end:
            return f'the file after the undo: {end}'
        # A proposal made by the script, shown at once; cleared.
        proposed = said(out, 'propose')
        if not proposed or proposed[-1].get('proposed') is not True or proposed[-1].get('changes') != 1 or scripted.get('shown') is not True or scripted.get('new') != [5]:
            return f'the script\'s proposal: {proposed} {scripted}'
        if cleared.get('shown') is not False or os.path.exists(proposal):
            return f'proposal clear: {cleared}'
        for f in ('p85_proposal.png', 'p85_accepted.png', 'p85_script.png'):
            path = os.path.join('private', 'shots', f)
            if not os.path.exists(path):
                return f'no picture {path}'
            with open(path, 'rb') as g:
                problem = png_problem(g.read())
            if problem:
                return f'{f}: {problem}'
        return None
    finally:
        for f in made + [proposal]:
            if os.path.exists(f):
                os.remove(f)
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['proposal'] = changes_to_look_at_first
SCENARIOS.append(("changes to look at first in the editor (roadmap part 85): a proposal of six changes made with --level-op --propose and read back, nothing "
                  "written; the editor shows it over the world (new, changed, moved and removed pieces), the panel's Reject clicked for the deletion, the talk "
                  "and the move accepted with the character the talk needs, the level file then holding exactly those, the rest rejected and the proposal's "
                  "file gone, one Undo taking them all back; a script's proposal shown at once and cleared",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 85, docs/LEVEL-AI.md Changes to look at first; not in the original game)",
                  0, 91000, ['--py', 'proposal'], {'NEOPETS_LEVELS_DIR': os.path.abspath(PROPOSAL)}, None))



# Part 126 (dressed like the game): a village laid out by part 83 in a fresh world (gentle ground, two streets crossing
# with a hall of Market Town's kit and plots along them, two paths) and nothing else; the looks check finds it bare.
# Meridell Village's style measured from the disc (and the second time read back from the file kept beside the
# levels); a dry dressing writes nothing; the village dressed like Meridell Village; the looks check after: fewer
# findings, fewer bare patches, nothing floating or sunken, nothing inside each other. The pictures (the findings marked
# on the grid before and after, the dressed village from above and in 3D, and Meridell Village itself) are taken to be
# looked at. In the editor, a script's looks and a dressing it can't read.
DRESS = os.path.join(LEVELS, 'dress')
TEST_LEVELS['dress'] = {91000: 'name "Dressed"\nground grass\nstart at -6 0 -24 turn 0 0 0',
                        91001: 'name "Dress editor"\nground grass\nstart at 0 0 -10 turn 0 0 0\nsolid 1 box at 6 0 6 size 2 2 2\nsolid 2 box at 7 0 6 size 2 2 2'}
EDITOR_SCRIPTS['dress'] = '''world open 91001
wait 3
looks
dress like 1023 colour 3
'''
DRESS_LIKE = 1023
DRESS_STEPS = [
    {'step': 'ground', 'describe': 'hill northeast low', 'cell': 4},
    {'step': 'sketch', 'at': [-6, 0], 'cell': 4, 'street': {'look': 'cobbles', 'width': 4},
     'grid': ['............|............'] * 5 + ['------------+------------'] + ['............|............'] * 5,
     'rooms': [{'rect': [2, 6, 18, 18]}], 'kit': LAYOUT_KIT, 'roof': True,
     'plots': {'size': [20, 16], 'gap': 2, 'every': 23}},
    {'step': 'path', 'from': 'Plot 2', 'to': 'Plot 4', 'via': [[-26, 24]], 'look': 'dirt', 'width': 2},
    {'step': 'path', 'from': 'Room 1', 'to': [40, 30], 'look': 'gravel', 'width': 2.5},
]


def dressed_like_the_game(env):
    """Part 126: the village laid out (DRESS_STEPS), looked at, dressed like Meridell Village and looked at again; the
    pictures taken. Its files are taken away after (the pictures kept with NEOPETS_SCEN_KEEP_PICTURES)."""
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    level = os.path.join(folder, '91000.txt')
    made = [os.path.join(folder, f) for f in ('dress-layout.json', 'dress-looks-before.png', 'dress-looks-after.png', 'dress-grid.png', 'dress-view.png', 'dress-meridell.png', 'dress-style.png', 'dress-street.png')]
    styles = os.path.join(folder, 'styles')

    def run(*args, wait=900):
        r = subprocess.run([exe] + list(args), env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        lines = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
        return r.returncode, lines, r.stdout + r.stderr

    def read(f):
        with open(f, encoding='utf-8') as h:
            return h.read()

    def picture(f, width=None, height=None):
        if not os.path.exists(f):
            return f'no {f}'
        with open(f, 'rb') as h:
            return png_problem(h.read(), width, height)

    try:
        with open(made[0], 'w', encoding='utf-8', newline='\n') as h:
            json.dump({'steps': DRESS_STEPS, 'reach': False}, h)
        code, lines, text = run('--level-layout', '91000', made[0])
        if code != 0 or len(lines) != len(DRESS_STEPS) + 1 or not all(l.get('ok') for l in lines):
            return f'the layout: exit {code}: {text[-2000:]}'
        # The style: kinds of things with their numbers; kept beside the levels and read back the second time.
        code, style, text = run('--level-style', str(DRESS_LIKE), '--json')
        head, done = (style[0], style[-1]) if style else ({}, {})
        kinds = [l for l in style if 'thing' in l]
        classes = [l for l in style if 'class' in l and 'thing' not in l]
        if code != 0 or done.get('ok') is not True or done.get('kept') is not False or head.get('style') != DRESS_LIKE or head.get('area', 0) <= 0 or len(kinds) < 3 or len(head.get('thickest') or []) != 3:
            return f'--level-style: exit {code}: {text[-2000:]}'
        if not os.path.exists(os.path.join(styles, f'{DRESS_LIKE}.txt')):
            return f'the style wasn\'t kept beside the levels: {done}'
        for k in kinds:
            if k.get('count', 0) < 2 or k.get('per_1000', 0) <= 0 or not isinstance(k.get('apart'), dict) or set(k.get('stands', {})) != {'path', 'wall', 'water', 'open'} or not k['thing'].get('kind'):
                return f'a kind of the style: {k}'
            if abs(sum(k['stands'].values()) - 1) > 0.02:
                return f'a kind\'s shares don\'t add up: {k}'
        if not any(c.get('class') in ('tree', 'plant') for c in classes):
            return f'the style has no trees or plants: {classes}'
        # Its buildings (the ground its walls close in), what stands round them and its fences in runs.
        built = next((l['buildings'] for l in style if 'buildings' in l), None)
        grouped = next((l['groups'] for l in style if 'groups' in l), None)
        fenced = next((l['fences'] for l in style if 'fences' in l), None)
        if not built or built.get('count', 0) < 3 or len(built.get('size', [])) != 2 or not 3 <= built['size'][1] <= built['size'][0] <= 40:
            return f'the style\'s buildings: {built}'
        if not grouped or grouped.get('buildings') != built['count'] or not all(k in grouped for k in ('door', 'corner', 'wall', 'size', 'single', 'same', 'gap', 'kinds')):
            return f'the style\'s groups round its buildings: {grouped}'
        if not fenced or not all(k in fenced for k in ('runs', 'pieces', 'step', 'alone', 'house', 'path')) or any(k.get('long') not in ('x', 'z') for k in kinds):
            return f'the style\'s fences: {fenced} {kinds}'
        # Its picture from above: its buildings, doors, fence runs and things marked.
        code, pic, text = run('--level-style', str(DRESS_LIKE), '--picture', made[6], '--json')
        p = pic[-1] if pic else {}
        problem = picture(made[6])
        if code != 0 or p.get('ok') is not True or not p.get('grid') or problem or [l for l in pic if 'thing' in l] != kinds:
            return f'the style\'s picture: exit {code}: {problem} {text[-1500:]}'
        code, again, text = run('--level-style', str(DRESS_LIKE), '--json')
        if code != 0 or not again or again[-1].get('kept') is not True or [l for l in again if 'thing' in l] != kinds:
            return f'--level-style the second time: exit {code}: {text[-800:]}'
        # The looks before: bare (judged by the style).
        code, before, text = run('--level-looks', '91000', 'like', str(DRESS_LIKE), '--picture', made[1], '--json')
        b = before[-1] if before else {}
        if code != 0 or b.get('ok') is not True or b.get('counts', {}).get('bare', 0) < 1 or b.get('bare_area', 0) <= 0 or not b.get('grid'):
            return f'the looks before: exit {code}: {text[-2000:]}'
        for f in before[:-1]:
            if not f.get('finding') or not f.get('fix') or len(f.get('at', [])) != 3:
                return f'a finding: {f}'
        problem = picture(made[1])
        if problem:
            return f'the looks picture before: {problem}'
        # A dry dressing writes nothing; without houses it leaves the plots empty.
        laid = read(level)
        code, dry, text = run('--level-dress', '91000', 'like', str(DRESS_LIKE), '--seed', '5', '--dry', '--json')
        d = dry[-1] if dry else {}
        if code != 0 or d.get('ok') is not True or d.get('dry') is not True or d.get('written') is not False or d.get('dressed', 0) < 1 or read(level) != laid:
            return f'the dry dressing: exit {code}: {[l for l in dry if not str(l.get("error", "")).startswith("not tried")][-6:]}'
        code, bare, text = run('--level-dress', '91000', 'like', str(DRESS_LIKE), '--seed', '5', '--dry', '--no-houses', '--json')
        if code != 0 or not bare or bare[-1].get('houses') != 0 or any('house' in l for l in bare) or read(level) != laid:
            return f'the dry dressing without houses: exit {code}: {text[-2000:]}'
        # The dressing.
        code, dressed, text = run('--level-dress', '91000', 'like', str(DRESS_LIKE), '--seed', '5', '--json')
        s = dressed[-1] if dressed else {}
        orders = [l for l in dressed if 'order' in l and 'placed' in l]
        if code != 0 or s.get('ok') is not True or s.get('written') is not True or s.get('errors') != 0 or s.get('dressed', 0) < 20 or s.get('like') != DRESS_LIKE:
            return f'the dressing: exit {code}: {text[-2500:]}'
        if not orders or sum(len(o.get('ids', [])) for o in orders) < 1 or any(o['placed'] > o['asked'] for o in orders):
            return f'the dressing\'s orders: {orders}'
        # Round 3: a building of Meridell Village's own copied whole onto each empty plot (its scene round the building's
        # middle: `scenery 1023 near X Z R`), turned square with the plot and shrunk no more than it must, named "House N";
        # the groups round the buildings; the fences in runs, turned along them.
        houses = [l for l in dressed if 'house' in l]
        plots = sum(1 for l in laid.splitlines() if l.startswith('name ') and l.rstrip().endswith('ground"'))
        if s.get('houses') != len(houses) or not houses or len(houses) > plots:
            return f'the houses on the plots ({plots} plots): {houses}'
        for h in houses:
            if not h['house'].startswith('House ') or not h.get('ops') or not h.get('copy', '').startswith(f'world {DRESS_LIKE}\'s building at ') or not 0.7 <= h.get('size', 0) <= 1 or len(h.get('footprint') or []) != 2:
                return f'a house copied onto a plot: {h}'
        if len({h['copy'] for h in houses}) < min(2, len(houses)):
            return f'every plot has the same building: {houses}'
        written = read(level)
        if not all(f'"{h["house"]}"' in written for h in houses) or written.count(f'scenery {DRESS_LIKE} near ') < len(houses):
            return 'the houses weren\'t written as copies of the style world\'s scene'
        # Round 3: a belt of the style's commonest tree round the place, and the world's sky, haze and music from it.
        belt = [l for l in dressed if str(l.get('where', '')).startswith('a belt of ')]
        if len(belt) != 1 or belt[0].get('class') != 'tree' or belt[0].get('placed', 0) < 20:
            return f'no belt of trees round the place: {belt}'
        settings = next((l['settings'] for l in dressed if 'settings' in l), [])
        if f'sky {DRESS_LIKE}' not in settings or f'haze {DRESS_LIKE}' not in settings or not any(v.startswith('music ') for v in settings):
            return f'the world\'s settings from the style world: {settings}'
        lines = written.splitlines()
        if f'sky {DRESS_LIKE}' not in lines or f'haze {DRESS_LIKE}' not in lines or not any(l.startswith('music ') for l in lines):
            return f'the settings weren\'t written: {[l for l in lines if l.split(" ")[0] in ("sky", "haze", "music", "light")]}'
        code, nobelt, text = run('--level-dress', '91000', 'like', str(DRESS_LIKE), '--seed', '5', '--dry', '--no-belt', '--no-settings', '--json')
        if code != 0 or not nobelt or any(str(l.get('where', '')).startswith('a belt of ') or 'settings' in l for l in nobelt):
            return f'the dry dressing without a belt or settings: exit {code}: {text[-1500:]}'
        groups = [l for l in dressed if 'groups' in l and 'where' in l]
        if grouped.get('kinds') and not groups:
            return f'no groups round the buildings: {dressed}'
        fences = [l for l in dressed if l.get('class') == 'fence' and l.get('turned') == 'along']
        if fenced.get('runs', 0) >= 2 and not fences:
            return f'no fences in runs: {[l for l in dressed if l.get("class") == "fence"]}'
        # The same seed, the same places: the dry run's orders placed as many.
        if [o.get('placed') for o in dry if 'order' in o and 'placed' in o] != [o['placed'] for o in orders]:
            return f'the dry run and the dressing differ: {dry} {orders}'
        file = read(level)
        if file == laid or file.count('\n') <= laid.count('\n'):
            return 'the dressing wrote nothing'
        # The looks after, of the same box: fewer findings and less bare ground; nothing floating, sunken or inside
        # another.
        code, after, text = run('--level-looks', '91000', 'like', str(DRESS_LIKE), 'area', *[str(v) for v in b['box']], '--picture', made[2], '--json')
        a = after[-1] if after else {}
        ca, cb = a.get('counts', {}), b.get('counts', {})
        if code != 0 or a.get('ok') is not True or a.get('findings', 99) >= b.get('findings', 0) or a.get('bare_area', 1e9) >= b.get('bare_area', 0) or b['box'] != a.get('box'):
            return f'the looks after aren\'t better: before {b} after {a}: {[(f.get("finding"), f.get("about"), f.get("ids")) for f in after[:-1]]}'
        if ca.get('floating') or ca.get('sunken') or ca.get('inside'):
            return f'the dressed village has things floating, sunken or inside each other: {[f for f in after if f.get("finding") in ("floating", "sunken", "inside")]}'
        problem = picture(made[2])
        if problem:
            return f'the looks picture after: {problem}'
        # The pictures: the dressed village from above (the grid) and in 3D, and Meridell Village itself.
        box = a.get('box', [-50, -30, 50, 40])
        code, shot, text = run('--level-shot', '91000', 'grid', *[str(v) for v in box], made[3], '--json')
        line = shot[-1] if shot else {}
        problem = picture(made[3], line.get('width'), line.get('height'))
        if code != 0 or problem:
            return f'the grid picture: exit {code}: {problem} {text[-800:]}'
        code, _, text = run('--level-shot', '91000', '-6', '32', '62', '-6', '0', '0', made[4])
        problem = picture(made[4])
        if code != 0 or problem:
            return f'the picture of the dressed village: exit {code}: {problem} {text[-800:]}'
        # Round 3: the dressed village as the player sees it, from a hero's height on its street.
        code, _, text = run('--level-shot', '91000', '-40', '4', '6', '0', '3', '6', made[7])
        problem = picture(made[7])
        if code != 0 or problem:
            return f'the dressed village from the street: exit {code}: {problem} {text[-800:]}'
        # Meridell Village where its dressing is thickest, from the south, above, as the dressed village is shot.
        tx, ty, tz = head.get('thickest') or [0, 0, 0]
        code, _, text = run('--level-shot', str(DRESS_LIKE), *[str(round(v, 1)) for v in (tx, ty + 36, tz + 48, tx, ty, tz)], made[5])
        problem = picture(made[5])
        if code != 0 or problem:
            return f'the picture of Meridell Village: exit {code}: {problem} {text[-800:]}'
        return None
    finally:
        keep = os.environ.get('NEOPETS_SCEN_KEEP_PICTURES')
        for f in made:
            if os.path.exists(f) and not (keep and f.endswith('.png')):
                os.remove(f)
        for f in ('91000.land', '91000.proposal.json'):
            if os.path.exists(os.path.join(folder, f)):
                os.remove(os.path.join(folder, f))
        if os.path.isdir(styles):
            for f in os.listdir(styles):
                os.remove(os.path.join(styles, f))
            os.rmdir(styles)
        versions = os.path.join(folder, 'versions', '91000')
        if os.path.isdir(versions):
            for f in os.listdir(versions):
                os.remove(os.path.join(versions, f))
            os.rmdir(versions)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['dress'] = dressed_like_the_game
SCENARIOS.append(("dressed like the game (roadmap part 126): a village laid out in a fresh world (gentle ground, two streets with a hall of Market Town's kit "
                  "and plots, two paths) found bare by the looks check; Meridell Village's style measured from the disc and read back from the file kept "
                  "beside the levels, with its buildings (the ground its walls close in), the groups round them and its fences in runs, and pictured from "
                  "above with them marked; a dry dressing writing nothing, and one without houses leaving the plots empty; the village dressed like Meridell "
                  "Village (the same places as the dry run): its sky, haze and music, one of its own buildings copied onto each empty plot (no two alike, "
                  "shrunk no more than they must, solid by their footprint), the groups round the buildings, the fences in runs and a belt of its trees round "
                  "the place, and a dry run without the belt or settings; the looks after with fewer findings and fewer bare patches, nothing floating, sunken or "
                  "inside each other; the findings marked on the grid before and after, the dressed village from above, in 3D and from the street, and Meridell "
                  "Village itself pictured",
                  "this build's own tool for AIs (docs/EDITOR-ROADMAP.md part 126, docs/LEVEL-AI.md Dressed like the game; not in the original game): the style "
                  "is measured at run time from the disc's foliage (SPEC-0060), placed objects, scene and lights",
                  0, 91000, ['--py', 'dress'], {'NEOPETS_LEVELS_DIR': os.path.abspath(DRESS)}, None))
SCENARIOS.append(("dressed like the game (roadmap part 126) in the editor: a script's looks on the open world (its two solids inside each other found, "
                  "with a move to put it right, and the summary) and a dressing with a word it doesn't take refused",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 126; not in the original game)", 0, 91001, ['--level-script', 'dress'],
                  {'NEOPETS_LEVELS_DIR': os.path.abspath(DRESS)},
                  lambda out: (has(r'script: looks \{"about":"piece 1 \(box\) and piece 2 \(box\) go [^\n]*"finding":"inside"[^\n]*"ids":\[1,2\][^\n]*"op":\{"id":2,"op":"move"')(out)
                               or has(r'script: looks \{[^\n]*"summary":true,"world":91001\}')(out)
                               or has(r'script: dress \{"error":"\\"colour\\" isn\'t a word a dressing takes","fix":"WORLD like PACK')(out))))


# Part 92 (minigame templates): the eight minigames that come with the game as templates (whack-a-mole, catching what
# falls, target shooting, a maze against the clock, following a pattern, hide and seek, a race, defending a post), each
# made with small blanks into a fresh world (the template checked with 0 errors and its solver run), then played by a
# level script to its win and, after the end screen's retry (Circle, part 91), to its loss, each end screen's score
# read from the script's `end` and the game's END line; the maze walked by part 75's bot, the rest by presses and the
# hero put where the game wants him. Like all of phase 4 it is this build's own: the game's minigames are fixed code.
MINIGAME_LEVELS = os.path.abspath(os.path.join(LEVELS, 'minigame_templates'))
MINIGAME_START = 'world open {w}\nwait 4\nplay\nwait 3\ntest panel off\npad SQUARE\n'
# Each play: the template, its blanks, the script after Square at the Play spot (`{w}` the world; `{points}` the
# hide-and-seek spots' `hero to` lines), and the end screens it reaches in order: won or lost, the score's label and
# the least and most score.
MINIGAME_PLAYS = [
    ('whack', ['size=1', 'need=3', 'time=8', 'up=2', 'every=1', 'chance=0'],
     'wait 1.2\nshot private/shots/p92_whack.png\n' + 'hero to 0 0 -1.4\npad ATTACK 0.1\nwait 1\n' * 4 + 'wait 5\nend\npad CROSS\nwait 9\nend\n',
     [('won', 'Hits', 3, 99), ('lost', 'Hits', 0, 0)]),
    ('catch', ['lanes=1', 'time=8', 'every=2', 'lives=1'],
     'wait 2.6\nshot private/shots/p92_catch.png\nwait 7\nend\npad CROSS\nwait 0.3\nhero to 6 0 0\nwait 5\nend\n',
     [('won', 'Caught', 2, 4), ('lost', 'Caught', 0, 0)]),
    ('targets', ['count=1', 'hits=2', 'sway=0', 'away=5', 'time=8'],
     'wait 0.5\n' + 'hero to 0 0 1\nwait 0.3\npad ATTACK 0.1\nwait 1.2\n' * 2 + 'wait 1\nend\npad CROSS\nwait 9.5\nend\n',
     [('won', 'Time left', 1, 8), ('lost', 'Time left', 0, 0)]),
    ('maze', ['rows=3', 'across=3', 'cell=7', 'time=15'],
     'wait 1\nshot private/shots/p92_maze.png\nplaytest reach 0 0 24.5\nwait 7\nplaytest off\nend\npad CROSS\nwait 16\nend\n',
     [('won', 'Time left', 1, 15), ('lost', 'Time left', 0, 0)]),
    ('pattern', ['buttons=1', 'rounds=2', 'lives=1', 'think=4'],
     'wait 3.2\nshot private/shots/p92_pattern.png\nwait 1.3\npad JUMP\nwait 6\npad JUMP\nwait 0.6\npad JUMP\nwait 1\nend\npad CROSS\nwait 4.5\npad ATTACK\nwait 1\nend\n',
     [('won', 'Rounds', 2, 2), ('lost', 'Rounds', 0, 0)]),
    ('seek', ['count=1', 'spread=8', 'time=8'],
     'wait 1\n{points}end\nhero to 0 0 0\nwait 0.3\npad CROSS\nwait 9\nend\n',
     [('won', 'Found', 1, 1), ('lost', 'Found', 0, 0)]),
    # The race: the start line and the far gates out of order count for nothing (no end yet), then in order a lap.
    ('race', ['width=12', 'length=16', 'laps=1', 'pace=0', 'time=20'],
     'wait 0.5\nhero to 0 0 16\nwait 0.4\nhero to 6 0 8\nwait 0.4\nhero to 0 0 0\nwait 0.6\nend\n'
     'hero to -6 0 8\nwait 0.4\nshot private/shots/p92_race.png\nhero to 0 0 16\nwait 0.4\nhero to 6 0 8\nwait 0.4\nhero to 0 0 0\nwait 0.6\nend\n',
     [('won', 'Time left', 1, 20)]),
    ('race', ['width=12', 'length=16', 'laps=1', 'pace=30', 'time=20'], 'wait 3\nend\n', [('lost', 'Time left', 0, 0)]),
    ('defend', ['entries=1', 'waves=1', 'count=1', 'speed=1', 'spread=12'],
     'wait 5.4\nhero to 0 0 11.4\nwait 0.2\npad ATTACK 0.1\nwait 0.3\nshot private/shots/p92_defend.png\nwait 1.9\nend\n',
     [('won', 'Defeated', 1, 1)]),
    ('defend', ['entries=1', 'waves=1', 'count=1', 'speed=6', 'spread=12', 'health=1'], 'wait 8\nend\n', [('lost', 'Defeated', 0, 0)]),
]


def minigame_templates(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)
    script = os.path.join(folder, 'minigame-script.txt')
    made = []

    def run(*args, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    try:
        for name, values, steps, ends in MINIGAME_PLAYS:
            code, out, err = run('--level-new', f'Minigame {name}')
            try:
                w = int(out.split()[0])
            except (IndexError, ValueError):
                return f'--level-new: {code} {out} {err[-200:]}'
            made.append(w)
            # Made with its blanks: no errors, and the solver run on it (it has no quest: nothing to finish).
            code, out, err = run('--level-make', name, str(w), 'at', '0', '0', '0', 'with', *values, '--json')
            lines = jl(out)
            head = lines[0] if lines else {}
            if code != 0 or not head.get('ok') or head.get('errors') != 0 or head.get('template') != name or len(lines) < 2 or 'finished' not in lines[1]:
                return f'--level-make {name} {values}: {code} {lines[:2]} {err[-300:]}'
            code, out, _ = run('--level-check', str(w), '--json')
            if code != 0 or (jl(out) or [{}])[-1].get('errors') != 0:
                return f'--level-check of {name} in world {w}: {code} {out[-400:]}'
            with open(os.path.join(folder, f'{w}.txt'), encoding='utf-8') as f:
                text = f.read()
            points = ''.join(f'hero to {x} {y} {z}\nwait 0.6\n' for x, y, z in re.findall(r'^point \d+ at (\S+) (\S+) (\S+)', text, re.M))
            with open(script, 'w', encoding='utf-8', newline='\n') as f:
                f.write(MINIGAME_START.format(w=w) + steps.replace('{points}', points))
            code, out, err = run('--level-script', script, wait=600)
            trace = out + err
            # Each end screen: the game's END line and the script's `end` (its score as the screen shows it).
            got = re.findall(r'END mode 1 (won|lost): score (.+?) (\d+), best before', trace)
            shown = re.findall(r'script: end mode 1 (won|lost) \| score (.+?) (\d+) \|', out)
            want = [(e, label) for e, label, _, _ in ends]
            if [(e, l) for e, l, _ in got] != want or [(e, l) for e, l, _ in shown] != want:
                said = re.findall(r'script: (?:end|score|playtest [{].goal).*', out)
                return f'{name} {values}: the end screens {got}, the script\'s {shown}, wanted {want}: {said} {err[-300:]}'
            for (e, label, least, most), (_, _, n), (_, _, m) in zip(ends, got, shown):
                if not least <= int(n) <= most or n != m:
                    return f'{name} {values}: {e} with {label} {n} (shown {m}), wanted {least} to {most}'
            if name == 'race' and 'pace=0' in values and 'script: end none' not in out:
                return f'the race\'s gates out of order ended it: {re.findall(r"script: end.*", out)}'
        if not all(os.path.exists(os.path.join('private', 'shots', f'p92_{n}.png')) for n in ('whack', 'catch', 'maze', 'pattern', 'race', 'defend')):
            return 'no pictures of the minigames'
        return None
    finally:
        for w in made:
            remove_world_files(folder, w)
        if os.path.exists(script):
            os.remove(script)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['minigame_templates'] = minigame_templates
SCENARIOS.append(("minigame templates (roadmap part 92): whack-a-mole, catching what falls, target shooting, a maze against the clock, "
                  "following a pattern, hide and seek, a race and defending a post, each made from its template into a fresh world "
                  "with 0 errors and the solver run, and played to its win and (after the end screen's retry, or in a world of its own) "
                  "its loss with the end screen's score; the maze walked by the player bot (the level editor's roadmap part 92)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 92: minigames anyone can make; the game's minigames "
                  "are fixed code, nothing here is the game's)",
                  0, 91000, ['--py', 'minigame_templates'], {'NEOPETS_LEVELS_DIR': MINIGAME_LEVELS, 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1'}, None))


# Part 104, houses you can enter (docs/LEVEL-AI.md "Houses you can enter"): a village of two kit houses (the second
# turned a quarter) and a shed, each with a door piece in front of its doorway; world 91005 joined to its south edge.
# The interiors are made by --level-interior before the script runs: one sized to house A, one like the game interior
# 1140 (sized for the script) for house B, and the shed's door sent into A's interior.
HOUSES = os.path.join(LEVELS, 'houses')
HOUSES_SHED = 'solid 20 box at 30 0 -10 size 6 4 6\ndoor 21 go {town} 0 at 30 0 -13 turn 180 0 0 size 3 4 1'


def house_lines(first, cx, cz, yaw, town):
    """A kit house (as `kit_house`'s) turned YAW about its middle at CX CZ, its pieces numbered from FIRST, and a door
    piece FIRST+7 in its doorway (going to TOWN's point 0 until an interior is made for it)."""
    (wt, wl, wp, w, h, t), (ft, fl, fp, fx, fy, fz), (rt, rl, rp, rx, ry, rz) = KIT_WALL, KIT_FLOOR, KIT_ROOF
    width, depth = 2 * w + KIT_GAP, w
    r = lambda v: f'{v:.3f}'.rstrip('0').rstrip('.')
    a = math.radians(yaw)
    at = lambda x, z: (cx + x * math.cos(a) + z * math.sin(a), cz - x * math.sin(a) + z * math.cos(a))
    turn = lambda v: r((v + yaw + 180) % 360 - 180)

    def add(i, piece, x, y, z, t0=0, size=None):
        X, Z = at(x, z)
        sz = '' if size is None else f' size {r(size[0])} {r(size[1])} {r(size[2])}'
        return f'add {i} scenery {KIT_PACK} {piece[0]} {piece[1]} {piece[2]} at {r(X)} {r(y)} {r(Z)} turn {turn(t0)} 0 0{sz} solid box'
    dx, dz = at(0, -depth / 2)
    return [add(first, (wt, wl, wp), -(KIT_GAP + w) / 2, 0, -depth / 2),
            add(first + 1, (wt, wl, wp), (KIT_GAP + w) / 2, 0, -depth / 2),
            add(first + 2, (wt, wl, wp), 0, 0, depth / 2, 0, (width / w, 1, 1)),
            add(first + 3, (wt, wl, wp), -width / 2, 0, 0, 90),
            add(first + 4, (wt, wl, wp), width / 2, 0, 0, 90),
            add(first + 5, (ft, fl, fp), 0, 0, 0, 0, (width / fx, 1, depth / fz)),
            add(first + 6, (rt, rl, rp), 0, h, 0, 0, ((width + 2) / rx, 1, (depth + 2) / rz)),
            f'door {first + 7} go {town} 0 at {r(dx)} 0 {r(dz)} turn {turn(180)} 0 0 size 3 4 1']


TEST_LEVELS['houses'] = {
    91000: '\n'.join(['name "Two houses"', 'start at 0 0 -30', 'join 91005 south'] + house_lines(1, 0, 0, 0, 91000)
                     + house_lines(11, -40, 20, 90, 91000) + [HOUSES_SHED.format(town=91000)]),
    91005: 'name "South field"\nground sand\nstart at 0 0 -590\njoin 91000 north\nsolid 1 box at 6 0 -575 size 3 3 3',
}
TOOL_FRESH['houses'] = ['91001.txt', '91001.land', '91002.txt', '91002.land', 'save.bin', 'save.bin.quests.txt']
TOOL_RUNS['houses'] = [
    ['--level-interior', '91000', '18', 'like', '1140', '--dry', '--json'],
    ['--level-interior', '91000', '8', '--json'],
    ['--level-interior', '91000', '18', 'like', '1140', 'size', '18', '14', '8', 'name', 'Like the house', '--json'],
    ['--level-interior', '91000', '21', 'into', '91001', '--json'],
]
# In at each door, a step to the way out and out again; house B's interior again, the game saved there and loaded;
# then a walk south across the joined edge and back.
EDITOR_SCRIPTS['houses'] = """world open 91000
wait 3
play
wait 2
log STEP start
hero
interior trip
hero to 0 0 -5.5
wait 1
pad SQUARE
wait 2.5
log STEP in_a
hero
interior trip
shot private/shots/p104_inside_house.png
hero to 0 0 4.2
wait 1
pad SQUARE
wait 2
log STEP out_a
hero
interior trip
shot private/shots/p104_out_of_house.png
hero to 30 0 -13.9
wait 1
pad SQUARE
wait 2.5
log STEP in_shed
hero
hero to 0 0 4.2
wait 1
pad SQUARE
wait 2
log STEP out_shed
hero
hero to -45.5 0 20
wait 1
pad SQUARE
wait 2.5
log STEP in_b
hero
shot private/shots/p104_inside_like.png
hero to 0 0 6.2
wait 1
pad SQUARE
wait 2
log STEP out_b
hero
hero to -45.5 0 20
wait 1
pad SQUARE
wait 2.5
log STEP saved
hero
interior trip
save 1
wait 1
load 1
wait 8
log STEP loaded
hero
interior trip
hero to 0 0 596
wait 1
pad WALK_UP 1.5
wait 1
log STEP across
hero
shot private/shots/p104_joined.png
pad WALK_DOWN 2
wait 1
log STEP back
hero
"""


def houses_entered(out):
    """Part 104: the interiors made, and the hero in and out of each door, landing in front of the one he took; the
    save inside loaded outside its door; the joined edge crossed both ways."""
    import json
    remove_world_files_versions(HOUSES, 91000)
    tools = re.findall(r'tool: (.*?) \(exit (\d+)\)\n(\{.*\})', out)
    if len(tools) != 4 or any(e != '0' for _, e, _ in tools):
        return f'the tools: {[(w, e) for w, e, _ in tools]} {out[:1500]}'
    dry, a, b, shed = (json.loads(j) for _, _, j in tools)
    if dry.get('size_from') != 'like' or dry.get('written') is not False or not all(20 <= v <= 80 for v in dry.get('size', [0, 0])[:2]):
        return f'the dry interior like 1140: {dry}'
    if a.get('interior') != 91001 or a.get('size_from') != 'house' or (a.get('house') or {}).get('id') != 6 or a.get('back_at') != [0, 0, -9.6] or a.get('size') != [21.9, 10, 9] or a.get('errors') != 0:
        return f'house A\'s interior: {a}'
    if b.get('interior') != 91002 or b.get('like') != 1140 or b.get('size_from') != 'size' or b.get('back_at') != [-49.6, 0, 20] or b.get('errors') != 0:
        return f'house B\'s interior: {b}'
    if shed.get('made') is not False or shed.get('interior') != 91001 or shed.get('errors') != 0:
        return f'the shed\'s door: {shed}'
    steps = end_steps(out)
    want = ['start', 'in_a', 'out_a', 'in_shed', 'out_shed', 'in_b', 'out_b', 'saved', 'loaded', 'across', 'back']
    if [k for k in want if k not in steps]:
        return f'the steps printed: {sorted(steps)}'

    def hero(step):
        m = re.search(r'script: hero at (\S+) (\S+) (\S+) in world (\d+)', steps[step])
        return (float(m.group(1)), float(m.group(3)), int(m.group(4))) if m else None

    def near(step, x, z, w, by=0.3):
        h = hero(step)
        return h is not None and h[2] == w and abs(h[0] - x) < by and abs(h[1] - z) < by
    lands = {'in_a': (0, 0, 91001), 'out_a': (0, -9.6, 91000), 'in_shed': (0, 0, 91001), 'out_shed': (30, -18, 91000),
             'in_b': (0, 2, 91002), 'out_b': (-49.6, 20, 91000), 'saved': (0, 2, 91002), 'loaded': (-49.6, 20, 91000)}
    for step, (x, z, w) in lands.items():
        if not near(step, x, z, w):
            return f'step {step}: the hero at {hero(step)}, not at {x} {z} in world {w}'
    if not re.search(r'script: interior trip none \| inside true \| came in world 91000 door 18 front', steps['saved']):
        return f'the door he came in by, kept: {re.findall(r"script: interior trip.*", steps["saved"])}'
    if not re.search(r'script: interior trip none \| inside false \| came in none \| fade 0', steps['loaded']) or 'script: loading slot 1' not in steps['saved']:
        return f'the load: {re.findall(r"script: (?:interior trip|loading|slot).*", out)}'
    for door in (8, 21, 18):
        if not re.search(rf'HOUSE out of 9100[12] to 91000 on tick \d+: .* at door {door}', out):
            return f'no way out by door {door}: {re.findall(r"HOUSE .*", out)}'
    ins = re.findall(r'HOUSE in to (\d+) point 1 on tick (\d+)', out)
    made = re.findall(r'HOUSE trip to (\d+) made on tick (\d+)', out)
    if [p for p, _ in ins] != ['91001', '91001', '91002', '91002'] or not ins:
        return f'the trips in: {ins}'
    # SPEC-0026 Enter interior: the hero is placed once the 18-frame fade has covered the screen.
    first_in, first_made = int(ins[0][1]), int(next(t for p, t in made if p == '91001'))
    if first_made - first_in != 18:
        return f'in on tick {first_in}, placed on tick {first_made} (not 18 later)'
    h = hero('across')
    if not h or h[2] != 91005 or not -600 < h[1] < -570 or not re.search(r'JOIN across the south edge of 91000 into 91005', out):
        return f'the walk across the south edge: {h} {re.findall(r"JOIN .*", out)}'
    h = hero('back')
    if not h or h[2] != 91000 or not 560 < h[1] < 600 or not re.search(r'JOIN across the north edge of 91005 into 91000', out):
        return f'the walk back: {h} {re.findall(r"JOIN .*", out)}'
    shots = ('p104_inside_house.png', 'p104_out_of_house.png', 'p104_inside_like.png', 'p104_joined.png')
    if not all(os.path.exists(os.path.join('private', 'shots', f)) for f in shots):
        return 'no pictures inside and outside'
    return None


SCENARIOS.append(("houses you can enter: a village's two kit houses and a shed, an interior made for each house by --level-interior (one "
                  "sized to the house, one like the game interior 1140) and the shed's door sent into the first; the hero walked in "
                  "and out of each door, landing in front of the one he took, the game saved inside and loaded outside its door, and "
                  "a walk across a joined edge and back (the level editor's roadmap part 104)",
                  "this build's own level editor (docs/EDITOR-ROADMAP.md part 104); SPEC-0026 Enter and Leave interior (the fades, "
                  "the placement once covered, the landing 5 out from the door); SPEC-0006 World swap for the joined edge; SPEC-0025 "
                  "for the save in an interior resuming outside",
                  0, 91000, ['--level-script', 'houses'],
                  {'NEOPETS_LEVELS_DIR': HOUSES, 'NEOPETS_NO_MOVIES': '1', 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_SAVE_FILE': os.path.join(HOUSES, 'save.bin')},
                  houses_entered))
# Part 102 (an editable copy of a game world): Meridell Village (1023) copied in one step with its characters
# (`--level-copy 1023 91000 --import`: the game runs hidden), its script listed (`--level-script-info`), a character
# and a talk and quest of the user's added (Oscar from Bogshot, who asks only once the game's chase scene has set flag
# 127), one of the game's triggers switched off (the sign at trigger 15), one of the game's characters taken over (the
# copy's Guardsman Darol moved), one of its placed objects hidden (object 0, which the script's start shows: the
# check's warning) and a clash made for the check (Heermedjet stood in for far from where the chase walks him). Then
# played by a script beside the game's own village: the chase start (SPEC-0045 1023 trigger 17) runs its scene in
# the copy with the same lines as in the game and sets flags 7 and 127, the sign is dark in the copy and lit in the
# game, Sir Aldwin (in the copy the user's, standing in for the land's) says in the copy what he says in the game,
# Darol (the copy's) stands where the user put him, Oscar's talk and quest run;
# a picture from the same place in each.
COPY_LEVELS = os.path.abspath(os.path.join(LEVELS, 'editable_copy'))
COPY_ADDED = (
    'add 30 character 724 0 at -15 27.5 545 turn 180 0 0\n'
    'talk 31 30 if flag 127 on\n'
    'node 31 1 "Oscar" "The thief ran right past me! Help me find my bucket?" ask "I\'ll look" 2 "Not now" 0\n'
    'node 31 2 hero "Leave it to me." do step "The Lost Bucket" 1\n'
    'quest 32 "The Lost Bucket" side about "Oscar\'s bucket was taken in the chase." reward money 50\n'
    'step 32 1 "Find the bucket"\n'
    'event 33 box at -30 26 560 size 4 6 4 if step "The Lost Bucket" = 1 do done "The Lost Bucket"\n'
    'script trigger 15 off\n'
    'object 0 hide\n'
)
COPY_CLASH = 'add 40 character 1025 0 at 100 27.5 500 own\n'
# The chase start: the hero into trigger 17, its scene's text boxes read and pressed through.
CHASE_PRESSES = 32
COPY_CHASE = 'hero to -218.7 21.8 609.5\nwait 12\n' + 'textbox\npad SQUARE 0.1\nwait 1.5\n' * CHASE_PRESSES +'wait 2\nholds flag 7 on and flag 127 on\ncharacters\n'
# Sir Aldwin after the chase: in the copy one of the user's (brought in by the import), standing in for the land's. In
# the game he has walked on along his round to the inn's end of the street, out of the hero's range (SPEC-0056 Release
# and rebind), so the hero goes there first. (The game's guards are gone for a while after the chase, and which walkers
# the zones bring in varies from run to run.)
COPY_TALK = 'hero by "Sir Aldwin"\npad SQUARE 0.1\nwait 2\ntextbox\n'
COPY_SIGNS = 'hero to 2.5 28 366.5\nwait 1\nstory\nhero to -11.3 28 391.5\nwait 1\nstory\n'
COPY_PLAY = ('world open 91000\nwait 4\nplay\nwait 6\ncharacters\nholds flag 127 off\nshot private/shots/p102_copy.png\n' + COPY_SIGNS + COPY_CHASE
             + 'hero by "Oscar"\npad SQUARE 0.1\nwait 2\ntextbox\npad CIRCLE 0.1\nwait 2\ntextbox\npad SQUARE 0.1\nwait 2\nholds step "The Lost Bucket" = 1\n'
             'hero to -30 28 560\nwait 2\nholds quest "The Lost Bucket" done\n' + COPY_TALK)
GAME_PLAY = 'world warp 1023\nwait 10\nhero to -23.155369 27.524612 533.1708\nwait 6\nshot private/shots/p102_game.png\n' + COPY_SIGNS + COPY_CHASE + 'hero to -34 28 530\nwait 2\n' + COPY_TALK


def textboxes(out):
    """Each `textbox` of a script's answer: its lines joined (None when the box was closed)."""
    boxes = []
    lines = out.split('\n')
    for k, l in enumerate(lines):
        if l == 'script: textbox closed':
            boxes.append(None)
        else:
            m = re.fullmatch(r'script: textbox (\d+) lines', l)
            if m:
                n = int(m.group(1))
                boxes.append(' '.join(re.sub(r'^script: textbox line \d+: ', '', x) for x in lines[k + 1:k + 1 + n]))
    return boxes


def captions(out):
    """Each `story` of a script's answer: the Square caption it shows (None without one)."""
    found, before = [], ''
    for l in out.splitlines():
        if l.startswith('script: story books'):
            m = re.fullmatch(r'script: story square caption "(\w+)"', before)
            found.append(m.group(1) if m else None)
        if l.startswith('script: '):
            before = l
    return found


def scene_lines(boxes):
    """The distinct boxes of a scene in order (one read twice counts once)."""
    out = []
    for b in boxes:
        if b and (not out or out[-1] != b):
            out.append(b)
    return out


def editable_copy(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)
    remove_world_files(folder, 91000)
    level = os.path.join(folder, '91000.txt')
    scripts = [os.path.join(folder, 'copy-script.txt'), os.path.join(folder, 'game-script.txt')]

    def run(*args, wait=600, more=None):
        r = subprocess.run([exe, *args], env=dict(env, **(more or {})), capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def holds(out):
        return [json.loads(l[len('script: holds '):]) for l in out.splitlines() if l.startswith('script: holds {')]

    for pic in ('p102_copy.png', 'p102_game.png'):
        if os.path.exists(os.path.join('private', 'shots', pic)):
            os.remove(os.path.join('private', 'shots', pic))
    try:
        # Made in one step, with its characters.
        code, out, err = run('--level-copy', '1023', '91000', '--import', '--json')
        made = (jl(out) or [{}])[0]
        if code != 0 or made.get('world') != 91000 or made.get('land') != 1023 or made.get('kept') is not True or made.get('name') != 'Copy of Meridell Village' or made.get('characters', 0) < 3 or made.get('points', 0) < 1:
            return f'--level-copy 1023 91000 --import: {code} {out[-400:]} {err[-300:]}'
        with open(level, encoding='utf-8') as f:
            text = f.read()
        darol = re.search(r'^add (\d+) character 1026 0 at \S+ \S+ \S+', text, re.M)
        if 'base 1023 script\n' not in text or not darol:
            return f'the copy has no base 1023 script, or no Guardsman Darol (1026 0) brought in: {text[:600]}'
        darol_id = int(darol.group(1))
        text = text.replace(darol.group(0), f'add {darol_id} character 1026 0 at 22 27.6 597')
        with open(level, 'w', encoding='utf-8', newline='\n') as f:
            f.write(text + COPY_ADDED)
        # Its script listed, with what the user switched off, stands in for and hid.
        code, out, err = run('--level-script-info', '91000', '--json')
        info = jl(out)
        head = info[0] if info else {}
        find = lambda **kv: next((l for l in info if all(l.get(k) == v for k, v in kv.items())), {})
        chase, sign, darol_line, obj0, flag127 = find(trigger=17), find(trigger=15), find(region=1026, record=0), find(object=0), find(flag=127)
        if code != 0 or head.get('land') != 1023 or head.get('kept') is not True or head.get('triggers', 0) < 20 or head.get('characters', 0) < 20:
            return f'--level-script-info 91000: {code} {head} {err[-300:]}'
        if 127 not in chase.get('reads', []) or 7 not in chase.get('sets', []) or chase.get('scene') is not True or chase.get('off') is not False:
            return f'the chase start as listed: {chase}'
        if sign.get('off') is not True or darol_line.get('taken_by') != darol_id or darol_line.get('talk') is None or obj0.get('hidden') is not True or 'trigger 17' not in flag127.get('set_by', []):
            return f'what the user changed as listed: trigger 15 {sign}, Darol {darol_line}, object 0 {obj0}, flag 127 {flag127}'
        # Checked: the hidden object warned of; a clash made (Heermedjet stood in for far from where the chase walks
        # him) warned of, then taken out again.
        code, out, err = run('--level-check', '91000', '--json')
        checked = jl(out)
        if code != 0 or (checked or [{}])[-1].get('errors') != 0 or not any('object 0' in p.get('message', '') and 'your hide wins' in p.get('message', '') for p in checked):
            return f'--level-check 91000: {code} {out[-800:]}'
        with open(level, 'a', encoding='utf-8', newline='\n') as f:
            f.write(COPY_CLASH)
        code, out, err = run('--level-check', '91000', '--json')
        clash = [p for p in jl(out) if 'Heermedjet' in p.get('message', '') and 'the script wins' in p.get('message', '')]
        if not clash or 'script trigger 17 off' not in (clash[0].get('fix') or ''):
            return f'--level-check of a clash: {out[-800:]}'
        with open(level, 'w', encoding='utf-8', newline='\n') as f:
            f.write(text + COPY_ADDED)
        # Played: the copy, then the game's own village.
        with open(scripts[0], 'w', encoding='utf-8', newline='\n') as f:
            f.write(COPY_PLAY)
        with open(scripts[1], 'w', encoding='utf-8', newline='\n') as f:
            f.write(GAME_PLAY)
        code, copy_out, err = run('--level-script', scripts[0], wait=600, more={'NEOPETS_TRACE_EVENTS': '1'})
        code2, game_out, err2 = run('--level-script', scripts[1], wait=600)
        lists = [re.findall(r'script: character "([^"]+)" at (\S+) \S+ (\S+)( \(added\))?', part) for part in re.split(r'script: \d+ characters in world', copy_out)[1:]]
        if len(lists) != 2:
            return f'the copy listed its characters {len(lists)} times, not 2: {copy_out[-600:]} {err[-300:]}'
        darols = [c for c in lists[0] if c[0] == 'Guardsman Darol']
        if len(darols) != 1 or not darols[0][3] or math.hypot(float(darols[0][1]) - 22, float(darols[0][2]) - 597) > 1.0 or sum(1 for c in lists[0] if c[3]) < 4:
            return f'the copy\'s characters at the start (Darol taken over: once, where the user put him): {lists[0]}'
        # After the scene Heermedjet has run off and Meerouladen stays where the scene left her, as in the game.
        game_lists = [re.findall(r'script: character "([^"]+)" at (\S+) \S+ (\S+)( \(added\))?', part) for part in re.split(r'script: \d+ characters in world', game_out)[1:]]
        ends = [next(((float(c[1]), float(c[2])) for c in l[-1] if c[0] == 'Meerouladen'), None) for l in (lists, game_lists) if l]
        if len(ends) != 2 or None in ends or math.hypot(ends[0][0] - ends[1][0], ends[0][1] - ends[1][1]) > 1.5:
            return f'where the chase scene left Meerouladen: the copy {lists[1]}, the game {game_lists[-1:]}'
        h, hg = holds(copy_out), holds(game_out)
        if [x.get('holds') for x in h] != [True] * 5 or [x.get('holds') for x in hg] != [True, True]:
            return f'the story flags, the quest step and its end: the copy {h}, the game {hg}'
        lit = [captions(copy_out)[:2], captions(game_out)[:2]]
        if lit != [[None, 'Examine'], ['Examine', 'Examine']]:
            return f'the signs\' Square captions (trigger 15 switched off in the copy, 8 kept; both lit in the game): {lit}'
        n = CHASE_PRESSES
        copy_boxes, game_boxes = textboxes(copy_out), textboxes(game_out)
        copy_scene, game_scene = scene_lines(copy_boxes[:n]), scene_lines(game_boxes[:n])
        if len(game_scene) < 5 or copy_scene[:5] != game_scene[:5]:
            return f'the chase scene\'s lines: the copy {copy_scene[:6]}, the game {game_scene[:6]}'
        if len(copy_boxes) != n + 3 or 'The thief ran right past me!' not in (copy_boxes[n] or '') or 'Leave it to me.' not in (copy_boxes[n + 1] or ''):
            return f'Oscar\'s talk: {copy_boxes[n:]}'
        if len(game_boxes) != n + 1 or not copy_boxes[n + 2] or copy_boxes[n + 2] != game_boxes[n]:
            return f'Sir Aldwin\'s talk: the copy\'s {copy_boxes[n + 2:]}, the game\'s {game_boxes[n:]} ({len(copy_boxes)} and {len(game_boxes)} boxes)'
        for pic in ('p102_copy.png', 'p102_game.png'):
            if not os.path.exists(os.path.join('private', 'shots', pic)):
                return f'no picture {pic}'
        return None
    finally:
        remove_world_files(folder, 91000)
        for f in scripts:
            if os.path.exists(f):
                os.remove(f)
        if os.path.isdir(os.path.join(folder, 'versions')) and not os.listdir(os.path.join(folder, 'versions')):
            os.rmdir(os.path.join(folder, 'versions'))


PY_DRIVERS['copy'] = editable_copy
SCENARIOS.append(("an editable copy of a game world (the level editor's roadmap part 102): Meridell Village copied in one step with its characters, its "
                  "script listed, a character, talk and quest of the user's added, a sign switched off, a guard taken over and moved, an object hidden "
                  "and a clash made (both warned of by the check); played beside the game's own village: the chase start's scene runs in the copy "
                  "with the game's lines and sets flags 7 and 127, a knight stood in for says what he says in the game, the sign is dark only in the copy, and the "
                  "user's talk and quest run",
                  "SPEC-0045 1023 trigger 17 (the chase start), SPEC-0022 (talk) and SPEC-0006 (zones, doors) run by this build's own level script "
                  "in a world of the user's (docs/EDITOR-ROADMAP.md part 102, docs/LEVEL-AI.md An editable copy of a game world; the copy, the listing "
                  "and the switches are this build's own)",
                  0, 91000, ['--py', 'copy'], {'NEOPETS_LEVELS_DIR': COPY_LEVELS, 'NEOPETS_NO_MOVIES': '1'}, None))


# Part 102 with part 104: the doors of an editable copy of Meridell Village (base 1023 script; story flag 136 opens
# the game's doors). The game's inn door (the land's door 1, run by the land's own door script) takes the hero into
# the inn and its way out brings him back to that door in the copy; a door piece going to the copy's own start
# (point 0 of the world he is in) puts him there; a door piece going into an interior of the user's (part 104) takes
# him in, and its door out brings him back in front of that door in the copy.
TEST_LEVELS['copy_doors'] = {
    91000: 'name "Copy doors"\nbase 1023 script\nstart at -118 27.6 490 turn -133 0 0\n'
           'door 1 go 91000 0 at -100 27.6 470 size 3 4 1\n'
           'door 2 go 91001 1 at -110 27.6 520 size 3 4 1',
    91001: 'name "Copy room"\ninterior\npoint 1 at 0 0 6\nname 1 "Entry"\ndoor 2 go 91000 0 exit at 0 0 0 size 3 4 1',
}
EDITOR_SCRIPTS['copy_doors'] = """world open 91000
wait 4
play
wait 6
hero
hero to -124.5 25 483.5
wait 1
pad SQUARE
wait 10
hero
hero to 5.5 0.2 8.3
wait 1
pad SQUARE
wait 10
hero
hero to -100 28 472
wait 1
pad SQUARE
wait 6
hero
hero to -110 28 522
wait 1
pad SQUARE
wait 6
hero
hero to 0 0.2 2
wait 1
pad SQUARE
wait 6
hero
"""


def copy_doors_taken(out):
    """Part 102 with 104: in the copy (91000 on Meridell Village's land, keeping its script) the land's inn door takes
    the hero into the inn (1150) and its way out back to that door in the copy; a door piece going to point 0 of the
    copy puts him at its start; a door piece into the user's interior 91001 takes him in, and its door out back in
    front of that door in the copy."""
    heroes = re.findall(r'script: hero at (\S+) \S+ (\S+) in world (\d+)( \(the land of user world 91000\))?', out)
    if len(heroes) != 6:
        return f'{len(heroes)} hero reports, not 6: {heroes}'
    copy = lambda h: h[2] == '1023' and h[3] != ''
    near = lambda h, x, z, r: math.hypot(float(h[0]) - x, float(h[1]) - z) < r
    if not (copy(heroes[0]) and near(heroes[0], -118, 490, 3)):
        return f"the hero didn't start at the copy's start: {heroes[0]}"
    if heroes[1][2] != '1150':
        return f"the land's inn door didn't take the hero into the inn (1150) from the copy: {heroes[1]}"
    if not (copy(heroes[2]) and near(heroes[2], -125.99, 482.04, 7)):
        return f"leaving the inn didn't bring the hero back to its door in the copy: {heroes[2]}"
    if not (copy(heroes[3]) and near(heroes[3], -118, 490, 3)):
        return f"the door going to point 0 of the copy didn't put the hero at its start: {heroes[3]}"
    if heroes[4][2] != '91001' or not near(heroes[4], 0, 6, 3):
        return f"the door piece didn't take the hero into the interior 91001 at its Entry: {heroes[4]}"
    if not (copy(heroes[5]) and near(heroes[5], -110, 520, 7)):
        return f"the interior's door out didn't bring the hero back to its door in the copy: {heroes[5]}"
    return None


SCENARIOS.append(("the doors of an editable copy (the level editor's roadmap parts 102 and 104): in a copy of Meridell Village that keeps its script, "
                  "the game's inn door takes the hero in and out by the land's own door script, a door going to the copy's own start puts him there, "
                  "and a door piece into an interior of the user's takes him in and back out in front of it",
                  "the game's doors (SPEC-0006 Doors; Interior entry and leaving) run by this build's own level script in a world of the user's, and "
                  "this build's own interiors (docs/EDITOR-ROADMAP.md parts 102 and 104)",
                  0, 91000, ['--level-script', 'copy_doors'], {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'copy_doors'), 'NEOPETS_TRACE_EVENTS': '1', 'NEOPETS_START_FLAGS': '136'}, copy_doors_taken))


# Part 125, how the game's own quests are shaped: the game's quests listed from the disc's quest rows. The scenario
# checks the shape of the answer, not the game's content: every quest line has its fields, the steps' kinds are the
# listing's words, the flags are the game's (0 to 742), a chain's steps join, the summary counts what was listed, and
# the filters, the text form, a refused word and the script's command answer as the guide says.
GAME_QUESTS = os.path.abspath(os.path.join(LEVELS, 'gamequests'))
os.makedirs(GAME_QUESTS, exist_ok=True)
GQ_KINDS = {'talk', 'fetch', 'deliver', 'defeat', 'reach', 'find', 'rescue', 'task', 'cutscene', 'other'}
GQ_SHAPES = {'one step', 'chain', 'parallel', 'mixed'}


def gq_problem(q, names):
    """What is wrong with one quest line of --level-game-quests --json (None: nothing)."""
    keys = {'quest', 'side', 'act', 'rows', 'shape', 'flags', 'steps', 'areas', 'area_changes', 'returns', 'worlds', 'characters', 'hand_ons', 'items', 'money', 'gives', 'after', 'during', 'leads_to', 'opened_with'}
    if set(q) != keys:
        return f'its fields are {sorted(q)}'
    if not isinstance(q['side'], bool) or q['shape'] not in GQ_SHAPES or not q['steps'] or q['gives'] is not None:
        return 'its side, shape, steps or gives'
    if q['act'] is not None and q['act'] not in (1, 2, 3, 4):
        return f'act {q["act"]}'
    if q['rows'] != sorted(q['rows']) or q['rows'] != [s['row'] for s in q['steps']]:
        return 'its rows'
    flags = q['flags']['start'] + q['flags']['advance'] + q['flags']['finish']
    if any(not isinstance(f, int) or not 0 <= f <= 742 for f in flags):
        return f'flags {q["flags"]}'
    for s in q['steps']:
        if s['kind'] not in GQ_KINDS or not isinstance(s['text'], str):
            return f'step {s}'
        for k in ('start', 'done'):
            if s[k] is not None and not 0 <= s[k] <= 742:
                return f'step flag {s}'
        if s['listed'] != (s['start'] is not None and s['done'] is not None) or s['marker'] not in ('story', 'side', None):
            return f'step {s}'
        if s['map'] is not None and len(s['map']) != 2:
            return f'step map {s}'
        if s['worlds'] and not s['area_name']:
            return f'worlds with no area {s}'
        if any(w not in q['worlds'] for w in s['worlds']) or any(c not in q['characters'] for c in s['characters']):
            return 'a step\'s worlds or characters not the quest\'s'
    if q['shape'] == 'chain' and any(a['done'] != b['start'] for a, b in zip(q['steps'], q['steps'][1:])):
        return 'a chain whose steps don\'t join'
    if len(q['steps']) == 1 and q['shape'] != 'one step':
        return 'one step, another shape'
    if len(q['areas']) != len(set(q['areas'])) or q['area_changes'] < max(0, len(q['areas']) - 1):
        return f'areas {q["areas"]} {q["area_changes"]}'
    for k in ('after', 'during', 'leads_to', 'opened_with'):
        if any(n not in names or n == q['quest'] for n in q[k]):
            return f'{k} {q[k]}'
    if any(set(i) != {'item', 'name'} for i in q['items']):
        return f'items {q["items"]}'
    return None


def game_quests(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    script = os.path.join(folder, 'gamequests-script.txt')

    def run(*args, wait=900):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    try:
        # All of them (the catalogue is read the first time in this folder, slowly).
        code, out, err = run('--level-game-quests', '--json')
        a = jl(out)
        if code != 0 or len(a) < 2 or len(a) != len(out.splitlines()):
            return f'--level-game-quests --json: {code} {out[:300]} {err[-300:]}'
        quests, summary = a[:-1], a[-1]
        names = {q.get('quest') for q in quests}
        if len(names) != len(quests):
            return 'two quests of one name'
        for q in quests:
            bad = gq_problem(q, names)
            if bad:
                return f'quest {q.get("quest")!r}: {bad}'
        if summary.get('quests') != len(quests) or summary.get('of') != len(quests) or summary.get('steps') != sum(len(q['steps']) for q in quests):
            return f'the summary\'s counts: {json.dumps(summary)[:400]}'
        if summary.get('story') != sum(not q['side'] for q in quests) or summary.get('side') != sum(q['side'] for q in quests) or not summary['story'] or not summary['side']:
            return f'story and side: {summary.get("story")} {summary.get("side")}'
        sv = summary.get('survey', {})
        for part, qs in (('all', quests), ('story', [q for q in quests if not q['side']]), ('side', [q for q in quests if q['side']])):
            s = sv.get(part, {})
            if s.get('quests') != len(qs) or sum(s.get('steps_per_quest', {}).values()) != len(qs) or sum(s.get('step_kinds', {}).values()) != sum(len(q['steps']) for q in qs) or sum(s.get('shapes', {}).values()) != len(qs):
                return f'the {part} survey: {s}'
            if s.get('returning') != sum(q['returns'] for q in qs) or s.get('after_another') != sum(bool(q['after']) for q in qs):
                return f'the {part} survey\'s joins: {s}'
        if not summary.get('known') or len(summary.get('unknown', [])) < 2 or summary.get('notes') != [] or not (summary.get('lines') or {}).get('median'):
            return f'the summary\'s known, unknown, notes and lines: {json.dumps(summary)[:600]}'
        # The disc's areas and the catalogue's worlds are read: some steps have an area and its worlds, some quests
        # cross areas, and some join others by their flags.
        if not any(s['area_name'] and s['worlds'] for q in quests for s in q['steps']) or not any(len(q['areas']) > 1 for q in quests) or not any(q['after'] for q in quests):
            return 'no step with an area and worlds, no quest over two areas, or none after another'
        # Side quests only, the summary alone.
        code, out, err = run('--level-game-quests', 'side', '--summary', '--json')
        b = jl(out)
        if code != 0 or len(b) != 1 or b[0].get('quests') != summary['side'] or b[0].get('story') != 0 or b[0]['survey']['side'] != sv['side']:
            return f'side --summary: {code} {out[:300]}'
        # A word of a quest's name: only quests named with it.
        word = next(w for q in quests for w in q['quest'].split() if len(w) > 3)
        code, out, err = run('--level-game-quests', word, '--json')
        c = jl(out)
        if code != 0 or len(c) < 2 or any(word.lower() not in q['quest'].lower() for q in c[:-1]) or c[-1].get('quests') != len(c) - 1:
            return f'the word {word!r}: {code} {out[:300]}'
        code, out, err = run('--level-game-quests', 'zzzz no such quest', '--json')
        d = jl(out)
        if code != 0 or len(d) != 1 or d[0].get('quests') != 0 or not d[0].get('notes'):
            return f'no quest so named: {code} {out[:300]}'
        # The words for people.
        code, out, err = run('--level-game-quests')
        if code != 0 or 'Not known:' not in out or out.count('Story quest "') != summary['story'] or out.count('Side quest "') != summary['side'] or 'Kinds of step' not in out:
            return f'the text form: {code} {out[:300]} {out[-300:]}'
        # A word it doesn't take.
        code, out, err = run('--level-game-quests', '--rows', '--json')
        e = jl(out)
        if code != 2 or len(e) != 1 or 'error' not in e[0] or '--level-game-quests' not in e[0].get('fix', ''):
            return f'--rows: {code} {out[:300]}'
        # The script's command, in the game: the same answer from its own tables.
        with open(script, 'w', encoding='utf-8', newline='\n') as f:
            f.write('gamequests side --summary\ngamequests --rows\n')
        code, out, err = run('--level-script', script, wait=400)
        said = [json.loads(l[len('script: gamequests '):]) for l in out.splitlines() if l.startswith('script: gamequests {')]
        if len(said) != 2 or said[0].get('quests') != summary['side'] or said[0]['survey'] != b[0]['survey'] or 'error' not in said[1]:
            return f'the script\'s gamequests: {said} {out[-400:]} {err[-300:]}'
        return None
    finally:
        if os.path.exists(script):
            os.remove(script)


PY_DRIVERS['gamequests'] = game_quests
SCENARIOS.append(("the game's quests (roadmap part 125): --level-game-quests lists the game's own quests from the disc's quest rows, each with its steps and their kinds, its flags, "
                  "areas, worlds, characters and joins, then the survey and what isn't known; checked for the answer's shape (fields, kinds, flags, chains joined, counts), "
                  "the story and side filters, a word of a name, the summary alone, the text form, a refused word, and the script's gamequests",
                  "this build's own level tools (docs/EDITOR-ROADMAP.md part 125), from SPEC-0049 Quest rows and SPEC-0058 (the game's quests read at run time)", 0, 0, ['--py', 'gamequests'], {'NEOPETS_LEVELS_DIR': GAME_QUESTS}, None))


# Part 125, quest templates across worlds: a test campaign of four worlds made with the tools (two villages and a farm
# joined by doors, and a high meadow no door leads to), then the five quest templates that come with the game made
# over it with their defaults (--level-make NAME campaign), each written into the worlds its parts are in and finished
# by the solver, the opening quest's way leading into the meadow; an errand of the user's own values in the text form,
# a reply made by the script's template make, and three refused makes (a template of pieces, a blank's value out of its
# range, a world the outline names outside the worlds given) with every file as it was.
QUEST_TEMPLATES = os.path.abspath(os.path.join(LEVELS, 'questtemplates'))
QT_OPS = {
    91000: [{'op': 'add', 'line': 'point 1 at 0 0 4'}, {'op': 'add', 'line': 'door 2 go 91001 1 touch at 30 0 0 size 2 4 6'}, {'op': 'add', 'line': 'door 3 go 91002 1 touch at -30 0 0 size 2 4 6'}],
    91001: [{'op': 'add', 'line': 'point 1 at 0 0 4'}, {'op': 'add', 'line': 'door 2 go 91000 1 touch at -30 0 0 size 2 4 6'}],
    91002: [{'op': 'add', 'line': 'point 1 at 0 0 4'}, {'op': 'add', 'line': 'door 2 go 91000 1 touch at 30 0 0 size 2 4 6'}],
    91003: [{'op': 'add', 'line': 'point 1 at 0 0 4'}],
}
QT_CAMPAIGN = 'neo-rs campaign 1\nname "Two villages and a meadow"\nworld 91000\nworld 91001\nworld 91002\nworld 91003\nstart 91000\n'
# Each template, its quest's default name, and the worlds it writes into with its defaults.
QT_MADE = [('errand', 'A basket to deliver', [91000, 91001]), ('gather', 'Starberries for the pie', [91000, 91001, 91002]),
           ('favours', 'One good turn', [91000, 91001, 91002]), ('opening', 'The shut way', [91000, 91001, 91003]), ('reply', 'Word from the wood', [91000, 91002])]
QT_SCRIPT = ('template make reply campaign with quest="A second answer" sender_name="Old Bram" receiver_name="Widow Fenn" home=91001 away=91002 gift=57 answer=58 pay=5' + chr(10)
             + 'template make fetch campaign' + chr(10))


def quest_templates(env):
    import json
    folder = env['NEOPETS_LEVELS_DIR']
    os.makedirs(folder, exist_ok=True)
    worlds = [91000, 91001, 91002, 91003]
    names = ['campaign.txt', 'catalog.txt', 'save.bin', 'save.bin.quests.txt', 'qt-script.txt']
    names += [f'{w}{e}' for w in worlds for e in ('.txt', '.land', '.map.png', '.map.txt')]

    def clean():
        for n in names:
            if os.path.exists(os.path.join(folder, n)):
                os.remove(os.path.join(folder, n))
        for w in worlds:
            remove_world_files_versions(folder, w)

    def run(*args, given=None, wait=600):
        r = subprocess.run([exe, *args], env=env, capture_output=True, text=True, errors='replace', input=given, stdin=None if given is not None else subprocess.DEVNULL, timeout=wait)
        return r.returncode, r.stdout, r.stderr

    def jl(out):
        return [json.loads(l) for l in out.splitlines() if l.startswith('{')]

    def texts():
        out = {}
        for w in worlds:
            with open(os.path.join(folder, f'{w}.txt'), encoding='utf-8') as f:
                out[w] = f.read()
        return out

    clean()
    try:
        # The four worlds, made and joined with the tools, and the campaign.
        for w, name in zip(worlds, ('East village', 'West village', 'Farm', 'High meadow')):
            code, out, err = run('--level-new', name)
            if code != 0 or out.split()[:1] != [str(w)]:
                return f'--level-new {name}: {code} {out[:200]} {err[-200:]}'
        for w in worlds:
            code, out, err = run('--level-op', str(w), '-', given=json.dumps(QT_OPS[w]))
            if code != 0:
                return f'--level-op {w}: {code} {[l for l in out.splitlines() if "error" in l][:2]} {err[-200:]}'
        with open(os.path.join(folder, 'campaign.txt'), 'w', encoding='utf-8', newline='\n') as f:
            f.write(QT_CAMPAIGN)
        code, out, err = run('--campaign-check')
        if code != 0 or '0 errors' not in out:
            return f'--campaign-check: {code} {out[-400:]} {err[-200:]}'
        # The list marks the five as quests across worlds.
        code, out, err = run('--level-templates', '--json')
        listed = {l.get('template'): l for l in jl(out)}
        if code != 0 or sorted(n for n, l in listed.items() if l.get('outline') is True) != QUEST_TEMPLATE_NAMES or any(not listed[n].get('blanks') or any(b.get('needed') for b in listed[n]['blanks']) for n in QUEST_TEMPLATE_NAMES):
            return f'--level-templates --json\'s quest templates: {code} {[listed.get(n) for n in QUEST_TEMPLATE_NAMES]} {err[-200:]}'
        # Each made over the campaign with its defaults: written into its worlds alone, and finished by the solver.
        for name, quest, into in QT_MADE:
            before = texts()
            code, out, err = run('--level-make', name, 'campaign', '--json', wait=900)
            lines = jl(out)
            head = lines[0] if lines else {}
            if code != 0 or head.get('template') != name or head.get('ok') is not True or head.get('worlds') != worlds or head.get('outline') != quest or head.get('home') != 91000 \
                    or head.get('written') is not True or head.get('errors') != 0 or head.get('finished') is not True or (name == 'errand' and head.get('all_finished') is not True):
                return f'--level-make {name} campaign: {code} {lines[:3]} {err[-300:]}'
            outline = lines[1] if len(lines) > 1 else {}
            if outline.get('ok') is not True or outline.get('home') != 91000 or not outline.get('files'):
                return f'--level-make {name} campaign, the outline\'s answer: {lines[1:3]}'
            after = texts()
            changed = [w for w in worlds if after[w] != before[w]]
            if changed != into or f'"{quest}"' not in after[91000] or any(not after[w].startswith(before[w].rstrip('\n')) for w in worlds):
                return f'--level-make {name} campaign changed {changed}, not {into} (or a world\'s own lines): {after}'
        made = texts()
        if 'exit 91003 0' not in made[91000] or 'door ' not in made[91003] or 'go 91000 0' not in made[91003]:
            return f'the opening quest\'s way into the meadow and back: {made[91000][-600:]} {made[91003]}'
        # Refused: a template of pieces over the campaign, a blank's value out of its range, and a world the outline
        # names that isn't one of those given (the outline's refusal, with its world); every file as it was.
        for args, want in ((['fetch', 'campaign'], lambda ls: 'puts pieces into one world' in ls[0].get('error', '')),
                           (['errand', 'campaign', 'with', 'home=5'], lambda ls: any(l.get('blank') == 'home' and l.get('fix') for l in ls)),
                           (['errand', '91000,91002', 'with', 'away=91001', 'quest=Nowhere', 'sender_name=Nobody', 'receiver_name=No one'], lambda ls: any(l.get('world') == 91001 and l.get('part') and l.get('fix') for l in ls) and any(l.get('outline') == 'Nowhere' and l.get('ok') is False for l in ls))):
            code, out, err = run('--level-make', *args, '--json', wait=900)
            lines = jl(out)
            if code != 1 or not lines or not want(lines) or lines[-1].get('ok') is not False or lines[-1].get('written') is not False or lines[-1].get('template') != args[0]:
                return f'--level-make {" ".join(args)} refused: {code} {lines} {err[-300:]}'
            if texts() != made:
                return f'the refused --level-make {" ".join(args)} changed a file'
        # An errand of the user's own, given in the farm and taken to the west village, in the text form.
        code, out, err = run('--level-make', 'errand', 'campaign', 'with', 'quest=Wool for the loom', 'sender_name=Farmer Ash', 'receiver_name=Old Wenna', 'home=91002', 'away=91001', 'thing=147', 'pay=15', wait=900)
        if code != 0 or 'template errand made the quest "Wool for the loom" across worlds [91000,91001,91002,91003] (its line in world 91002), and it can be finished' not in out or 'pay=15' not in out:
            return f'--level-make errand with values, as text: {code} {out[:800]} {err[-300:]}'
        # The script's template make: a second reply, and a template of pieces over the campaign refused.
        with open(os.path.join(folder, 'qt-script.txt'), 'w', encoding='utf-8', newline='\n') as f:
            f.write(QT_SCRIPT)
        code, out, err = run('--level-script', os.path.join(folder, 'qt-script.txt'), wait=900)
        said = [json.loads(l[len('script: template '):]) for l in out.splitlines() if l.startswith('script: template {')]
        if not any(x.get('template') == 'reply' and x.get('ok') is True and x.get('outline') == 'A second answer' and x.get('home') == 91001 and x.get('finished') is True for x in said) \
                or not any(x.get('template') == 'fetch' and x.get('ok') is False for x in said):
            return f'the script\'s template make: {said} {out[-400:]} {err[-300:]}'
        # The solver across the campaign: every quest finished (each its own way: one way through all seven together is a
        # search that stops at its bound first; with seven quests in four worlds each quest's own search needs a bound
        # above the 100000 states it takes by default); the campaign checks.
        code, out, err = run('--level-solve', 'campaign', '--json', '--most', '1000000', wait=1500)
        a = jl(out)
        done = {x.get('quest'): x.get('done') for x in a if x.get('quest')}
        quests = [q for _, q, _ in QT_MADE] + ['Wool for the loom', 'A second answer']
        if not a or any(done.get(q) is not True for q in quests):
            return f'--level-solve campaign: {code} {done} {out[:600]} {err[-200:]}'
        code, out, err = run('--campaign-check')
        if code != 0 or '0 errors' not in out:
            return f'--campaign-check after the quests: {code} {out[-400:]} {err[-200:]}'
        return None
    finally:
        clean()


PY_DRIVERS['questtemplates'] = quest_templates
SCENARIOS.append(("quest templates across worlds (roadmap part 125): a test campaign of four worlds (two villages and a farm joined by doors, a meadow no door leads to); "
                  "the five quest templates that come with the game (errand, gather, favours, opening, reply) listed as outlines and each made over it with its defaults, "
                  "written into its worlds alone and finished by the solver (the opening quest's way into the meadow); an errand with the user's values in the text form, "
                  "a reply by the script's template make; a template of pieces, a value out of range and a world outside those given refused with every file as it was",
                  "this build's own level tools (docs/EDITOR-ROADMAP.md part 125; the quests' shapes from part 125's survey of SPEC-0049's quest rows)", 0, 0, ['--py', 'questtemplates'], {'NEOPETS_LEVELS_DIR': QUEST_TEMPLATES}, None))


def online_chat(env):
    """Text chat online (docs/MULTIPLAYER.md, Text chat): a host and two joiners on this computer in hidden windows over
    127.0.0.1. Player 3 says a line as it can, player 2 once it has heard one, the host once it has heard two; each window
    shows each of the three lines once, in that order, under the right player (the joiners' lines passed on by the host).
    Player 3's box is open in its picture (private/shots/chat_p3.png, 90 s after it starts) with the three lines over it.
    The logs are private/shots/chat_host.log, chat_p2.log and chat_p3.log."""
    import time
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    port = '47858'
    names = ['host', 'p2', 'p3']
    logs = [os.path.join('private', 'shots', f'chat_{n}.log') for n in names]
    common = dict(env, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_TRACE_CHAT='1', NEOPETS_NET_PORT=port)
    join = '127.0.0.1:' + port
    runs = [(['--play', '--pack', '909'], 170, dict(NEOPETS_NET_HOST='1', NEOPETS_CHAT_SAY='0:hi from one', NEOPETS_CHAT_AFTER='2', **STILL)),
            (['--play', '--title'], 150, dict(NEOPETS_NET_JOIN=join, NEOPETS_CHAT_SAY='0:hello from two', NEOPETS_CHAT_AFTER='1')),
            (['--play', '--title'], 90, dict(NEOPETS_NET_JOIN=join, NEOPETS_CHAT_SAY='0:hi from three', NEOPETS_CHAT_TYPE='typing a reply'))]
    procs = []

    def read(k):
        return open(logs[k], encoding='utf-8', errors='replace').read()

    def wait(k, text, limit):
        end = time.time() + limit
        while time.time() < end and procs[k].poll() is None and text not in read(k):
            time.sleep(1)
        return text in read(k)

    try:
        for k, (args, at, extra) in enumerate(runs):
            with open(logs[k], 'w') as f:
                shot = os.path.join('private', 'shots', f'chat_{names[k]}.png')
                procs.append(subprocess.Popen([exe, *args, '--screenshot', shot, '--screenshot-at', str(at)], stdout=f, stderr=subprocess.STDOUT,
                                              stdin=subprocess.DEVNULL, env=dict(common, **extra)))
            # The host hosting before player 2 joins, and player 2 welcomed before player 3 (so the seats go in order).
            if k < 2 and not wait(k, 'net: hosting' if k == 0 else 'net: welcome', 240):
                return f'{names[k]} never got going'
        for p in procs[::-1]:
            p.wait(timeout=400)
    finally:
        # Only the windows started here are ended (other copies of the game may be running).
        for p in procs:
            if p.poll() is None:
                p.kill()
    lines = ['P3: hi from three', 'P2: hello from two', 'P1: hi from one']
    for k, who in enumerate(['the host', 'player 2', 'player 3']):
        text = read(k)
        if 'panicked' in text:
            return f'{who} panicked'
        at = []
        for line in lines:
            n = text.count('CHAT ' + line + '\n')
            if n != 1:
                return f'{who} showed "{line}" {n} times'
            at.append(text.index('CHAT ' + line))
        if at != sorted(at):
            return f'{who} showed the lines out of order'
    return None


PY_DRIVERS['chat'] = online_chat
SCENARIOS.append(("online chat: a host and two joiners on one computer each show the three players' lines once, in order, under the right numbers, "
                  "the joiners' lines passed on by the host (2026-12-15)",
                  "this build's own (docs/MULTIPLAYER.md, Text chat; net/mod.rs chat messages, chat.rs)", 0, 909, ['--py', 'chat'], {}, None))



def chat_alone(env):
    """Text chat while hosting with no one in (the user: "I pressed y and it didnt open any chat when I was hosting a
    game"): a host on its own in a hidden window gets the Chat key (Y), "hi there" and Enter as the window's own key
    events 40 s after it starts (NEOPETS_CHAT_KEYS), so the key goes the way a player's does. The line shows once as
    player 1's. At 45 s it opens the box again and types "ok"; the picture at 50 s (private/shots/chat_alone.png) shows
    the line, the box and its "No one has joined yet" note. The log is private/shots/chat_alone.log."""
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    log = os.path.join('private', 'shots', 'chat_alone.log')
    shot = os.path.join('private', 'shots', 'chat_alone.png')
    e = dict(env, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_TRACE_CHAT='1', NEOPETS_NET_PORT='47859', NEOPETS_NET_HOST='1',
             NEOPETS_CHAT_KEYS='40:Y,h,i,Space,t,h,e,r,e,Enter;45:Y,o,k', **STILL)
    with open(log, 'w') as f:
        p = subprocess.Popen([exe, '--play', '--pack', '909', '--screenshot', shot, '--screenshot-at', '50'], stdout=f, stderr=subprocess.STDOUT,
                             stdin=subprocess.DEVNULL, env=e)
        try:
            p.wait(timeout=300)
        finally:
            # Only the window started here is ended.
            if p.poll() is None:
                p.kill()
    text = open(log, encoding='utf-8', errors='replace').read()
    if 'panicked' in text:
        return 'the host panicked'
    if 'net: hosting' not in text:
        return 'it never hosted'
    n = text.count('CHAT P1: hi there\n')
    return None if n == 1 else f'"P1: hi there" showed {n} times'


PY_DRIVERS['chat_alone'] = chat_alone
SCENARIOS.append(("online chat alone: hosting with no one in, the Chat key (Y) opens the box and the typed line shows as player 1's (2026-12-15)",
                  "this build's own (docs/MULTIPLAYER.md, Text chat; chat.rs; the user: \"I pressed y and it didnt open any chat when I was hosting a game\")",
                  0, 909, ['--py', 'chat_alone'], {}, None))

def menus_online(env):
    """Menus set to Keep playing online (user reports 432 and 433): a host and a joiner on this computer in hidden
    windows. The host opens its pause menu on play tick 600 and the joiner its own on its tick 600; both menus stay
    open. The host's world goes on under its menu (its ticks reach 3000, where its picture private/shots/menus_host.png
    is taken: the menu over the world, no talk box over the menu), the joiner keeps following it under its own (its
    ticks pass 1500), and the joiner is never told the host paused. The logs are private/shots/menus_host.log and
    menus_join.log."""
    import time
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    port = '47860'
    logs = [os.path.join('private', 'shots', f'menus_{n}.log') for n in ('host', 'join')]
    common = dict(env, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_NET_PORT=port, NEOPETS_COOP_KEEP='1', NEOPETS_TRACE_ARMS='1')
    procs = []
    try:
        with open(logs[0], 'w') as f:
            procs.append(subprocess.Popen([exe, '--play', '--pack', '909', '--screenshot', os.path.join('private', 'shots', 'menus_host.png'), '--screenshot-at', '170'],
                                          stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                          env=dict(common, NEOPETS_NET_HOST='1', NEOPETS_TRACE_PAGE='pause@600', NEOPETS_SHOT_TICK='3000', **STILL)))
        end = time.time() + 240
        while time.time() < end and procs[0].poll() is None and 'net: hosting' not in open(logs[0], encoding='utf-8', errors='replace').read():
            time.sleep(1)
        with open(logs[1], 'w') as f:
            procs.append(subprocess.Popen([exe, '--play', '--title', '--screenshot', os.path.join('private', 'shots', 'menus_join.png'), '--screenshot-at', '150'],
                                          stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                          env=dict(common, NEOPETS_NET_JOIN='127.0.0.1:' + port, NEOPETS_TRACE_PAGE='pause@600')))
        for p in procs[::-1]:
            p.wait(timeout=400)
    finally:
        # Only the windows started here are ended (other copies of the game may be running).
        for p in procs:
            if p.poll() is None:
                p.kill()
    host, join = (open(l, encoding='utf-8', errors='replace').read() for l in logs)
    if 'panicked' in host + join:
        return 'a window panicked'
    last = lambda text: max([int(t) for t in re.findall(r'^ARMS (\d+) p1 ', text, re.M)] or [0])
    if last(host) < 2900:
        return f"the host's world stopped under its menu (last tick {last(host)})"
    if last(join) < 1500:
        return f"the joiner stopped following under its menu (last tick {last(join)})"
    if re.search(r"(the host's|the other side's) page is now 1", join):
        return 'the joiner was told the host paused'
    return None


PY_DRIVERS['menus_online'] = menus_online
SCENARIOS.append(("bug reports 432 and 433: online with Menus set to Keep playing, the host's pause menu and the joiner's leave the game going",
                  "this build's own option (docs/MULTIPLAYER.md, Menus; coop.rs live_page)", 0, 909, ['--py', 'menus_online'], {}, None))

def online_pair(name, port, host_env, join_env, host_args=(), join_args=(), wait=400, pack='934'):
    """A host (934: no talk box at the start, which 909 has) and a joiner on this computer in hidden windows, each with its own settings; the logs
    private/shots/NAME_host.log and NAME_join.log, returned as text. The host is started first and the joiner once it
    hosts; only the windows started here are ended."""
    import time
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    logs = [os.path.join('private', 'shots', f'{name}_{n}.log') for n in ('host', 'join')]
    common = dict(NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_NET_PORT=port)
    procs = []
    try:
        with open(logs[0], 'w') as f:
            procs.append(subprocess.Popen([exe, '--play', '--pack', pack, *host_args], stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                          env=dict(common, NEOPETS_NET_HOST='1', **host_env)))
        end = time.time() + 240
        while time.time() < end and procs[0].poll() is None and 'net: hosting' not in open(logs[0], encoding='utf-8', errors='replace').read():
            time.sleep(1)
        with open(logs[1], 'w') as f:
            procs.append(subprocess.Popen([exe, '--play', '--title', *join_args], stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                          env=dict(common, NEOPETS_NET_JOIN='127.0.0.1:' + port, **join_env)))
        for p in procs[::-1]:
            p.wait(timeout=wait)
    finally:
        for p in procs:
            if p.poll() is None:
                p.kill()
    return [open(l, encoding='utf-8', errors='replace').read() for l in logs]


def joiner_menus(env):
    """Online with Menus set to Keep playing, a joiner's own menus (user reports 437 to 439: "as a joiner I can open my menu
    and still walk around. I can not close the pause menu unless I press resume game", "I can't even close my inventory
    either", "only if I use my mouse and click on exit"). The joiner's keys are pressed as its window's own keyboard events
    (NEOPETS_CHAT_KEYS): Tab (Start) opens the item screen, W is held for 3 seconds, Tab closes it; Esc (Select) opens the
    pause menu, W is held again, T (Triangle) closes it; then W is held with no page open, which must walk the hero, and
    Tab opens and closes the item screen once more. Each page must open and close by its key, and the joiner's hero
    must stand while each is open (NEOPETS_TRACE_PAGES gives its place as each page opens and closes). In world 934: the
    farm (909) starts with a talk box up, which takes the keys. With NEOPETS_NET_OWN_MENU=0 the old rule comes back: the
    item screen never closes. The logs are private/shots/joiner_menus_host.log and joiner_menus_join.log."""
    host, join = online_pair('joiner_menus', '47862', dict(env, NEOPETS_COOP_KEEP='1', NEOPETS_SHOT_TICK='4200', **STILL),
                             dict(env, NEOPETS_COOP_KEEP='1', NEOPETS_BACKGROUND_INPUT='1', NEOPETS_TRACE_PAGES='1',
                                  NEOPETS_CHAT_KEYS='45:Tab;46:W+;49:W-;50:Tab;53:Escape;54:W+;57:W-;58:T;60:W+;62:W-;63:Tab;64:Tab'),
                             host_args=('--screenshot', os.path.join('private', 'shots', 'joiner_menus_host.png'), '--screenshot-at', '120'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'joiner_menus_join.png'), '--screenshot-at', '70'))
    if 'panicked' in host + join:
        return 'a window panicked'
    pages = [(int(a), int(b), m) for a, b, m in re.findall(r'^PAGES tick \d+ page (\d+) -> (\d+) live \w+ own at Some\(\[([^\]]*)\]\)', join, re.M)]
    at = lambda m: [float(v) for v in m.split(',')]
    moved = lambda a, b: math.hypot(at(a)[0] - at(b)[0], at(a)[2] - at(b)[2])
    play = 9
    # The pause page, then an item page: each opened from play and closed back to it.
    opened = [k for k, (a, b, _) in enumerate(pages) if a == play and b != play]
    if not opened:
        return f'the joiner opened no page ({pages})'
    for n, k in enumerate(opened[:2]):
        close = next((j for j in range(k + 1, len(pages)) if pages[j][1] == play), None)
        if close is None:
            return f"the joiner's page {pages[k][1]} (opened on its key) did not close by its key ({pages[k:]})"
        if moved(pages[k][2], pages[close][2]) > 0.3:
            return f"the joiner's hero moved {moved(pages[k][2], pages[close][2]):.1f} with its page {pages[k][1]} open"
    if len(opened) < 3:
        return f'the joiner opened only {len(opened)} pages ({pages})'
    # W held with no page open walks the hero (so the keys do reach play): from the second page's close to the third's open.
    second_close = next(j for j in range(opened[1] + 1, len(pages)) if pages[j][1] == play)
    if moved(pages[second_close][2], pages[opened[2]][2]) < 1.0:
        return f"W held with no page open did not walk the joiner's hero ({pages[second_close][2]} to {pages[opened[2]][2]})"
    return None


PY_DRIVERS['joiner_menus'] = joiner_menus


def joiner_panels(env):
    """Online, the joiner's own quick item panel (found by the multiplayer sweep, scripts/mp_sweep.py): the joiner's
    window gets Up (opens its quick panel), Left and Space as its own keyboard events, from its play tick 240 (its own
    moves are its own from tick 150). Its own open panel must take Left (no map page; the map shortcut looked at the
    host's player 1's panels) and Space (it uses the item; no jump drawn on the joiner, the host's copy never jumped).
    NEOPETS_TRACE_SELF gives the joiner's drawn player every 5 ticks. With NEOPETS_NET_OWN_PANELS=0 and
    NEOPETS_NET_PREDICT_PANELS=0 the old rules come back."""
    host, join = online_pair('joiner_panels', '47863', dict(env, NEOPETS_COOP_KEEP='1', NEOPETS_TRACE_SELF='5', **STILL),
                             dict(env, NEOPETS_COOP_KEEP='1', NEOPETS_BACKGROUND_INPUT='1', NEOPETS_TRACE_PAGES='1', NEOPETS_TRACE_SELF='5',
                                  NEOPETS_KEYS_FROM_PLAY='240', NEOPETS_CHAT_KEYS='1:Up;2:Left;3:Space'),
                             host_args=('--screenshot', os.path.join('private', 'shots', 'joiner_panels_host.png'), '--screenshot-at', '110'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'joiner_panels_join.png'), '--screenshot-at', '75'))
    if 'panicked' in host + join:
        return 'a window panicked'
    keys = re.findall(r'^KEY tick (\d+) (\w+) (\w+)', join, re.M)
    if len(keys) < 6:
        return f'the joiner pressed {len(keys)} of 6 key events ({keys})'
    first, space = int(keys[0][0]), int(keys[4][0])
    rows = [(int(t), int(s), p) for t, s, p in re.findall(r'^SELF join tick (\d+) P2 at \([^)]*\) state (\d+) .* panels (\d\d)(?: words .*)?$', join, re.M) if int(t) >= first]
    before = [p for t, _, p in rows if t < space]
    if not before or before[-1][0] != '1':
        return f"the joiner's quick panel was not open when Space was pressed (tick {space}; panels {before[-3:]})"
    jumped = [t for t, s, _ in rows if s in (7, 8, 9, 10)]
    if jumped:
        return f"the joiner drew its hero jumping on ticks {jumped[:6]} with its own quick panel open"
    pages = [(int(t), a, b) for t, a, b in re.findall(r'^PAGES tick (\d+) page (\d+) -> (\d+)', join, re.M) if int(t) >= first]
    if pages:
        return f"a page opened on the joiner ({pages}): Left in its own open quick panel opened the map"
    return None


PY_DRIVERS['joiner_panels'] = joiner_panels
SCENARIOS.append(("multiplayer sweep: online, the joiner's own open quick panel takes Space (no jump drawn) and Left (no map page)",
                  "this build's own (docs/MULTIPLAYER.md; main.rs map shortcut, play.rs predict_step)", 0, 934, ['--py', 'joiner_panels'], {}, None))


def joiner_added_enemies(env):
    """Online in a level of the user's with three added enemies of one record (found by the multiplayer sweep round 2,
    scripts/mp_sweep.py): every added character of one record had the same key online (its world, the added slot and
    its record), so a joiner drew all three where the host's first stood and its Strafe lock-on arrow stayed over that
    one. An added character's key is now its added number (play.rs `net_ordinals`). The host stands still with the
    Strafe lock-on mod on; the joiner's window presses Z (L2) from its play tick 240, lets go and presses it again
    quickly (the next enemy), twice. Each window prints its standing enemies every 60 ticks (NEOPETS_TRACE_CHARS) and
    the joiner its own player's lock (NEOPETS_TRACE_SELF). The joiner's three must stand apart, each where one of the
    host's stands, and its lock must move."""
    host, join = online_pair('joiner_added', '47864', dict(env, NEOPETS_LOCK_ON='1', NEOPETS_TRACE_SELF='5', NEOPETS_TRACE_CHARS='every:60', **STILL),
                             dict(env, NEOPETS_BACKGROUND_INPUT='1', NEOPETS_TRACE_CHARS='every:60', NEOPETS_TRACE_SELF='5',
                                  NEOPETS_KEYS_FROM_PLAY='240', NEOPETS_CHAT_KEYS='1:Z+;2:Z-;2.3:Z+;3.3:Z-;3.6:Z+;4.6:Z-'),
                             host_args=('--screenshot', os.path.join('private', 'shots', 'joiner_added_host.png'), '--screenshot-at', '70'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'joiner_added_join.png'), '--screenshot-at', '45'), pack='909', wait=120)
    if 'panicked' in host + join:
        return 'a window panicked'

    def standing(text):
        blocks, cur = [], None
        for line in text.splitlines():
            if line.startswith('CHARS tick'):
                cur = []
                blocks.append(cur)
            m = re.match(r'^\s+char .*? \d+ entity .* at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) inactive false .* enemy true .* dead false', line)
            if m and cur is not None:
                cur.append((float(m.group(1)), float(m.group(3))))
        return [b for b in blocks if b]
    hb, jb = standing(host), standing(join)
    if not hb or not jb:
        return f'no enemies traced (host {len(hb)} blocks, joiner {len(jb)})'
    last = jb[-1]
    if len(last) != 3:
        return f'the joiner drew {len(last)} enemies, not 3 ({last})'
    if len({(round(x), round(z)) for x, z in last}) < 3:
        return f'the joiner drew its three enemies in fewer than three places ({last}): the old shared key'
    # The two windows' ticks differ: the host's moment nearest the joiner's last.
    off = min(max(min(math.hypot(x - a, z - b) for a, b in h) for x, z in last) for h in hb if len(h) == 3)
    if off > 1.0:
        return f"a joiner's enemy stood {off:.1f} from every one of the host's at any moment ({last})"
    targets = [t for t in re.findall(r'^SELF join tick \d+ P2 at .* target (Some\(\d+\)) panels', join, re.M)]
    if len(set(targets)) < 2:
        return f"the joiner's lock never moved to another enemy ({sorted(set(targets))})"
    return None


PY_DRIVERS['joiner_added'] = joiner_added_enemies
SCENARIOS.append(("multiplayer sweep: online in a level with three added enemies of one record, the joiner draws each where the host has it and its lock moves on a second press",
                  "this build's own (docs/MULTIPLAYER.md; play.rs net_ordinals, net/sync.rs)", 0, 909, ['--py', 'joiner_added'],
                  {'NEOPETS_LEVELS_DIR': os.path.abspath(os.path.join(LEVELS, 'lockon'))}, None))
SCENARIOS.append(("bug reports 437 to 439: online, the joiner's own keys open and close its pause menu and item screen, and its hero stands while one is open",
                  "this build's own option (docs/MULTIPLAYER.md, Menus; coop.rs own_page)", 0, 934, ['--py', 'joiner_menus'], {}, None))

def sweep_pair(case, env):
    """The multiplayer sweep's case `case` (scripts/mp_sweep.py) as a host and a joiner on this computer, in hidden
    windows: its logs private/sweep/CASE_host.log and CASE_join.log as text, and the sweep module. The old-rule switches
    NEOPETS_COOP_LEVEL, NEOPETS_NET_ADDED_KEYS, NEOPETS_NET_CAPTIONS, NEOPETS_NET_HOUSES, NEOPETS_NET_SWITCH, NEOPETS_COOP_TARGET, NEOPETS_NET_P1_SWITCH, NEOPETS_PARKED_OUTFIT,
    NEOPETS_NET_SHOWCASE, NEOPETS_COOP_TALK_OWN, NEOPETS_COOP_TALK_SOUND and NEOPETS_NET_PREDICT_GESTURE go to both windows when set."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import mp_sweep
    mp_sweep.write_levels()
    add = {k: env[k] for k in ('NEOPETS_COOP_LEVEL', 'NEOPETS_NET_ADDED_KEYS', 'NEOPETS_NET_CAPTIONS', 'NEOPETS_NET_HOUSES', 'NEOPETS_NET_SWITCH', 'NEOPETS_COOP_TARGET',
                               'NEOPETS_NET_P1_SWITCH', 'NEOPETS_PARKED_OUTFIT', 'NEOPETS_NET_SHOWCASE', 'NEOPETS_COOP_TALK_OWN', 'NEOPETS_COOP_TALK_SOUND',
                               'NEOPETS_NET_PREDICT_GESTURE') if k in env}
    mp_sweep.run(exe, case, 'pair', add)
    read = lambda w: open(os.path.join(mp_sweep.OUT, f'{case}_{w}.log'), encoding='utf-8', errors='replace').read()
    return mp_sweep, read('host'), read('join')


def sweep_last(text, what):
    """The last SELF head's world, np or items in a log (in the order written: a joiner's ticks start again after a
    welcome)."""
    heads = re.findall(r'^SELF \w+ tick \d+ world (\d+) np (-?\d+) items (\d+)', re.compile(r"\x1b\[[0-9;]*m").sub('', text), re.M)
    return int(heads[-1][('world', 'np', 'items').index(what)]) if heads else None


def sweep_level_pieces(case):
    """Online in a level of the user's (multiplayer sweep round 2, 2026-12-15): the level editor's pieces answered player 1
    only, so a joiner (and a split-screen player 2) couldn't buy, open a chest or take a door, a hazard never hurt it, a
    spawner didn't start for it, and the enemies a spawner made never showed on a joiner. Each check runs the sweep's
    case of that name as a host and a joiner (the joiner's keys; the host stands still) and looks at the outcome.
    NEOPETS_COOP_LEVEL=0 brings the old rule back for the pieces, NEOPETS_NET_ADDED_KEYS=0 for the spawned enemies."""
    def drive(env):
        m, host, join = sweep_pair(case, env)
        if 'panicked' in host + join:
            return 'a window panicked'
        if case == 'shop':
            np = (sweep_last(host, 'np'), sweep_last(join, 'np'))
            # Its presses buy both of the stock of 2, as one window's do (the level's event gives 200).
            return None if np == (140, 140) else f"player 2's Squares at the item for 30 (stock 2) left the Neopoints at {np} (host, joiner), not 140 of 200"
        if case == 'chest':
            np = (sweep_last(host, 'np'), sweep_last(join, 'np'))
            return None if np == (50, 50) else f"player 2's Square at the user's chest of 50 Neopoints left them at {np} (host, joiner)"
        if case == 'door':
            w = (sweep_last(host, 'world'), sweep_last(join, 'world'))
            return None if w == (91000, 91001) else f"with Doors take Only you, player 2's door left the worlds at {w} (host, joiner), not (91000, 91001)"
        if case == 'door_both':
            w = (sweep_last(host, 'world'), sweep_last(join, 'world'))
            return None if w == (91001, 91001) else f"with Doors take Both, player 2's door left the worlds at {w} (host, joiner), not both 91001"
        if case == 'down':
            rows = m.parse(os.path.join(m.OUT, 'down_host.log'))[1].get('P2', [])
            low = min((r['hp'] for r in rows), default=150)
            fell = any(r['state'] in (16, 17) for r in rows)
            over = any(p[2] == 23 for p in m.parse(os.path.join(m.OUT, 'down_host.log'))[3])
            if low >= 150 or not fell:
                return f'the hazard never took player 2 down (its lowest health {low}, went down {fell})'
            return 'player 2 going down ended the host\'s game' if over else None
        if case == 'spawner':
            hb, jb = m.chars(os.path.join(m.OUT, 'spawner_host.log')), m.chars(os.path.join(m.OUT, 'spawner_join.log'))
            hmax, jmax = max((len(v) for v in hb.values()), default=0), max((len(v) for v in jb.values()), default=0)
            if hmax == 0:
                return "player 2 walked into the spawner's area and the host made no enemies"
            if jmax == 0:
                return f'the host made {hmax} enemies and the joiner drew none'
            # Each of the joiner's, at the host's moment nearest it: within 1.5 of one of the host's.
            full = [v for v in jb.values() if v]
            off = max(min(max(min(math.hypot(a[0] - b[0], a[2] - b[2]) for _, b in h) for _, a in v) for h in hb.values() if h) for v in full)
            return None if off <= 1.5 else f"a joiner's spawned enemy stood {off:.1f} from every one of the host's"
        if case in ('plate', 'statue', 'press', 'near'):
            # Round 3: each piece's event gives 10 when player 2 works it (the host's player stands away from it).
            np = (sweep_last(host, 'np'), sweep_last(join, 'np'))
            return None if np == (10, 10) else f"player 2 at the {case} left the Neopoints at {np} (host, joiner), not 10"
        if case == 'dig':
            # Round 6: player 2 standing on a dig site with its map; player 1 is brought over to dig up 30.
            np = (sweep_last(host, 'np'), sweep_last(join, 'np'))
            return None if np == (30, 30) else f"player 2 on the dig site left the Neopoints at {np} (host, joiner), not 30"
        if case == 'boss':
            # Round 6: player 2 coming within a boss's reach starts its fight (Juppie's, in 1217) for both.
            w = (sweep_last(host, 'world'), sweep_last(join, 'world'))
            return None if w == (1217, 1217) else f"player 2 near the boss left the worlds at {w} (host, joiner), not the fight's 1217"
        if case == 'heroev':
            # Round 8: event areas player 2 walks into whose actions act on the hero: hurt 40, heal 20, drop on a point
            # 30 along the lane. They are player 2's (before, player 1 lost and gained the health and was dropped).
            rows = m.parse(os.path.join(m.OUT, 'heroev_host.log'))[1]
            p1, p2 = rows.get('P1', []), rows.get('P2', [])
            if not p1 or not p2:
                return 'no player lines on the host'
            hp = (min(r['hp'] for r in p2), p2[-1]['hp'], min(r['hp'] for r in p1))
            far = (max(r['at'][2] for r in p1), p2[-1]['at'][2])
            ok = hp == (110, 130, 150) and far[0] < 2.0 and far[1] > 28.0
            return None if ok else f"player 2's hurt, heal and drop: lowest and last health of player 2 and lowest of player 1 {hp} (not (110, 130, 150)), farthest player 1 and last player 2 along the lane {far} (not under 2 and past 28)"
        if case in ('hitev', 'pressev'):
            # Round 9: player 2's blow at a hit area, or its Square in a press area, whose action hurts the hero: player
            # 2 is hurt (30, 25), not player 1 (before, player 1 was).
            rows = m.parse(os.path.join(m.OUT, f'{case}_host.log'))[1]
            p1, p2 = rows.get('P1', []), rows.get('P2', [])
            if not p1 or not p2:
                return 'no player lines on the host'
            hp = (min(r['hp'] for r in p2), min(r['hp'] for r in p1))
            want = (120 if case == 'hitev' else 125, 150)
            return None if hp == want else f"player 2's {case}: lowest health of player 2 and player 1 {hp}, not {want}"
        if case == 'defeat':
            # Round 13: a skeleton player 2 strikes down (one-hit kills) runs the world's defeat event on player 2, who
            # is dropped on point 5 at (4, 20), and player 1 stays at the middle (before, player 1 was dropped there).
            rows = m.parse(os.path.join(m.OUT, 'defeat_host.log'))[1]
            p1, p2 = rows.get('P1', []), rows.get('P2', [])
            if not p1 or not p2:
                return 'no player lines on the host'
            a, b = p2[-1]['at'], p1[-1]['at']
            ok = abs(a[0] - 4.0) < 0.5 and abs(a[2] - 20.0) < 0.5 and math.hypot(b[0], b[2]) < 1.0
            return None if ok else f"player 2's kill: player 2 last at ({a[0]:.1f}, {a[2]:.1f}) (not point 5 at (4, 20)), player 1 at ({b[0]:.1f}, {b[2]:.1f}) (not the middle)"
        if case == 'poison':
            # Round 13: a Poison Spyder that comes up as player 2 walks near bites player 2 again and again, as it bites
            # one hero alone (it waits out the hero's flinch), while player 1 stands about 20 behind (before, after each
            # bite it turned to player 1, which wasn't flinching: player 2 lost 11, player 1 59, with player 1 9 off).
            # The character trace's aim (every 10 ticks): none on player 1 while player 2, up, is the nearer.
            path = os.path.join(m.OUT, 'poison_host.log')
            rows = m.parse(path)[1]
            p1, p2 = rows.get('P1', []), rows.get('P2', [])
            if not p1 or not p2:
                return 'no player lines on the host'
            at = {k: {r['t']: r for r in rs} for k, rs in (('P1', p1), ('P2', p2))}
            t, aims, wrong = None, 0, []
            for line in open(path, encoding='utf-8', errors='replace'):
                g = re.match(r'^CHARS tick (\d+)', line)
                if g:
                    t = int(g.group(1))
                    continue
                g = re.match(r'^\s+char Poison Spyder \d+ .* at \(([-\d.]+), [-\d.]+, ([-\d.]+)\) .* state (\d+) .* dead false aims P(\d)', line)
                if not g or t not in at['P1'] or t not in at['P2'] or g.group(3) == '8':
                    continue
                s = (float(g.group(1)), float(g.group(2)))
                d = {k: math.hypot(at[k][t]['at'][0] - s[0], at[k][t]['at'][2] - s[1]) for k in at}
                aims += 1
                # Player 2 down (state 16) is passed over; flinching (17) it is still the one.
                if g.group(4) == '1' and d['P2'] < d['P1'] and at['P2'][t]['state'] != 16:
                    wrong.append(t)
            lost = 150 - min(r['hp'] for r in p2)
            # (How much he loses varies: it circles for a while between bites, SPEC-0038 Behavior 51 item 7.)
            other = 150 - min(r['hp'] for r in p1)
            ok = aims >= 20 and not wrong and lost > 0 and other == 0
            return None if ok else f"the Spyder up on {aims} samples: aimed at player 1 while player 2 was nearer on ticks {wrong[:5]} (none wanted); player 2 lost {lost} (some wanted), player 1 {other} (none wanted)"
        if case in ('useitem', 'p1died'):
            # Round 12 (round 11's fixes where it didn't look): useitem, the joiner's item screen using item 51 (its
            # command), whose `used ... instead` event hurts 20, hurts player 2 and not player 1; p1died, the host's player
            # 1 killed by a hazard while player 2 is up is spared by the world's `died spare` event, healed and dropped on
            # point 5 at (4, 20), not down.
            rows = m.parse(os.path.join(m.OUT, f'{case}_host.log'))[1]
            p1, p2 = rows.get('P1', []), rows.get('P2', [])
            if not p1 or not p2:
                return 'no player lines on the host'
            if case == 'useitem':
                hp = (min(r['hp'] for r in p2), min(r['hp'] for r in p1))
                return None if hp == (130, 150) else f"player 2's item-screen use: lowest health of player 2 and player 1 {hp}, not (130, 150)"
            down = [r['t'] for r in p1 if r['state'] in (16, 17)]
            last = p1[-1]['at']
            ok = not down and abs(last[0] - 4.0) < 0.5 and abs(last[2] - 20.0) < 0.5
            return None if ok else f"player 1 killed with player 2 up: down on ticks {down[:3]} (none wanted), last at ({last[0]:.1f}, {last[2]:.1f}) (not point 5 at (4, 20))"
        if case in ('usedev', 'lockedev', 'diedev'):
            # Round 11: the hero's own event triggers set off by player 2. usedev: its quick panel's use taken by a `used
            # ... instead` event that hurts 20 hurts player 2 (before, player 1). lockedev: Square three times at a chest
            # locked with a key not held runs its locked event (7 each) and moves no one (before, each Square put player 1
            # at the chest and pushed player 2 two aside). diedev: player 2 killed by a hazard in a world with a `died
            # spare` event that heals and drops on point 4 (24 along the lane) is spared there, not down (before, no died
            # event ran while another player was up).
            rows = m.parse(os.path.join(m.OUT, f'{case}_host.log'))[1]
            p1, p2 = rows.get('P1', []), rows.get('P2', [])
            if not p1 or not p2:
                return 'no player lines on the host'
            if case == 'usedev':
                hp = (min(r['hp'] for r in p2), min(r['hp'] for r in p1))
                return None if hp == (130, 150) else f"player 2's use: lowest health of player 2 and player 1 {hp}, not (130, 150)"
            if case == 'lockedev':
                np = sweep_last(host, 'np')
                p1_moved = max(math.hypot(r['at'][0], r['at'][2]) for r in p1)
                p2_side = max(abs(r['at'][0] - m.LANE) for r in p2)
                ok = np == 21 and p1_moved < 1.0 and p2_side < 0.5
                return None if ok else f"player 2's Squares at the locked chest: Neopoints {np} (not 21), player 1 moved up to {p1_moved:.1f} (not under 1), player 2 pushed up to {p2_side:.1f} off its lane (not under 0.5)"
            down = [r['t'] for r in p2 if r['state'] in (16, 17)]
            last = p2[-1]['at'][2]
            return None if not down and last > 20.0 else f"player 2 killed by the hazard: down on host ticks {down[:3]} (none wanted), last along the lane {last:.1f} (not past 20, point 4)"
        if case in ('switchkey', 'roberta'):
            # Round 10: player 2's own hero. switchkey: Roberta in the party (player 1 switched to her as the world
            # starts), the joiner's Switch hero key twice switches player 2 to Roberta and back; player 1 stays Roberta
            # on the host and in the joiner's window (before, the host never heard the key and the joiner's window
            # began a switch of player 1). roberta: an area player 2 walks into switches player 2 to Roberta (round
            # 9's event switch), player 1 stays Tor, and her shots use player 2's magic.
            hrows = m.parse(os.path.join(m.OUT, f'{case}_host.log'))[1]
            jrows = m.parse(os.path.join(m.OUT, f'{case}_join.log'))[1]
            p2 = [r['hero'] for r in hrows.get('P2', [])]
            seq = [h for k, h in enumerate(p2) if k == 0 or h != p2[k - 1]]
            p1 = {r['hp_max'] for r in hrows.get('P1', []) if r['t'] > 30}
            jp1 = {r['hp_max'] for r in jrows.get('P1', []) if r['t'] > 30}
            if case == 'switchkey':
                ok = seq == [0, 1, 0] and p1 == {120} and jp1 == {120}
                return None if ok else f"player 2's heroes in turn {seq} (not [0, 1, 0]), player 1's health limits on the host {sorted(p1)} and in the joiner's window {sorted(jp1)} (not Roberta's 120 alone)"
            magic = min((r['mp'] for r in hrows.get('P2', []) if r['hero'] == 1), default=None)
            ok = seq == [0, 1] and p1 == {150} and magic is not None and magic < 150
            return None if ok else f"player 2's heroes in turn {seq} (not [0, 1]), player 1's health limits {sorted(p1)} (not Tor's 150), player 2's lowest magic as Roberta {magic} (not under 150)"
        if case == 'house_both':
            # Round 7: a house of the user's (an interior) with Doors take Both: both windows end inside (the joiner's
            # welcome used to put it back outside the door, and it asked again every few seconds).
            w = (sweep_last(host, 'world'), sweep_last(join, 'world'))
            return None if w == (91001, 91001) else f"with Doors take Both, player 2's house door left the worlds at {w} (host, joiner), not both in the house 91001"
        if case == 'sign':
            boxes = [h for h in m.parse(os.path.join(m.OUT, 'sign_host.log'))[2].values() if h[0] == 91000 and h[4] == 1]
            return None if boxes else "player 2's Square at the sign never opened its words on the host"
        if case == 'motes':
            rows = m.parse(os.path.join(m.OUT, 'motes_host.log'))[1].get('P2', [])
            bad = [r['t'] for r in rows if r['motes'] and r['state'] == 13]
            return f"player 2 attacked with its Mote panel open (host ticks {bad[:3]})" if bad else None
        if case in ('p1switch', 'rejoin', 'showfloat', 'talkown', 'talkgame'):
            return sweep_reports_447(m, case, host, join)
        return f'no check for {case}'
    return drive


def sweep_reports_447(m, case, host, join):
    """User reports 447 to 452 (2026-12-16, all made in a joiner's window) and 454 (2026-12-17). Each player's SELF row now ends with its outfit
    and player 1's hero is the game's hero index; the SELF head shows the floating showcase item, whether a box is drawn
    in that window and whether the box holds players 1 and 2.
    p1switch (449, 450): the host's player 1 switches to Roberta while the joiner is in: the joiner's player 1 must
    switch too (it stayed Tor until the joiner joined again). NEOPETS_NET_P1_SWITCH=0 old rule.
    rejoin (451, 452): the joiner joins while the host plays Roberta and Tor wears the Gilded Plate (outfit 509): the
    joiner's Tor must wear it on both sides (only the active hero's outfit was loaded, so the waiting Tor the joiner
    plays wore the rags). NEOPETS_PARKED_OUTFIT=0 old rule.
    showfloat (447): the joiner picks up an item whose first pickup floats it over the hero: its window must draw it
    too (the host sent nothing of it). NEOPETS_NET_SHOWCASE=0 old rule.
    talkown (448, 454): with Talk boxes set to Only the talker the joiner talks to a guard: the joiner's window shows the
    box and its film bars, the host's shows neither, and the box holds the joiner alone (player 1 free); the talk's
    sounds (454) play in the joiner's window and the host passes them over. NEOPETS_COOP_TALK_OWN=0 old rule;
    NEOPETS_COOP_TALK_SOUND=0 the sounds' old rule. talkgame (448, the sweep's case, not a scenario: Old Man Boggs wanders, so the
    joiner reaches him in some runs only): the same with one of the game's own characters; the host's rows count from
    the join."""
    strip = lambda t: re.compile(r"\x1b\[[0-9;]*m").sub('', t)
    def rows(text):
        out = {}
        for g in re.findall(r'^SELF \w+ tick (\d+) (P\d) .* hero (\d+) target .* outfit (\d+)$', strip(text), re.M):
            out.setdefault(g[1], []).append((int(g[0]), int(g[2]), int(g[3])))
        return out
    def heads(text, role=r'\w+'):
        return [(int(g[0]), int(g[1]), g[2], g[3]) for g in re.findall(r'^SELF ' + role + r' tick (\d+) world \d+ .* box (\d) show (\S+) holds (\d\d)', strip(text), re.M)]
    def bars(text, role=r'\w+'):
        return [int(g) for g in re.findall(r'^SELF ' + role + r' tick \d+ world \d+ .* holds \d\d bars (\d+)', strip(text), re.M)]
    if case == 'p1switch':
        h, j = rows(host).get('P1', []), rows(join).get('P1', [])
        hseq = [r[1] for k, r in enumerate(h) if k == 0 or r[1] != h[k - 1][1]]
        jseq = [r[1] for k, r in enumerate(j) if k == 0 or r[1] != j[k - 1][1]]
        ok = hseq == [0, 1] and jseq == [0, 1]
        return None if ok else f"player 1's heroes in turn on the host {hseq} and in the joiner's window {jseq} (both [0, 1] wanted)"
    if case == 'rejoin':
        h = [r[2] for r in rows(host).get('P2', []) if r[0] > 60]
        j = [r[2] for r in rows(join).get('P2', []) if r[0] > 60]
        hero = {r[1] for r in rows(join).get('P2', [])}
        ok = bool(h) and bool(j) and set(h[-5:]) == {509} and set(j[-5:]) == {509} and hero == {0}
        return None if ok else f"the joiner's Tor (heroes {sorted(hero)}) wore outfits {sorted(set(h))} on the host and {sorted(set(j))} in its window (509, the Gilded Plate, wanted at the end on both)"
    if case == 'showfloat':
        hs = {s for _, _, s, _ in heads(host) if s != 'None'}
        js = {s for _, _, s, _ in heads(join) if s != 'None'}
        ok = hs == {'Some(54)'} and js == {'Some(54)'}
        return None if ok else f"the floating item on the host {sorted(hs)} and in the joiner's window {sorted(js)} (Some(54) on both wanted)"
    if case in ('talkown', 'talkgame'):
        jb = [t for t, b, _, _ in heads(join) if b == 1]
        hb = [t for t, b, _, _ in heads(host, 'host') if b == 1]
        hh = {hd for _, _, _, hd in heads(host, 'host') if hd != '00'}
        jbars, hbars = max(bars(join), default=0), max(bars(host, 'host'), default=0)
        ok = bool(jb) and not hb and hh == {'01'} and jbars > 0 and hbars == 0
        # Bug report 454 (talkown): the talk's sounds (the box's cue as the joiner moves it on) are the joiner's alone: the
        # host passes them over and the joiner plays them. NEOPETS_COOP_TALK_SOUND=0 old rule.
        sound = ''
        if case == 'talkown':
            hs = len(re.findall(r"^TALKSOUND host tick \d+: voices .* are another window's talk", strip(host), re.M))
            jp = len(re.findall(r'^TALKSOUND joiner tick \d+: voice \d+ of seat 0\'s talk played', strip(join), re.M))
            jn = len(re.findall(r'^TALKSOUND joiner .* passed over', strip(join), re.M))
            if not (hs > 0 and jp > 0 and jn == 0):
                ok = False
            sound = f"; the talk's sounds passed over on the host on {hs} ticks (some wanted), played in the joiner's window {jp} (some wanted), passed over there {jn} (none wanted)"
        return None if ok else (f"the joiner's talk box drawn on the joiner at {len(jb)} samples (some wanted) and on the host at {len(hb)} (none wanted); "
                                f"the host's holds while a box was up {sorted(hh)} (only 01: player 2 held, player 1 free); the film bars at most {jbars} on the joiner "
                                f"(some wanted) and {hbars} on the host (none wanted)" + sound)
    return f'no check for {case}'


for case, about in (('shop', 'player 2 buys an item for sale in a level of the user\'s'),
                    ('chest', 'player 2\'s Square opens a chest of the user\'s (player 1 brought over to open it)'),
                    ('door', 'player 2 takes a door of the user\'s to another world with Doors take Only you (it goes off alone)'),
                    ('door_both', 'player 2 takes a door of the user\'s to another world with Doors take Both (both players go)'),
                    ('down', 'a hazard of the user\'s hurts player 2 and takes it down, and the host\'s game goes on'),
                    ('spawner', 'player 2 walks into a spawner\'s area: the host makes its enemies and the joiner draws them where the host has them'),
                    ('motes', 'a held attack button does nothing while player 2\'s Mote panel is open, as player 1\'s'),
                    ('plate', 'player 2 standing on a pressure plate of the user\'s turns it on'),
                    ('statue', 'player 2\'s Square turns a statue of the user\'s'),
                    ('press', 'player 2\'s Square in an event\'s press area sets it off'),
                    ('near', 'a near test holds with player 2 near the point'),
                    ('sign', 'player 2\'s Square at a sign of the user\'s opens its words'),
                    ('dig', 'player 2 on a dig site of the user\'s, its map held, digs it up (player 1 brought over to dig)'),
                    ('boss', 'player 2 coming near a boss of the user\'s starts its fight for both'),
                    ('house_both', 'player 2 takes a door into a house of the user\'s with Doors take Both, and the joiner comes in too'),
                    ('heroev', 'event areas player 2 walks into hurt, heal and drop player 2, not player 1'),
                    ('hitev', 'player 2\'s blow at a hit area whose action hurts hurts player 2, not player 1'),
                    ('pressev', 'player 2\'s Square in a press area whose action hurts hurts player 2, not player 1'),
                    ('switchkey', 'the joiner\'s Switch hero key switches player 2\'s hero, not player 1\'s'),
                    ('roberta', 'an area player 2 walks into that switches to Roberta switches player 2, whose shots use its own magic'),
                    ('usedev', 'player 2\'s item use taken by a used event that hurts hurts player 2, not player 1'),
                    ('lockedev', 'player 2\'s Square at a locked chest runs its locked event without moving player 1'),
                    ('diedev', 'a died event that spares spares player 2 killed by a hazard, instead of it going down'),
                    ('useitem', 'player 2\'s item-screen use taken by a used event that hurts hurts player 2, not player 1'),
                    ('p1died', 'a died event that spares spares player 1 killed by a hazard while player 2 is up'),
                    ('poison', 'an enemy biting player 2 keeps after player 2 through its flinch, not player 1 further off'),
                    ('defeat', 'an enemy player 2 strikes down runs its defeat event on player 2'),
                    ('p1switch', 'player 1 switching to Roberta on the host switches player 1 in the joiner\'s window too (user reports 449 and 450)'),
                    ('rejoin', 'a joiner\'s Tor, while the host plays Roberta, wears the armour Tor has on (user reports 451 and 452)'),
                    ('showfloat', 'a joiner picking up an item sees it float over its hero (user report 447)'),
                    ('talkown', 'with Talk boxes set to Only the talker, a joiner\'s talk box shows and sounds in its window alone and the host plays on (user reports 448 and 454)')):
    PY_DRIVERS['sweep_' + case] = sweep_level_pieces(case)
    SCENARIOS.append((f'multiplayer sweep: online, {about}', "this build's own (docs/MULTIPLAYER.md; play.rs coop_step)", 0, 909,
                      ['--py', 'sweep_' + case], {'NEOPETS_LEVELS_DIR': os.path.abspath(os.path.join('private', 'scen_levels', 'sweep_' + case.split('_')[0]))}, None))


def joiner_captions(env):
    """Online, the joiner's own Square caption in words (found by the multiplayer sweep round 4, 2026-12-16): the host
    sent player 2's prompt numbers only, so a joiner never saw Buy and the item, a sign's Examine or a press area's own
    words, which player 1 and a split-screen player 2 see. The host now sends them (net/codec.rs `p2_caption`). The
    sweep's press case: the joiner walks into an event's press area with the words "Pull"; its own player's traced
    words (NEOPETS_TRACE_SELF) must show them. NEOPETS_NET_CAPTIONS=0 sends none, as before."""
    m, host, join = sweep_pair('press', env)
    if 'panicked' in host + join:
        return 'a window panicked'
    words = set(re.findall(r'^SELF \w+ tick \d+ P2 at .* words (Some\(".*?"\))', re.compile(r"\x1b\[[0-9;]*m").sub('', join), re.M))
    return None if 'Some("Pull")' in words else f"the joiner's own caption never showed the press area's words (its words {sorted(words)})"


PY_DRIVERS['joiner_captions'] = joiner_captions
SCENARIOS.append(("multiplayer sweep: online, the joiner sees its own Square caption's words (a press area's)",
                  "this build's own (docs/MULTIPLAYER.md; net/codec.rs p2_caption)", 0, 909, ['--py', 'joiner_captions'],
                  {'NEOPETS_LEVELS_DIR': os.path.abspath(os.path.join('private', 'scen_levels', 'sweep_press'))}, None))


def joiner_turn(env):
    """Online, a joiner walking while it turns its camera with the mouse (user reports 440 and 441: "if I start walking straight
    and I move my camera, the walking will start to glitch out"; "I will randomly hit like a invisible object then start walking
    sideways"). The joiner's stick is held forward from its tick 600 to 1300 (NEOPETS_DEV_SCRIPT, NEOPETS_TRACE_STICK) and a mouse
    turn of 0.01 a tick is given from 750 to 1050 (NEOPETS_TRACE_MOUSE). Its own copy of its hero (moved at once) and the host's
    must agree: on average no more than 0.1 and never more than 0.5 between the host's place and where the joiner had it (NEOPETS_TRACE_PREDICT), and no snap. Before
    the fix the mouse's turns never reached the host, which walked the player the old way (NEOPETS_NET_YAW=0 brings that back).
    The logs are private/shots/joiner_turn_host.log and joiner_turn_join.log."""
    host, join = online_pair('joiner_turn', '47863', dict(env, NEOPETS_SHOT_TICK='3600', **STILL),
                             dict(env, NEOPETS_DEV_SCRIPT='1', NEOPETS_TRACE_STICK='600:87.5,0;1300:0,0', NEOPETS_TRACE_MOUSE='750-1050:0.01',
                                  NEOPETS_TRACE_PREDICT='1', NEOPETS_SHOT_TICK='1500'),
                             host_args=('--screenshot', os.path.join('private', 'shots', 'joiner_turn_host.png'), '--screenshot-at', '100'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'joiner_turn_join.png'), '--screenshot-at', '60'))
    if 'panicked' in host + join:
        return 'a window panicked'
    offs = [(int(t), float(d)) for t, d in re.findall(r'^PREDICT tick (\d+) input \d+ off by ([\d.]+)', join, re.M)]
    turning = [d for t, d in offs if 760 <= t <= 1200]
    if len(turning) < 100:
        return f'only {len(turning)} host states compared while turning ({len(offs)} in all)'
    worst, mean = max(turning), sum(turning) / len(turning)
    print(f'      turning: {len(turning)} host states, mean gap {mean:.3f}, worst {worst:.3f}')
    # The old rule (NEOPETS_NET_YAW=0): mean 0.26, worst 1.10, half the states over 0.3.
    if worst > 0.5 or mean > 0.1:
        return f"the host's place for the joiner's hero was {mean:.2f} on average (worst {worst:.2f}) from the joiner's while it turned"
    return None


PY_DRIVERS['joiner_turn'] = joiner_turn
SCENARIOS.append(("bug reports 440 and 441: online, a joiner turning its camera with the mouse as it walks moves the same way in the host's game",
                  "this build's own online play (docs/MULTIPLAYER.md; play.rs camera_step, net/codec.rs Step yaw)", 0, 934, ['--py', 'joiner_turn'], {}, None))


ANSI = re.compile(r"\x1b\[[0-9;]*m")


def self_rows(text, player='P2'):
    """NEOPETS_TRACE_SELF rows of one player in a log, in the order written: (tick, (x, y, z), swing sub-state or None)."""
    out = []
    for g in re.findall(r'^SELF \w+ tick (\d+) ' + player + r' at \((-?[\d.]+), (-?[\d.]+), (-?[\d.]+)\) .* swing (None|Some\(\((\d+), \d+\)\))', ANSI.sub('', text), re.M):
        out.append((int(g[0]), (float(g[1]), float(g[2]), float(g[3])), int(g[5]) if g[5] else None))
    return out


def joiner_crate_top(env):
    """Online, a joiner standing on a pushed crate (user reports 457 and 458, the farm's barn: "as a joiner sometimes I will
    phase through movable boxes/objects. On the host side it just looks like I'm standing on top of the box"; "it will just
    happen if I'm even standing on the box"). In the farm (909) the host closes the arrival box, moves the barn's crate
    (its one movable block) by (2, 1.5) on its tick 420 (NEOPETS_NET_BLOCK, the place alone, as a push moves it) and puts
    player 2 above it on its tick 540 (NEOPETS_NET_P2AT), where it lands on the crate. The joiner's own player must stand
    on the crate's top as the host's does: its last 40 places (NEOPETS_TRACE_SELF every 10 ticks) within 0.3 of the host's
    last height. Before the fix the joiner moved the crate's box as well as its place, and the box is its corner plus the
    displacement from home, so the joiner's box stood twice as far from home as the crate it drew. NEOPETS_NET_BLOCK_CORNER=1
    on the joiner brings the old rule back. The logs are private/shots/crate_top_host.log and crate_top_join.log."""
    host, join = online_pair('crate_top', '47871', dict(env, NEOPETS_BACKGROUND_INPUT='1', NEOPETS_CHAT_KEYS='1:E;2:E;3:E;4:E', NEOPETS_KEYS_FROM_PLAY='240',
                                                       NEOPETS_NET_BLOCK='420:2,1.5', NEOPETS_NET_P2AT='540:-1936.89,1077.17,50', NEOPETS_TRACE_SELF='10',
                                                       NEOPETS_TRACE_BLOCKS='1', NEOPETS_SHOT_TICK='1500', **STILL),
                             dict(env, NEOPETS_TRACE_SELF='10', NEOPETS_TRACE_BLOCKS='1', NEOPETS_TRACE_PREDICT='1', NEOPETS_SHOT_TICK='1300'),
                             host_args=('--start', '-1930,1080,60', '--screenshot', os.path.join('private', 'shots', 'crate_top_host.png'), '--screenshot-at', '100'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'crate_top_join.png'), '--screenshot-at', '100'), pack='909')
    if 'panicked' in host + join:
        return 'a window panicked'
    h = [r for r in self_rows(host) if r[0] >= 700]
    j = self_rows(join)[-40:]
    if not h or len(j) < 40:
        return f'too few rows of player 2 ({len(h)} on the host after its tick 700, {len(j)} on the joiner)'
    top = h[-1][1][1]
    if top < 46.5:
        return f"the host's player 2 ended at height {top:.2f}, not on the crate's top (above 46.5 wanted)"
    low = min(r[1][1] for r in j)
    worst = max(abs(r[1][1] - top) for r in j)
    print(f"      player 2 on the crate: the host's at height {top:.2f}; the joiner's last 40 between {low:.2f} and {max(r[1][1] for r in j):.2f}")
    return None if worst <= 0.3 else f"the joiner's own player 2 was as low as {low:.2f} (up to {worst:.2f} from the host's {top:.2f} on the crate's top)"


PY_DRIVERS['joiner_crate_top'] = joiner_crate_top
SCENARIOS.append(("bug reports 457 and 458: online, a joiner standing on a pushed crate stands on its top in its own window, as on the host",
                  "this build's own online play (net/sync.rs, a moved block's place; neopets-sim block.rs Block::shape)", 0, 909, ['--py', 'joiner_crate_top'], {}, None))


def joiner_spin(env):
    """Online, a joiner's spin attack (user report 460: "The spin attack doesnt work for the joiner. It shows the joiner
    doing the spin attack on the host side, but on the joiner side its just doing a normal attack"). The sweep's spin
    case: the joiner's keys turn its stick clockwise (forward-left, forward-right, back-right) and press attack, twice.
    Player 2's swing (NEOPETS_TRACE_SELF) must be the clockwise attack (Tor's sub-state 7, SPEC-0036 Attack router) on the
    host and in the joiner's window alike, with no plain swing (sub-states 1 to 6) in the joiner's. The joiner's own copy
    of its swing never read the stick gesture (SPEC-0033 Behavior 52), so it started a plain one; NEOPETS_NET_PREDICT_GESTURE=0
    brings that back."""
    m, host, join = sweep_pair('spin', env)
    if 'panicked' in host + join:
        return 'a window panicked'
    hs = {r[2] for r in self_rows(host) if r[2] is not None}
    js = {r[2] for r in self_rows(join) if r[2] is not None}
    ok = 7 in hs and 7 in js and not (js & {1, 2, 3, 4, 6})
    return None if ok else f"player 2's swings on the host {sorted(hs)} and in the joiner's window {sorted(js)} (7, the clockwise attack, on both and no plain swing in the joiner's wanted)"


PY_DRIVERS['joiner_spin'] = joiner_spin
SCENARIOS.append(("bug report 460: online, a joiner's spin attack spins in its own window too",
                  "this build's own online play (play.rs predict_step); SPEC-0033 Behavior 52, SPEC-0036 Attack router", 0, 909, ['--py', 'joiner_spin'], {}, None))


def joiner_smoke(env):
    """Online, the farm pump's smoke (user reports 455 and 456: "The smoke effect doesn't show on the joiner side only the
    host"). The smoke is 909's placed effects 3 and 4, which 909's Init stops and the pump's routine (run by a Square
    press after the bucket exchange) starts; a joiner runs no press-fired routine, and placed effects were not sent. The
    host starts them on its ticks 600 and 601 (NEOPETS_DEV_EFFECT, as the routine's StartEffect does); the host's world
    sync now carries the placed effects it has running, and the joiner must start both (NEOPETS_TRACE_NETPLACED).
    NEOPETS_NET_PLACED=0 brings the old rule back. The logs are private/shots/smoke_host.log and smoke_join.log."""
    host, join = online_pair('smoke', '47872', dict(env, NEOPETS_DEV_EFFECT='600:3;601:4', NEOPETS_SHOT_TICK='1300', **STILL),
                             dict(env, NEOPETS_TRACE_NETPLACED='1', NEOPETS_SHOT_TICK='1000'),
                             host_args=('--screenshot', os.path.join('private', 'shots', 'smoke_host.png'), '--screenshot-at', '100'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'smoke_join.png'), '--screenshot-at', '100'), pack='909')
    if 'panicked' in host + join:
        return 'a window panicked'
    started = set(re.findall(r'^NETPLACED joiner tick \d+: started world 909 placed record (\d+)', ANSI.sub('', join), re.M))
    return None if {'3', '4'} <= started else f"the joiner started the host's placed records {sorted(started)} of 909 (3 and 4, the pump's smoke, wanted)"


PY_DRIVERS['joiner_smoke'] = joiner_smoke
SCENARIOS.append(("bug reports 455 and 456: online, the farm pump's smoke the host starts shows in the joiner's window",
                  "this build's own online play (net/codec.rs WorldSync placed; play.rs net_placed_in); SPEC-0045 909 Init and the pump routine", 0, 909, ['--py', 'joiner_smoke'], {}, None))


def joiner_item_size(env):
    """Online, a dropped item's size in a joiner's window (user reports 461 and 462: "I cut down a juupie bush and the item
    on the ground for the joiner looks small. it looks normal for the host"). A drop starts at a quarter of its size and
    grows (SPEC-0021 Spawning); the joiner made its copy at the size of the first sync and kept it. The host drops coins
    and an item ahead of its hero on its tick 600 (NEOPETS_NET_COINS); the joiner's copies (NEOPETS_TRACE_ITEMSIZE) must
    grow to their full size (0.95 or more of it). NEOPETS_NET_ITEM_FULL=0 brings the old rule back. The logs are
    private/shots/item_size_host.log and item_size_join.log."""
    host, join = online_pair('item_size', '47873', dict(env, NEOPETS_NET_COINS='600:100000', NEOPETS_TRACE_SELF='10', NEOPETS_TRACE_ITEMSIZE='1',
                                                       NEOPETS_SHOT_TICK='1300', **STILL),
                             dict(env, NEOPETS_TRACE_SELF='10', NEOPETS_TRACE_ITEMSIZE='1', NEOPETS_SHOT_TICK='1000'),
                             host_args=('--screenshot', os.path.join('private', 'shots', 'item_size_host.png'), '--screenshot-at', '100'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'item_size_join.png'), '--screenshot-at', '100'))
    if 'panicked' in host + join:
        return 'a window panicked'
    def sizes(text, role):
        best = {}
        for line in re.findall(r'^ITEMSIZE ' + role + r' tick \d+: (.*)$', ANSI.sub('', text), re.M):
            for id_, now, full in re.findall(r'(\d+):([\d.]+)/([\d.]+)', line):
                best[id_] = max(best.get(id_, 0.0), float(now))
        return best
    h, j = sizes(host, 'host'), sizes(join, 'join')
    if not h:
        return 'the host dropped nothing'
    small = {k: v for k, v in j.items() if k in h and v < 0.95 * h[k]}
    print(f'      largest drawn sizes: the host {h}, the joiner {j}')
    return None if j and not small else f"the joiner's copies of the host's drops stayed small: {small} (the host's {h})"


PY_DRIVERS['joiner_item_size'] = joiner_item_size
SCENARIOS.append(("bug reports 461 and 462: online, a dropped item grows to its full size in the joiner's window",
                  "this build's own online play (net/codec.rs NetItem full; net/sync.rs); SPEC-0021 Spawning", 0, 934, ['--py', 'joiner_item_size'], {}, None))


def joiner_bush_cut(env):
    """Online, a cut plant (user report 463: "sometimes as a joiner it'll show I didnt cut down a plant, but on the host
    side it'll show I cut it down"). Each window decided the cuts of the garden's plants (SPEC-0060 bushes) itself, from
    the swings it drew; a joiner's copy of a swing could miss where the host's hit. The host's game alone decides now:
    its world sync carries the cut plants, and the joiner cuts those (NEOPETS_TRACE_NETBUSH). In 934's garden the host's
    hero, given a sword and standing amid four plants, swings two three-swing combos from its tick 700 (NEOPETS_TRACE_ATTACK); the joiner must cut it as
    the host's. NEOPETS_NET_BUSHES=0 brings the old rule back. The logs are private/shots/bush_cut_host.log and
    bush_cut_join.log."""
    host, join = online_pair('bush_cut', '47874', dict(env, NEOPETS_TRACE_ATTACK='700,722,744,820,842,864', NEOPETS_TRACE_BUSH='1', NEOPETS_TRACE_SELF='10', NEOPETS_SHOT_TICK='1300', **STILL),
                             dict(env, NEOPETS_TRACE_NETBUSH='1', NEOPETS_SHOT_TICK='1000'),
                             host_args=('--start', '-1335.15,1104.0', '--give', '99', '--screenshot', os.path.join('private', 'shots', 'bush_cut_host.png'), '--screenshot-at', '100'),
                             join_args=('--screenshot', os.path.join('private', 'shots', 'bush_cut_join.png'), '--screenshot-at', '100'))
    if 'panicked' in host + join:
        return 'a window panicked'
    # (A window prints no cut line; NEOPETS_TRACE_BUSH's lines show the host's swing meeting a plant.)
    hc = re.findall(r'bush tick \d+ model \d+ at \((-?[\d.]+), -?[\d.]+, (-?[\d.]+)\) .* overlap true', ANSI.sub('', host))
    jc = re.findall(r'^NETBUSH joiner tick \d+: world 934 patch \d+ bush \d+ cut as the host', ANSI.sub('', join), re.M)
    if not hc:
        return "the host's swings met no plant"
    return None if jc else f"the host's swings met plants at {sorted(set(hc))}; the joiner cut none as the host's"


PY_DRIVERS['joiner_bush_cut'] = joiner_bush_cut
SCENARIOS.append(("bug report 463: online, a plant the host's game cuts is cut in the joiner's window",
                  "this build's own online play (net/codec.rs WorldSync bushes; play.rs net_bushes_in); SPEC-0060 bushes", 0, 934, ['--py', 'joiner_bush_cut'], {}, None))
SCENARIOS.append(("bug report 459: co-op, player 2 just past the Teleport distance goes back to where it stood about a second before",
                  "this build's own (co-op Stay together; play.rs together_back)", 600, 934, [],
                  {'NEOPETS_COOP': '1', 'NEOPETS_COOP_CLIMB': '1', 'NEOPETS_COOP_RANGE': '20', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_TOGETHER': '1'},
                  both(has(r'TOGETHER tick \d+: player 2 at .* back to its place of tick \d+'), lacks(r'beside player 1 \(world false deadly false scene false far true'))))
SCENARIOS.append(("bug report 459: co-op, player 2 far out (more than twice the Teleport distance) still comes back beside player 1",
                  "this build's own (co-op Stay together; play.rs together_back)", 260, 934, [],
                  {'NEOPETS_COOP': '1', 'NEOPETS_COOP_STILL': '1', 'NEOPETS_COOP_AT': '-1160,1321,60@200', 'NEOPETS_COOP_RANGE': '20', 'NEOPETS_TRACE_STAND': '1', 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_TRACE_TOGETHER': '1'},
                  has(r'TOGETHER tick 200: player 2 at .* beside player 1 \(world false deadly false scene false far true')))

SCENARIOS.append(("bug report 464: 1393's opening ends and room 0's plate, stood on, opens the guard door",
                  "SPEC-0044 1393 trigger 0 and plate triggers; SPEC-0030 Note on entity ids (PlayEntityAnim on a deactivated entity); plate slack this build's own (level.rs trigger_feet_slack)", 1100, 1393, [],
                  {'NEOPETS_TRACE_WORDS': '1393:1,10,20,30', 'NEOPETS_TRACE_PLACE': '1045:-135.45,-624.7'},
                  has(r'WORDS tick \d+ pack 1393: \[1, 1, 1, 1\]')))
SCENARIOS.append(("bug reports 465 and 466: 1393's room 1 entry arms the room and its plate, stood on, opens the guard door",
                  "SPEC-0044 1393 room entry and plate triggers; plate slack this build's own (level.rs trigger_feet_slack)", 1300, 1393, [],
                  {'NEOPETS_TRACE_WORDS': '1393:1,11,21,31', 'NEOPETS_TRACE_PLACE': '1045:-3.04,-752.02;1200:-98.12,-789.77'},
                  has(r'WORDS tick \d+ pack 1393: \[1, 1, 1, 1\]')))
SCENARIOS.append(("bug reports 464 to 466: 1393's rooms 2, 3 and 4 plates, stood on just after their entries, open their guard doors",
                  "SPEC-0044 1393 room entry and plate triggers (plate 14, and the thin plates 23 and 24); plate slack this build's own (level.rs trigger_feet_slack)", 1750, 1393, [],
                  {'NEOPETS_TRACE_WORDS': '1393:1,12,22,32,13,23,33,14,24,34', 'NEOPETS_TRACE_WORDS_EVERY': '1',
                   'NEOPETS_TRACE_PLACE': '1045:-178.13,-904.32;1048:-303.95,-904.10;1400:-89.29,-1054.67;1403:43.81,-1075.13;1700:-89.29,-1054.67;1703:-53.70,-980.84'},
                  both(has(r'pack 1393: \[1, 1, 1, 1, '), both(has(r'pack 1393: \[1, \d, \d, \d, 1, 1, 1, '), has(r'pack 1393: \[1, \d, \d, \d, \d, \d, \d, 1, 1, 1\]')))))

def apart_home(env):
    """Doors take Only you online (user report 435, "The whiinys ignore joiners"): a host and a joiner on this computer in
    hidden windows. On host tick 1800 player 2 is put just over the farm's edge on the road's (691's) ground, so it goes
    apart; the joiner's own game puts its hero back on the farm's ground (NEOPETS_NET_APART_BACK) before it could make
    the road current, so it never leaves the host's world. It must meet the host again (before, it stayed apart in the
    same world and the host's Whinnies saw only player 1). On host tick 2700 player 2 is put 2.5 from a Whinny, which
    must run from it (60 ticks later fleeing, or 5 or more from it). With NEOPETS_NET_HOME=0 the old rule comes back and it never meets. The logs are
    private/shots/apart_home_host.log and apart_home_join.log."""
    import time
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    port = '47861'
    logs = [os.path.join('private', 'shots', f'apart_home_{n}.log') for n in ('host', 'join')]
    common = dict(env, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_NET_PORT=port, NEOPETS_NET_ALONE='1', NEOPETS_TRACE_HERD='1',
                  NEOPETS_COOP_RANGE='200')  # the place is 112 from player 1: past a short Stay together distance in the user's settings
    procs = []
    try:
        with open(logs[0], 'w') as f:
            procs.append(subprocess.Popen([exe, '--play', '--pack', '909', '--screenshot', os.path.join('private', 'shots', 'apart_home_host.png'), '--screenshot-at', '125'],
                                          stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                          env=dict(common, NEOPETS_NET_HOST='1', NEOPETS_NET_P2AT='1800:-1749,1182,60', NEOPETS_NET_P2WHINNY='2700', **STILL)))
        end = time.time() + 240
        while time.time() < end and procs[0].poll() is None and 'net: hosting' not in open(logs[0], encoding='utf-8', errors='replace').read():
            time.sleep(1)
        with open(logs[1], 'w') as f:
            procs.append(subprocess.Popen([exe, '--play', '--title', '--screenshot', os.path.join('private', 'shots', 'apart_home_join.png'), '--screenshot-at', '110'],
                                          stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                                          env=dict(common, NEOPETS_NET_JOIN='127.0.0.1:' + port, NEOPETS_NET_APART_BACK='-1800,1170,50')))
        for p in procs[::-1]:
            p.wait(timeout=400)
    finally:
        # Only the windows started here are ended (other copies of the game may be running).
        for p in procs:
            if p.poll() is None:
                p.kill()
    host, join = (re.sub(r'\x1b\[[0-9;]*m', '', open(l, encoding='utf-8', errors='replace').read()) for l in logs)
    if 'panicked' in host + join:
        return 'a window panicked'
    if 'walks into the next area alone; apart' not in host:
        joined = re.search(r'^HERD (\d+) 1 others', host, re.M)
        return f"player 2 never went apart (first seen in the host's game on tick {joined.group(1) if joined else 'never'})"
    if re.search(r'the other side is now in world 691', host):
        return "the joiner's game made the road current (the test did not put it back on the farm)"
    if 'player 2 back (met in this world)' not in host:
        return 'player 2 stayed apart in the host\'s world'
    put = re.search(r'player 2 put beside the Whinny at \[(-?[\d.]+), -?[\d.]+, (-?[\d.]+)\]', host)
    if not put:
        return 'player 2 was not put beside a Whinny'
    wx, wz = float(put.group(1)), float(put.group(2))
    line = next((l for l in host.splitlines() if (m := re.match(r'HERD (\d+) ', l)) and 2760 <= int(m.group(1)) <= 2820), None)
    if not line or not line.startswith('HERD') or ' 1 others' not in line:
        return f'player 2 is not in the host\'s game after meeting: {line}'
    herd = [(mode, float(x), float(z), float(d2)) for mode, x, z, d2 in re.findall(r'(\w+) at \((-?\d+), (-?\d+)\) players \[[\d.]+, ([\d.]+)\]', line)]
    mode, x, z, d2 = min(herd, key=lambda w: (w[1] - wx) ** 2 + (w[2] - wz) ** 2)
    if mode != 'Flee' and d2 < 5:
        return f'the Whinny beside player 2 did not run from it: {mode}, {d2} from player 2 at ({x}, {z})'
    return None


PY_DRIVERS['apart_home'] = apart_home
SCENARIOS.append(("bug report 435: online with Doors take Only you, a player 2 who walks off the farm and is back on it before its own game moves on meets the host again, and the Whinnies run from it",
                  "this build's own feature (docs/MULTIPLAYER.md, players in separate worlds; net/mod.rs host_rejoins); the Whinny routine is SPEC-0049", 0, 909, ['--py', 'apart_home'], {}, None))

def head_sway(env):
    """Play as Papa Hubert (user report 436, "his head sways while running"): in a hidden window in 934 the stick is
    held forward from tick 60 (NEOPETS_DEV_SCRIPT, NEOPETS_TRACE_STICK) and NEOPETS_TRACE_HEADSWAY prints Tor's and
    the stand-in's head facing each tick. While walking with the head look on, the stand-in's head turns through no
    more than Tor's does, side to side and up and down (before the fix: 16.4 and 25.7 degrees to Tor's 4.5 and 8.3).
    The log is private/shots/head_sway.log."""
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    log = os.path.join('private', 'shots', 'head_sway.log')
    e = dict(env, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_PLAY_AS='hubert', NEOPETS_TRACE_HEADSWAY='1', NEOPETS_DEV_SCRIPT='1',
             NEOPETS_TRACE_STICK='60:87.5,0;400:0,0;460:87.5,20')
    with open(log, 'w') as f:
        p = subprocess.Popen([exe, '--play', '--pack', '934', '--screenshot', os.path.join('private', 'shots', 'head_sway.png'), '--screenshot-at', '16'],
                             stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=e)
        try:
            p.wait(timeout=300)
        finally:
            # Only the window started here is ended.
            if p.poll() is None:
                p.kill()
    hero, stand = [], []
    pat = re.compile(r'HEADSWAY \d+ action [2-4] look true hero Some\(\[([^\]]*)\]\) stand-in Some\(\[([^\]]*)\]\)')
    for m in pat.finditer(open(log, encoding='utf-8', errors='replace').read()):
        for out, g in ((hero, 1), (stand, 2)):
            x, y, z = (float(v) for v in m.group(g).split(','))
            out.append((math.degrees(math.atan2(x, z)), math.degrees(math.asin(max(-1.0, min(1.0, y))))))
    if len(hero) < 200:
        return f'only {len(hero)} walking ticks with the head look'
    spread = lambda v, i: max(p[i] for p in v) - min(p[i] for p in v)
    h, s = (spread(hero, 0), spread(hero, 1)), (spread(stand, 0), spread(stand, 1))
    if s[0] > h[0] + 0.5 or s[1] > h[1] + 0.5:
        return f"the stand-in's head turned through {s[0]:.1f} and {s[1]:.1f} degrees to Tor's {h[0]:.1f} and {h[1]:.1f}"
    return None


PY_DRIVERS['head_sway'] = head_sway
SCENARIOS.append(("bug report 436: Play as Papa Hubert, his head turns no more than Tor's as he walks (the head look aimed from his own head)",
                  "this build's own mod (play/play_as.rs, character.rs follow_look); SPEC-0040 Behavior 23A head look", 0, 934, ['--py', 'head_sway'], {}, None))


def head_bob(env):
    """Play as Papa Hubert (user report 442, "the papa head is still bobbing weirdly or too far"): in a hidden window in
    934 the stick is held forward from tick 60 with the run button (NEOPETS_TRACE_RUN) to tick 700. NEOPETS_TRACE_HEADSWAY
    prints where Tor's and the stand-in's heads are in their own model space each tick. While running, the stand-in's
    head moves no further for his size than Tor's does, up and down and side to side, within 15% (before the fix: 38% and
    68% of his head's height to Tor's 27% and 48%; Tor's run moves the head joint itself, and that move took Papa's
    2.3-times longer head joint's ratio, not his body's 1.2). The log is private/shots/head_bob.log."""
    os.makedirs(os.path.join('private', 'shots'), exist_ok=True)
    log = os.path.join('private', 'shots', 'head_bob.log')
    e = dict(env, NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_PLAY_AS='hubert', NEOPETS_TRACE_HEADSWAY='1', NEOPETS_DEV_SCRIPT='1',
             NEOPETS_TRACE_STICK='60:87.5,0;700:0,0', NEOPETS_TRACE_RUN='60-700', NEOPETS_SHOT_TICK='760')
    with open(log, 'w') as f:
        p = subprocess.Popen([exe, '--play', '--pack', '934', '--screenshot', os.path.join('private', 'shots', 'head_bob.png'), '--screenshot-at', '9'],
                             stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=e)
        try:
            p.wait(timeout=300)
        finally:
            # Only the window started here is ended.
            if p.poll() is None:
                p.kill()
    pat = re.compile(r'HEADSWAY (\d+) action 4 look \w+ hero Some\(\[[^\]]*\]\) stand-in Some\(\[[^\]]*\]\) at hero Some\(\[([^\]]*)\]\) stand-in Some\(\[([^\]]*)\]\)')
    hero, stand = [], []
    for m in pat.finditer(open(log, encoding='utf-8', errors='replace').read()):
        if int(m.group(1)) > 120:
            hero.append([float(v) for v in m.group(2).split(',')])
            stand.append([float(v) for v in m.group(3).split(',')])
    if len(hero) < 300:
        return f'only {len(hero)} running ticks traced'
    def sway(v):
        h = sum(p[1] for p in v) / len(v)
        return [(max(p[k] for p in v) - min(p[k] for p in v)) / h for k in (1, 0)]
    (hy, hx), (sy, sx) = sway(hero), sway(stand)
    print(f'      running: Tor\'s head moves {100 * hy:.1f}% of its height up and down and {100 * hx:.1f}% side to side; the stand-in\'s {100 * sy:.1f}% and {100 * sx:.1f}%')
    if sy > 1.15 * hy or sx > 1.15 * hx:
        return f"the stand-in's head moved {100 * sy:.1f}% and {100 * sx:.1f}% of its height to Tor's {100 * hy:.1f}% and {100 * hx:.1f}%"
    return None


PY_DRIVERS['head_bob'] = head_bob
SCENARIOS.append(("bug report 442: Play as Papa Hubert, his head bobs no further for his size than Tor's as he runs",
                  "this build's own mod (play/play_as.rs, character.rs follow_main and follow_translation); SPEC-0005 Per-bone translation scale", 0, 934, ['--py', 'head_bob'], {}, None))

def main():
    words = sys.argv[1:]
    failed = 0
    for folder, files in TEST_LEVELS.items():
        os.makedirs(os.path.join(LEVELS, folder), exist_ok=True)
        for pack, text in files.items():
            with open(os.path.join(LEVELS, folder, f'{pack}.txt'), 'w', encoding='utf-8', newline='\n') as f:
                f.write('neo-rs level 1\n' + text + '\n')
            # An earlier run's sculpted ground and painted layers go: each run starts from the file alone.
            if os.path.exists(os.path.join(LEVELS, folder, f'{pack}.land')):
                os.remove(os.path.join(LEVELS, folder, f'{pack}.land'))
    # Part 64: the File menu's scenario starts with no versions kept and no copy of its world.
    shutil.rmtree(os.path.join(LEVELS, 'files', 'versions'), ignore_errors=True)
    for f in ('91001.txt', '91001.land'):
        if os.path.exists(os.path.join(LEVELS, 'files', f)):
            os.remove(os.path.join(LEVELS, 'files', f))
    # Folders a scenario makes its world in (part 60's import): empty of the user's worlds at each run.
    for folder in TEST_FRESH:
        for f in os.listdir(os.path.join(LEVELS, folder)):
            if re.fullmatch(r'9\d{4}\.(txt|land)', f):
                os.remove(os.path.join(LEVELS, folder, f))
    for folder, text in TEST_SETTINGS.items():
        with open(os.path.join(LEVELS, folder, 'level-editor.txt'), 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)
    # A campaign (part 51), and no map pictures from an earlier run: each run takes them again.
    for folder, text in TEST_CAMPAIGNS.items():
        with open(os.path.join(LEVELS, folder, 'campaign.txt'), 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)
        for pack in TEST_LEVELS.get(folder, {}):
            for end in ('.map.png', '.map.txt'):
                if os.path.exists(os.path.join(LEVELS, folder, f'{pack}{end}')):
                    os.remove(os.path.join(LEVELS, folder, f'{pack}{end}'))
    for name, spec, ticks, pack, args, env, test in SCENARIOS:
        if words and not any(w in name for w in words):
            continue
        if 'NEOPETS_LEVELS_DIR' not in env:
            env = dict(env, NEOPETS_NO_EDITS='1')
        if args[:1] == ['--py']:
            # A scenario driven from here (parts 65 and 66: the level tools' JSON, the MCP server).
            try:
                problem = PY_DRIVERS[args[1]](dict(env0, **env))
            except subprocess.TimeoutExpired:
                problem = 'timed out'
            except Exception as e:
                problem = f'{type(e).__name__}: {e}'
            print(('PASS' if problem is None else 'FAIL'), name, f'({spec})', '' if problem is None else '- ' + problem)
            failed += problem is not None
            continue
        if args[:1] == ['--net-pair']:
            # A host and a joiner on this computer (part 57).
            try:
                out = net_pair(args[1], args[2], env)
                problem = test(out)
            except subprocess.TimeoutExpired:
                problem = 'timed out'
            print(('PASS' if problem is None else 'FAIL'), name, f'({spec})', '' if problem is None else '- ' + problem)
            failed += problem is not None
            continue
        pre = ''
        if args[:1] == ['--level-op']:
            # Part 67: the level tools' batches, and the editor open while one is written (`level_ops_run`).
            try:
                problem = test(level_ops_run(args[1], env))
            except subprocess.TimeoutExpired:
                problem = 'timed out'
            print(('PASS' if problem is None else 'FAIL'), name, f'({spec})', '' if problem is None else '- ' + problem)
            failed += problem is not None
            continue
        if '--window' in args:
            # A window bug (several ticks a frame): the game in a hidden window, which ends itself
            # 2 s after its --screenshot-at.
            cmd = [exe, '--play'] + [a for a in args if a != '--window']
            env = dict(env, NEOPETS_HIDDEN_WINDOW='1')
        elif args[:1] in (['--level-solve'], ['--level-check'], ['--level-balance'], ['--level-reach']):
            # A level tool on the command line (parts 73, 77 and 74), with no game (`--level-reach --picture` runs it
            # hidden as its child).
            cmd = [exe] + args
        elif args[:1] == ['--level-script']:
            # The editor in a hidden window, driven by one of EDITOR_SCRIPTS.
            path = os.path.join(LEVELS, args[1] + '-script.txt')
            with open(path, 'w', encoding='utf-8', newline='\n') as f:
                f.write(EDITOR_SCRIPTS[args[1]])
            cmd = [exe, '--level-script', path]
            # Part 71: the command-line tools it runs first, in its levels folder, each headed by its words and exit.
            for f in TOOL_FRESH.get(args[1], []):
                if os.path.exists(os.path.join(env['NEOPETS_LEVELS_DIR'], f)):
                    os.remove(os.path.join(env['NEOPETS_LEVELS_DIR'], f))
            for tool in TOOL_RUNS.get(args[1], []):
                t = subprocess.run([exe] + tool, env=dict(env0, **env), capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
                pre += f"tool: {' '.join(tool)} (exit {t.returncode})\n" + t.stdout + t.stderr
        elif args[:1] == ['--level-query']:
            # Part 68: one of QUERY_FILES asked of a world, one load, the answers as JSON lines.
            path = os.path.join(LEVELS, args[1] + '-queries.txt')
            with open(path, 'w', encoding='utf-8', newline='\n') as f:
                f.write(QUERY_FILES[args[1]])
            cmd = [exe, '--level-query', str(pack), '--from', path, '--json']
        else:
            cmd = [exe, '--play-trace', str(ticks), '--pack', str(pack)] + ([] if '--seed' in args else ['--seed', '1']) + args
        try:
            r = subprocess.run(cmd, env=dict(env0, **env), capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=400)
            problem = test(pre + r.stdout + r.stderr)
            if 'panicked' in r.stderr:
                problem = 'the game panicked: ' + r.stderr[r.stderr.index('panicked'):][:200]
        except subprocess.TimeoutExpired:
            problem = 'timed out'
        print(('PASS' if problem is None else 'FAIL'), name, f'({spec})', '' if problem is None else '- ' + problem)
        failed += problem is not None
    sys.exit(1 if failed else 0)


main()
