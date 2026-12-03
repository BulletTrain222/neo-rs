"""Groups a NEOPETS_TRACE_STUCK=name trace: stretches in which an enemy asked for steps and did not move.

    NEOPETS_TRACE_STUCK=Ixi target/release/neopets-app.exe --play-trace 6000 --pack 822 ... > log
    python scripts/stuck.py log [least ticks, default 45]
"""
import re, sys

least = int(sys.argv[2]) if len(sys.argv) > 2 else 45
row = re.compile(r'^STUCK (\d+) (\d+) at (\S+) (\S+) (\S+) asked (\S+) made (\S+) anim (\d+) outer (\d+) inner (\d+) seq (\d+) hero (\S+) face (\S+) (\S+) go (\w+) \| (.*)$')
runs, seen = {}, {}
done = []
for line in open(sys.argv[1], encoding='utf-8', errors='replace'):
    m = row.match(line.rstrip())
    if not m:
        continue
    t, who = int(m[1]), m[2]
    asked, made = float(m[6]), float(m[7])
    seen[who] = seen.get(who, 0) + 1
    if asked > 0.03 and made < 0.25 * asked:
        r = runs.setdefault(who, [t, t, m])
        r[1], r[2] = t, m
    elif who in runs and (asked > 0.03 or t - runs[who][1] > 10):
        done.append((who, *runs.pop(who)))
done += [(w, *r) for w, r in runs.items()]
long = sorted((d for d in done if d[2] - d[1] >= least), key=lambda d: d[1] - d[2])
print(f'{len(seen)} enemies, {sum(seen.values())} agro ticks; {len(long)} stretches of {least} ticks or more, {sum(d[2] - d[1] for d in long)} ticks in all')
for who, a, b, m in long[:25]:
    print(f'  id {who} ticks {a}-{b} ({b - a}) at {m[3]} {m[5]} anim {m[8]} outer {m[9]} inner {m[10]} seq {m[11]} hero {m[12]} go {m[15]} | {m[16]}')
