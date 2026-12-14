"""How evenly the host's hero moves on a joiner's screen (net_lag.py logs, NEOPETS_TRACE_MOTION).

Usage: python scripts/net_smooth.py LOG [LOG ...]   (private/nettest/lag_join_LABEL.log)

From the MOTION lines (one a tick: the host's hero's step on the joiner's screen, and its
state), over the ticks where it keeps one walking or running state (2 to 4) and moves:
- uneven: a step more than 30% away from the mean of the steps either side;
- stops: a step of nothing between two that move;
- carried: ticks shown with no new state (the clock ran past the newest).
"""
import re
import sys

LINE = re.compile(r'^MOTION tick (\d+) own [\d.]+ host ([\d.]+) predict \d starve (\d+) queue \d+ state \d+ host state (\d+)')


def analyse(path):
    rows = []
    for line in open(path, encoding='utf-8', errors='replace'):
        m = LINE.match(line)
        if m:
            rows.append((int(m[1]), float(m[2]), int(m[3]), int(m[4])))
    run = uneven = stops = carried = 0
    for k in range(1, len(rows) - 1):
        a, b, c = rows[k - 1], rows[k], rows[k + 1]
        if not (a[3] == b[3] == c[3] and 2 <= b[3] <= 4):
            continue
        if a[0] + 1 != b[0] or b[0] + 1 != c[0]:
            continue
        if a[1] < 0.05 or c[1] < 0.05:
            continue
        run += 1
        carried += b[2] > 0
        if b[1] < 0.001:
            stops += 1
            continue
        mean = (a[1] + c[1]) / 2
        if abs(b[1] - mean) > 0.3 * mean:
            uneven += 1
    share = lambda n: 100.0 * n / max(run, 1)
    print(f'{path}: {run} moving ticks; uneven {uneven} ({share(uneven):.2f}%), stops {stops} ({share(stops):.2f}%), carried {carried} ({share(carried):.2f}%)')


if __name__ == '__main__':
    for p in sys.argv[1:]:
        analyse(p)
