"""Part 72: the worked examples at the end of docs/LEVEL-AI.md, run as they stand.

Each section headed `## Worked example: ...` is read in order: a ```powershell block's lines are run (each starts
with `neopets-app`), a block whose info string names a file (```text 91000.txt, ```json mayor.json) is written into
the levels folder, a ```text now NAME block is what that file must read now, and a plain ```text block is output the
commands before it must print (each of its lines found in what they printed, standard output or error). `private/levels/` and `private/shots/`
in the commands and files are a fresh folder's. scripts/scenarios.py's "the guide's worked examples" runs them;
`python scripts/guide_examples.py EXE FOLDER` runs them and prints what each command printed.
"""
import os
import shlex
import shutil
import subprocess
import sys

GUIDE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'docs', 'LEVEL-AI.md')
HEADING = '\n## Worked example: '


def examples(text):
    """Each worked example: its name and its steps in order, ('run', [lines]), ('file', name, text),
    ('now', name, text) or ('out', text)."""
    found = []
    for part in text.split(HEADING)[1:]:
        name, _, body = part.partition('\n')
        body = body.split('\n## ')[0]
        steps = []
        chunks = body.split('\n```')
        for i in range(1, len(chunks), 2):
            info, _, code = chunks[i].partition('\n')
            words = info.split()
            if words == ['powershell']:
                steps.append(('run', [l for l in code.splitlines() if l.strip()]))
            elif words == ['text']:
                steps.append(('out', code))
            elif len(words) == 3 and words[1] == 'now':
                steps.append(('now', words[2], code + '\n'))
            elif len(words) == 2:
                steps.append(('file', words[1], code + '\n'))
            else:
                steps.append(('bad', info))
        found.append((name.strip(), steps))
    return found


def run_examples(exe, root, catalog=None, show=False):
    """Run every worked example in `root` (made afresh: root/levels is private/levels, root/shots private/shots), the
    catalogue copied in from `catalog` when given. Returns (names of the examples run, problems found)."""
    with open(GUIDE, encoding='utf-8') as f:
        text = f.read().replace('\r\n', '\n')
    levels, shots = os.path.join(root, 'levels'), os.path.join(root, 'shots')
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(levels)
    os.makedirs(shots)
    if catalog and os.path.exists(catalog):
        shutil.copy(catalog, os.path.join(levels, 'catalog.txt'))
    env = dict(os.environ, NEOPETS_LEVELS_DIR=levels, NEOPETS_SAVE_FILE=os.path.join(root, 'save.bin'), NEOPETS_NO_MOVIES='1')
    fw = lambda p: p.replace('\\', '/')

    def local(s):
        return s.replace('private/levels/', fw(levels) + '/').replace('private/shots/', fw(shots) + '/')

    def shown(s):
        return s.replace(fw(levels), 'private/levels').replace(fw(shots), 'private/shots')

    problems, names = [], []
    for name, steps in examples(text):
        names.append(name)
        printed = ''
        for step in steps:
            kind = step[0]
            if kind == 'run':
                printed = ''
                for line in step[1]:
                    words = shlex.split(line)
                    if words[0] != 'neopets-app':
                        problems.append(f'{name}: `{line}` is not a neopets-app command')
                        continue
                    r = subprocess.run([exe] + [local(w) for w in words[1:]], env=env, capture_output=True, text=True,
                                       errors='replace', stdin=subprocess.DEVNULL, timeout=1200)
                    out = shown(r.stdout + r.stderr)
                    if show:
                        print('$', line)
                        print(out.rstrip())
                    if r.returncode != 0:
                        problems.append(f'{name}: `{line}` ended with {r.returncode}: {out[-300:]} {r.stderr[-300:]}')
                    printed += out
            elif kind == 'file':
                with open(os.path.join(levels, step[1]), 'w', encoding='utf-8', newline='\n') as f:
                    f.write(local(step[2]))
            elif kind == 'now':
                with open(os.path.join(levels, step[1]), encoding='utf-8') as f:
                    now = shown(f.read())
                if now != step[2]:
                    problems.append(f'{name}: {step[1]} reads\n{now}\nnot\n{step[2]}')
            elif kind == 'out':
                for want in step[1].splitlines():
                    if want.strip() and want not in printed:
                        problems.append(f'{name}: no line `{want}` in what was printed:\n{printed[-1500:]}')
            else:
                problems.append(f'{name}: a block with info string `{step[1]}` (powershell, text, text now NAME or a file name)')
    return names, problems


if __name__ == '__main__':
    ran, found = run_examples(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None, show=True)
    print('examples:', ran)
    print('\n'.join(found) or 'all hold')
