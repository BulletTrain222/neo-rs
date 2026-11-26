"""Fight check for the autopilot (docs/AUTOPLAY.md phase 3; this build's test tool).

Usage: python scripts/fight_check.py <repo> [tag] [tries]

1. Common enemies: the duel trace (NEOPETS_TRACE_DUEL, `Play::duel_step`, the autopilot's fight
   rules) in the Act 1 places with enemies, with Act 1's wooden sword and shield, no god mode,
   and NEOPETS_TRACE_DUEL_TOUGH (each fight starts the hero at 100,000 health, so the damage it
   takes is measured to the end). Per pack: enemies, killed, mean ticks per kill, damage taken
   in all and at most in one fight.
2. Act 1 bosses: the developer menu's boss starts (NEOPETS_TRACE_BOSS) played by the autopilot
   (NEOPETS_TRACE_AUTO) for 10 game minutes with normal health and no god mode, `tries` times
   each with different seeds, with what a player holds by then (wooden sword and shield, six
   Juppies). Won when the boss's Done flag (SPEC-0058) is set.

Output goes to private/fight-check/<tag>/ (one log per run) and summary.txt there.
NEOPETS_FIGHT_EXE: the exe to run (a copy, so the build can go on).
"""
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

repo = sys.argv[1]
tag = sys.argv[2] if len(sys.argv) > 2 else 'now'
tries = int(sys.argv[3]) if len(sys.argv) > 3 else 3
exe = os.path.join(repo, os.environ.get('NEOPETS_FIGHT_EXE') or os.path.join('target', 'release', 'neopets-app.exe'))
out_dir = os.path.join(repo, 'private', 'fight-check', tag)
os.makedirs(out_dir, exist_ok=True)

# NEOPETS_FIGHT_PACKS="a,b": only these places (tries 0 skips the bosses).
PACKS = [p.strip() for p in os.environ.get('NEOPETS_FIGHT_PACKS', '934,757,1171,691,842,956').split(',') if p.strip()]
# (developer menu boss index, name, Done flag)
BOSSES = [(0, 'Juppie (Act 1)', 147), (1, 'Raider leader / Ixi Chieftain (Act 1)', 200), (2, 'Gnarfas', 214)]


def clean_env():
    # (NEOPETS_FIGHT_RULES is passed on: which of the fight rules' additions are on.)
    return {k: v for k, v in os.environ.items() if not k.startswith('NEOPETS_') or k in ('NEOPETS_FIGHT_RULES', 'NEOPETS_FIGHT_EVERY', 'NEOPETS_FIGHT_GUARD')}


def duel(pack):
    env = clean_env()
    env.update({'NEOPETS_TRACE_DUEL': '2400', 'NEOPETS_TRACE_DUEL_TOUGH': '1', 'NEOPETS_TRACE_STAND': '1'})
    args = [exe, '--play-trace', '60000', '--pack', pack, '--give', '98', '--give', '106', '--seed', '1']
    r = subprocess.run(args, cwd=repo, capture_output=True, text=True, timeout=1800, errors='replace', env=env)
    open(os.path.join(out_dir, f'duel_{pack}.log'), 'w', encoding='utf-8').write(r.stdout + r.stderr)
    rows = []
    for line in r.stdout.splitlines():
        m = re.match(r'DUEL (\d+) \d+ "([^"]*)" hp (-?\d+)/(\d+) (killed|alive) in (\d+) ticks hero lost (\d+)', line.strip())
        if m:
            rows.append((m.group(2), m.group(5) == 'killed', int(m.group(6)), int(m.group(7))))
    return pack, rows


def boss(job):
    (n, name, flag), seed = job
    env = clean_env()
    env.update({'NEOPETS_TRACE_BOSS': str(n), 'NEOPETS_TRACE_AUTO': '2'})
    # What a player holds by Act 1's bosses (the boss starts give less: no sword for Tor, no
    # potions): the wooden sword and shield and the new game's three Red and three Blue Juppies.
    kit = ['98', '106'] + ['149'] * 3 + ['150'] * 3
    args = [exe, '--play-trace', '36000', '--seed', str(seed)] + [x for i in kit for x in ('--give', i)]
    r = subprocess.run(args, cwd=repo, capture_output=True, text=True, timeout=1800, errors='replace', env=env)
    text = r.stdout + r.stderr
    open(os.path.join(out_dir, f'boss_{n}_{seed}.log'), 'w', encoding='utf-8').write(text)
    won = None
    for line in text.splitlines():
        m = re.match(r'\s*flags on \[([^\]]*)\] off \[[^\]]*\] on tick (\d+)', line)
        if m and str(flag) in [x.strip() for x in m.group(1).split(',')]:
            won = int(m.group(2))
            break
    # A game over (the autopilot's "game over: continuing"; the report's own count restarts
    # with the game after Continue).
    died = 'game over: continuing' in text
    return n, name, seed, won, died


lines = [f'Fight check {tag} ({exe})', '']
with ThreadPoolExecutor(3) as pool:
    duels = list(pool.map(duel, PACKS))
    bosses = list(pool.map(boss, [(b, s) for b in BOSSES for s in range(1, tries + 1)]))
lines.append('Common enemies (duel trace, wooden sword and shield, tough):')
total = [0, 0, 0, 0]
for pack, rows in duels:
    killed = [r for r in rows if r[1]]
    mean = sum(r[2] for r in killed) / len(killed) if killed else 0
    lost = sum(r[3] for r in rows)
    worst = max((r[3] for r in rows), default=0)
    lines.append(f'  {pack}: {len(rows)} enemies, {len(killed)} killed, {mean:.0f} ticks a kill, hero lost {lost} in all, {worst} at most in one fight')
    total[0] += len(rows)
    total[1] += len(killed)
    total[2] += sum(r[2] for r in killed)
    total[3] += lost
lines.append(f'  all: {total[0]} enemies, {total[1]} killed, {total[2] / max(total[1], 1):.0f} ticks a kill, hero lost {total[3]} ({total[3] / max(total[0], 1):.0f} a fight)')
lines.append('')
lines.append(f'Act 1 bosses (autopilot, normal health, no god mode, {tries} tries, 10 game minutes each):')
for n, name, flag in BOSSES:
    runs = [b for b in bosses if b[0] == n]
    wins = [b for b in runs if b[3] is not None]
    times = ', '.join(f'{(b[3]) / 60:.0f}s' for b in wins)
    died = sum(1 for b in runs if b[4])
    lines.append(f'  {name}: won {len(wins)}/{len(runs)} ({times or "none"}), died in {died}/{len(runs)}')
text = '\n'.join(lines)
open(os.path.join(out_dir, 'summary.txt'), 'w', encoding='utf-8').write(text + '\n')
print(text)
