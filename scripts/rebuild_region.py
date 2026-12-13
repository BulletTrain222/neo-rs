"""Part 110: part of the Meridell region rebuilt with the level tools only, as docs/LEVEL-AI.md teaches them.

Three worlds of the user's, each laid out (`--level-layout`) and dressed in the style of the game's world it stands
for (`--level-dress ... like PACK`): Ellis Farm (like 909), Farm Road (like 934) and Meridell Village (like 1023);
joined both ways by doors (each world's arrival points first: a door to a point the other world hasn't got yet is
refused) and in a campaign that starts on the farm. One quest across them in the spirit of the game's own "Deliver
Package" (`--level-quest campaign write`): Dad gives the package and his old sword, two thieves snatch it on the road,
beating them gets it back, and the recruiter in the village takes it. Checked by the checker, the solver, a script
that plays it through (`defeat` for the fight) and the player bot fighting the thieves for real.

scripts/scenarios.py's "rebuild a region" runs it; `python scripts/rebuild_region.py EXE FOLDER` runs it and prints
what each step printed. The worlds this build makes are this build's own (the game's places stand behind them only
as the style measured from the disc and the numbers of its characters and items).
"""
import json
import os
import shutil
import subprocess
import sys

FARM, ROAD, VILLAGE = 91000, 91001, 91002
STYLE = {FARM: 909, ROAD: 934, VILLAGE: 1023}
NAMES = {FARM: 'Ellis Farm', ROAD: 'Farm Road', VILLAGE: 'Meridell Village'}

LAYOUT = {
    FARM: {"steps": [
        {"step": "ground", "describe": "hill north low", "cell": 4},
        {"step": "sketch", "at": [0, 0], "cell": 4, "street": {"look": "dirt", "width": 4},
         "grid": [".......|......."] * 6 + ["-------+-------"] + [".......|......."] * 6,
         "plots": {"size": [24, 20], "gap": 2, "every": 28}}],
        "reach": False},
    ROAD: {"steps": [
        {"step": "ground", "describe": "hill north low, hill south low", "cell": 4},
        {"step": "path", "from": [-90, 0], "via": [[-45, 10], [0, -8], [45, 8]], "to": [90, 0], "look": "dirt", "width": 6}],
        "reach": False},
    VILLAGE: {"steps": [
        {"step": "ground", "describe": "hill northeast low", "cell": 4},
        {"step": "sketch", "at": [0, 0], "cell": 4, "street": {"look": "cobbles", "width": 4},
         "grid": ["............|............"] * 4 + ["------------+------------"] + ["............|............"] * 4,
         "plots": {"size": [20, 16], "gap": 2, "every": 23}},
        {"step": "path", "from": [-50, 0], "to": [-88, 4], "look": "dirt", "width": 4}],
        "reach": False},
}

# The people and the ways between the worlds. Those the hero talks to face north (a script's `hero to` faces south).
JOIN = {
    FARM: [{'op': 'add', 'line': 'point 503 at 27 0 0 turn -90 0 0'},
           {'op': 'add', 'line': f'door 501 go {ROAD} 502 touch at 33 0 0 size 2 4 6'},
           {'op': 'add', 'line': 'add 510 character 926 0 at -4 0 6 turn 180 0 0'}, {'op': 'rename', 'id': 510, 'name': 'Dad'},
           {'op': 'add', 'line': 'add 511 character 914 0 at -6 0 -6'}, {'op': 'rename', 'id': 511, 'name': 'Lucy'}],
    ROAD: [{'op': 'add', 'line': 'point 502 at -84 0 0 turn 90 0 0'},
           {'op': 'add', 'line': 'point 504 at 84 0 0 turn -90 0 0'},
           {'op': 'add', 'line': f'door 501 go {FARM} 503 touch at -93 0 0 size 2 4 6'},
           {'op': 'add', 'line': f'door 503 go {VILLAGE} 505 touch at 93 0 0 size 2 4 6'},
           {'op': 'add', 'line': 'add 510 character 774 0 at 8 0 -6 turn -90 0 0'}, {'op': 'rename', 'id': 510, 'name': 'Thief 1'},
           {'op': 'add', 'line': 'add 511 character 774 0 at 12 0 -2 turn -90 0 0'}, {'op': 'rename', 'id': 511, 'name': 'Thief 2'}],
    VILLAGE: [{'op': 'add', 'line': 'point 505 at -84 0 4 turn 90 0 0'},
              {'op': 'add', 'line': f'door 501 go {ROAD} 504 touch at -92 0 4 size 2 4 6'},
              {'op': 'add', 'line': 'add 510 character 1026 3 at -38 0 3 turn 180 0 0'}, {'op': 'rename', 'id': 510, 'name': 'Recruiter'},
              {'op': 'rename', 'id': 16, 'name': 'Army Recruitment Centre'}],
}

CAMPAIGN = f'neo-rs campaign 1\nname "Meridell, rebuilt"\nworld {FARM}\nworld {ROAD}\nworld {VILLAGE}\nstart {FARM}\n'

QUEST = {"quest": "Deliver Package", "about": "Dad's package has to reach the Army Recruitment Centre in Meridell.",
         "reward": "money 50",
         "giver": {"world": FARM, "who": "Dad",
                   "say": ["Take this package to the Army Recruitment Centre in Meridell.", "And take my old sword. The road isn't safe."],
                   "do": ["give 32 1", "give 98 1"]},
         "steps": [
             {"world": ROAD, "text": "Take the package along Farm Road to Meridell", "marker": "Thief 1",
              "needs": {"reach": [0, 0, 0], "size": [12, 4, 30]}, "say": [["none", "Two thieves snatch the package!"]], "do": ["take 32 1"]},
             {"world": ROAD, "text": "Get the package back from those thieves!", "marker": "Thief 1",
              "needs": {"defeat": ["Thief 1", "Thief 2"], "count": "thieves"}, "after": ["give 32 1"]},
             {"world": VILLAGE, "text": "Deliver Dad's package to the Army Recruitment Centre in Meridell", "marker": "Recruiter",
              "needs": {"talk": "Recruiter", "bring": [[32, 1]]}, "say": ["Your dad's package, safe and sound. Thank you!"]}]}

PRESS = 'pad SQUARE\nwait 2\n'
PLAY = ('campaign new\nwait 8\nhero to -4 0 3.5\nwait 1\n' + PRESS * 5 +
        'holds step "Deliver Package" = 1 and item 32 >= 1 and item 98 >= 1\nshot SHOTS/play-farm.png\n'
        'hero to 33 0 0\nwait 10\nhero to -40 0 9\nwait 2\nshot SHOTS/play-road.png\n'
        'hero to 0 0 0\nwait 3\n' + PRESS * 2 + 'holds step "Deliver Package" = 2\n'
        'defeat\nwait 4\nholds step "Deliver Package" = 3 and item 32 >= 1\n'
        'hero to 93 0 0\nwait 10\nhero to -38 0 0.5\nwait 1\n' + PRESS * 3 + 'holds quest "Deliver Package" done\n'
        'hero to -26 0 -2\nwait 2\nshot SHOTS/play-village.png\nquit\n')


def rebuild(exe, root, catalog=None, show=False):
    """The region rebuilt in `root` (made afresh: root/levels the levels folder, root/shots the pictures). Returns the
    problems found (none when every step did what it should)."""
    shutil.rmtree(root, ignore_errors=True)
    levels, shots = os.path.join(root, 'levels'), os.path.join(root, 'shots')
    os.makedirs(levels)
    os.makedirs(shots)
    if catalog and os.path.exists(catalog):
        shutil.copy(catalog, os.path.join(levels, 'catalog.txt'))
    env = dict(os.environ, NEOPETS_LEVELS_DIR=levels, NEOPETS_SAVE_FILE=os.path.join(root, 'save.bin'), NEOPETS_NO_MOVIES='1')
    problems = []

    def run(*args, given=None):
        r = subprocess.run([exe, *map(str, args)], env=env, capture_output=True, text=True, errors='replace', input=given,
                           stdin=None if given is not None else subprocess.DEVNULL, timeout=1500)
        if show:
            print('$', ' '.join(map(str, args)), '->', r.returncode)
            print('\n'.join(l[:240] for l in r.stdout.splitlines()[-12:]))
        if r.returncode != 0:
            problems.append(f'{" ".join(map(str, args[:3]))}: ended with {r.returncode}: {r.stdout[-400:]} {r.stderr[-300:]}')
        return r.stdout

    def file(name, text):
        p = os.path.join(root, name)
        with open(p, 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)
        return p

    for w in STYLE:
        out = run('--level-new', NAMES[w])
        if out.split()[:1] != [str(w)]:
            return problems + [f'--level-new {NAMES[w]} made {out[:120]}']
    for w in STYLE:
        run('--level-layout', w, file(f'layout-{w}.json', json.dumps(LAYOUT[w])))
    houses = {}
    for w, s in STYLE.items():
        dressed = [json.loads(l) for l in run('--level-dress', w, 'like', s, '--seed', 5).splitlines() if l.startswith('{')]
        houses[w] = len({d['house'] for d in dressed if 'house' in d})
        looks = [json.loads(l) for l in run('--level-looks', w, 'like', s).splitlines() if l.startswith('{')]
        counts = next((l['counts'] for l in looks if l.get('summary')), {})
        if any(counts.get(k) for k in ('floating', 'inside', 'sunken')):
            problems.append(f'world {w} looks: {counts}')
    if houses[FARM] < 2 or houses[VILLAGE] < 6:
        problems.append(f'the houses copied onto the plots: {houses}')
    for points in (True, False):
        for w, ops in JOIN.items():
            mine = [o for o in ops if o.get('line', '').startswith('point ') == points]
            run('--level-op', w, '-', given=json.dumps(mine))
    file(os.path.join('levels', 'campaign.txt'), CAMPAIGN)
    if '0 errors' not in run('--campaign-check'):
        problems.append('the campaign has errors')
    wrote = run('--level-quest', 'campaign', 'write', file('package.json', json.dumps(QUEST)))
    if '"ok":true' not in wrote:
        problems.append(f'the quest: {wrote[:400]}')
    for w in STYLE:
        out = run('--level-check', w)
        if not any(l.startswith('0 errors') for l in out.splitlines()) or 'too strong' in out:
            problems.append(f'world {w} check: {out[-600:]}')
    solve = run('--level-solve', 'campaign')
    if 'can be finished' not in solve or 'lock:' in solve:
        problems.append(f'the solver: {solve[:600]}')
    script = file('play.txt', PLAY.replace('SHOTS/', shots.replace('\\', '/') + '/'))
    played = run('--level-script', script)
    holds = [l for l in played.splitlines() if l.startswith('script: holds')]
    if len(holds) != 7 or any('"holds":false' in l for l in holds):
        problems.append('the play-through: ' + ' | '.join(holds))
    bot = [json.loads(l) for l in run('--level-playtest', ROAD, 'fight', 510, 'fight', 511, '--give', 98, '--json').splitlines() if l.startswith('{')]
    reached = {b['goal']: b['reached'] for b in bot if 'reached' in b and 'goal' in b}
    if reached != {'fight 510': True, 'fight 511': True}:
        problems.append(f'the bot on the road: {reached}')
    for w in STYLE:
        run('--level-shot', w, 'grid', os.path.join(shots, f'{w}-grid.png'))
    return problems


if __name__ == '__main__':
    found = rebuild(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None, show=True)
    print('\n'.join(found) or 'all done')
