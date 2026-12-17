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

The pair runs first; the window alone then puts its player where the joiner stood before its first key
(NEOPETS_NET_AT, its camera behind it as a joiner's is), so both walk the same line. Round 2 cases play in small test
worlds of their own (a chest, a door, a ladder, pickups, a shop, a save point, a hazard, a spawner, Motes) laid on that
line, and with NEOPETS_TRACE_CHARS the enemies the joiner draws are compared with the host's.

Logs: private/sweep/<case>_alone.log, _host.log, _join.log; saves go to private/sweep, not the user's. Opens hidden game
windows; only those it starts are ended. Not a pass or fail check: it prints what differs, for a person to look into.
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
LEVELS = os.path.join(ROOT, 'private', 'scen_levels')
LOCKON_LEVELS = os.path.join(LEVELS, 'lockon')
# An empty flat world (909 sends the game to world 91000 with nothing in it), so walking finds no exit or enemy.
FLAT_LEVELS = os.path.join(LEVELS, 'sweepflat')
FLAT = {'NEOPETS_LEVELS_DIR': FLAT_LEVELS}


def world(name):
    """A round 2 test world's folder (LEVEL_FILES), with its enemies traced."""
    return {'NEOPETS_LEVELS_DIR': os.path.join(LEVELS, 'sweep_' + name), 'NEOPETS_TRACE_CHARS': 'every:30'}


# The joiner starts 2.35 to the left of the host's player, at (-2.35, 0, 0) facing +z: round 2's things stand on x = -2.35.
LANE = -2.35

# name: (pack, extra env for every window, key script "seconds:keys;...", seconds to run after play starts, what it covers).
# The window alone starts where the joiner did (`run`).
CASES = {
    'move': ('909', FLAT, '1:W+;4:W-;5:A+;6.5:A-;7.5:D+;9:D-;10:S+;11.5:S-;12.5:Shift+,W+;15:W-,Shift-;16:Space;18:W+;18.5:Space;20:W-', 24,
             'walking each way, running, a standing jump and a running jump'),
    'camera': ('909', FLAT, '1:J+;2:J-;3:W+;5:W-;6:L+;7.5:L-;8:R;9:W+;11:W-;12:I+;13:I-;14:K+;15:K-', 18,
               'the camera keys (J, L, I, K), the recentre (R) and walking the camera\'s way'),
    'fight': ('909', {'NEOPETS_LEVELS_DIR': LOCKON_LEVELS, 'NEOPETS_TRACE_GOD': '1'},
              '1:W+;2.5:W-;3:F;3.4:F;3.8:F;5:F+;6.5:F-;7.5:Q+;9.5:Q-;10:Z+;10.2:A+;12:A-;12.2:D+;14:D-;14.2:Z-;15:F;15.4:F', 19,
              'walking up to three skeletons, a three-swing combo, a held attack, guard, strafing both ways, two more swings'),
    'lockon': ('909', {'NEOPETS_LEVELS_DIR': LOCKON_LEVELS, 'NEOPETS_TRACE_GOD': '1', 'NEOPETS_LOCK_ON': '1', 'NEOPETS_TRACE_CHARS': 'every:30'},
               '1:Z+;1.3:A+;4:A-;4.5:Z-;5:Z+;5.5:Z-;6:Z+;6.3:D+;8:D-;8.5:F;8.9:F;9.5:Z-', 12,
               'the Strafe lock-on mod: lock, strafe round, next, swing at the lock'),
    'hurt': ('909', {'NEOPETS_LEVELS_DIR': LOCKON_LEVELS, 'NEOPETS_NET_AT': '30:0,-25,0'},
             '1:W+;3.5:W-;12:Up;13:Space;14:Up;15:Space;16.5:Down;17.5:Space', 20,
             "hits taken from three skeletons (the host's own player is 25 back with the joiner, which walks up), then the quick panel"),
    'menus': ('909', FLAT, '1:Tab;2.5:Tab;3.5:Escape;5:T;6:Up;7:Up;8:Down;9.5:Down;10.5:Left;11.5:Right;12.5:X;14:W+;15:W-', 17,
              'the item screen (Tab), the pause page (Esc, closed by T), the D-pad keys (arrows), the HUD key (X), then walking'),
    'talk': ('909', {}, '2:E;3.5:E;5:E;6.5:E;8:E;9.5:E;11:E;12.5:E;14:W+;16:W-', 18,
             'the farm\'s first talk box moved on by Square (E), then walking'),
    # Round 2.
    'pickups': ('909', world('pickups'), '1:W+;1.4:W-;2:E;3:E;3.5:W+;3.8:W-;4.5:E;5.5:E;6:W+;6.3:W-;7:E;8:E;8.5:F;9:F;9.5:F;10.5:F;11:F;11.5:F;12.5:W+;13:W-;13.5:A+;13.8:A-;14:D+;14.6:D-', 17,
                'walking over three items (Square for their boxes), then swinging at a crate with Neopoints in it and walking over them'),
    'chest': ('909', world('chest'), '1:W+;1.4:W-;2:E;3:E;4:E;5:E;6:E;7:W+;7.5:W-', 10,
              'opening a chest with 50 Neopoints by Square, its boxes, then walking'),
    'door': ('909', dict(world('door'), NEOPETS_NET_ALONE='1'), '1:W+;1.5:W-;2:E;3:E;7:W+;8:W-;9:S+;10:S-', 13,
             "a door's Enter prompt taken by Square into another world, then walking there (Doors take: Only you)"),
    'door_both': ('909', dict(world('door'), NEOPETS_NET_ALONE='0'), '1:W+;1.5:W-;2:E;3:E;7:W+;8:W-;9:S+;10:S-', 13,
                  "the same door with Doors take: Both (player 2's door takes both players)"),
    'ladder': ('909', world('ladder'), '1:W+;5:W-;6:W+;7:W-;8:S+;8.6:S-', 11,
               'walking onto a ladder, climbing it onto a box, walking on the box and down off it'),
    'shop': ('909', world('shop'), '1:W+;1.3:W-;2:E;3:E;4:E;5:E;6:E;7:W+;7.25:W-;8:E;9:E;10:E;11:E', 13,
             'buying an item for sale by Square, then trying one that can never be afforded'),
    'savepoint': ('909', world('savepoint'), '1:W+;1.3:W-;2:E;3.5:E;5:Down;6:E;7.5:E;9:Escape;10.5:W+;11:W-', 13,
                  'Square at a save point and its pages'),
    'down': ('909', world('down'), '1:W+;1.5:W-;16:W+;17:W-', 22,
             'walking into a hazard that takes all of the health (the window alone ends; a joiner goes down and is revived beside player 1)'),
    'spawner': ('909', dict(world('spawner'), NEOPETS_TRACE_GOD='1'), '1:W+;2.2:W-;4:F;4.4:F;4.8:F;6:F;6.4:F;8:S+;8.5:S-', 12,
                'a spawner making three skeletons in front: the joiner should draw each where the host has it'),
    'motes': ('909', world('motes'), '1:E;2:E;3:E;4:E;5:F+;7:F-;9:Down;10:Down;11:Space;12.5:Down;13.5:Up;14.5:Space;16:F+;18:F-', 20,
              'a power attack with the Rock Mote held in the weapon, the Mote panel (D-pad down) and a second power attack'),
    # Round 3: the level editor's switches and events; each gives Neopoints when it works (the heads' np).
    'plate': ('909', world('plate'), '1:W+;1.5:W-', 7, 'standing on a pressure plate (its switched event gives 10)'),
    'hitswitch': ('909', world('hitswitch'), '1:E;2:E;3:W+;3.5:W-;4:F;4.5:F;5:F;6:F;6.5:F', 10, 'swinging at a hit switch (its switched event gives 10)'),
    'statue': ('909', world('statue'), '1:W+;1.5:W-;2:E;3.5:E;5:E;6.5:E', 10, 'turning a statue by Square (facing 90 gives 10)'),
    'sign': ('909', world('sign'), '1:W+;1.5:W-;2:E;4:E;6:E', 9, 'reading a sign by Square (its box)'),
    'area': ('909', world('area'), '1:W+;1.5:W-;3:W+;3.5:W-', 7, 'walking into and out of an event area (10 in, 5 out)'),
    'press': ('909', world('press'), '1:W+;1.5:W-;2:E;3:E;4:E', 7, "an event area's own Square prompt (gives 10)"),
    'hitarea': ('909', dict(world('hitarea'), NEOPETS_TRACE_EVENTS='1'), '1:E;2:E;3:W+;3.5:W-;4:F;4.5:F;5:F;6:F', 9, "a blow meeting an event's hit area (gives 10)"),
    'near': ('909', world('near'), '1:W+;1.5:W-', 6, 'a when event with a near test (the hero within 2 of a point gives 10)'),
    'pickupev': ('909', world('pickupev'), '1:W+;1.5:W-;2:E;3:E;4:E', 7, 'picking up an added item with a pickup event (gives 10)'),
    'brokenev': ('909', world('brokenev'), '1:E;2:E;3:W+;3.5:W-;4:F;4.5:F;5:F;5.5:F;6.5:F;7:F', 10, 'breaking an added crate with a broken event (gives 10)'),
    'water': ('909', world('water'), '1:W+;2:W-', 9, 'walking into deep water (back to point 2 near the start)'),
    'climbwall': ('909', world('climbwall'), '1:W+;4:W-;5:S+;6:S-', 9, 'walking onto a climbing wall and climbing it'),
    'wade': ('909', world('wade'), '1:W+;3:W-', 6, 'walking through wading water'),
    'mover': ('909', world('mover'), '1:W+;1.45:W-', 12, 'stepping onto a moving platform and riding it'),
    # Round 6.
    'ledge': ('909', world('ledge'), '1:W+;1.4:W-;2:W+;2.15:Space;3.5:W-;5:W+;6:W-', 9, 'jumping up to a ledge, hanging and climbing up'),
    'grabline': ('909', world('grabline'), '1:W+;1.3:W-;2:Space;3:W+;5:W-;6:Space', 9, 'jumping up to a grab line overhead and going along it'),
    'dig': ('909', dict(world('dig'), NEOPETS_TRACE_EVENTS='1'), '1:E;2:E;3:E;4:W+;4.5:W-;6:E;8:E;10:E', 13, 'walking onto a dig site with its map (gives 30)'),
    'boss': ('909', dict(world('boss'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.9:W-', 16, 'walking near a boss of the user\'s (its fight starts)'),
    # Round 7.
    'talk': ('909', dict(world('talk'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.5:W-;2:E;4:E;6:E', 9, "talking by Square to a character of the user's (its line gives 10)"),
    'house': ('909', dict(world('house'), NEOPETS_NET_ALONE='1', NEOPETS_TRACE_EVENTS='1'), '1:W+;1.5:W-;2:E;3:E;7:W+;8:W-;9:S+;10:S-', 13,
              "a door into a house of the user's (an interior) by Square, then walking there (Doors take: Only you)"),
    'house_both': ('909', dict(world('house'), NEOPETS_NET_ALONE='0', NEOPETS_TRACE_EVENTS='1'), '1:W+;1.5:W-;2:E;3:E;7:W+;8:W-;9:S+;10:S-', 13,
                   "the same house door with Doors take: Both"),
    # Round 8.
    'heroev': ('909', dict(world('heroev'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.45:W-;3:W+;3.4:W-;5:W+;5.4:W-', 11,
               "walking into a trap area that hurts 40, a spring area that heals 20 and an area that drops the hero on a point"),
    'killev': ('909', dict(world('killev'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.45:W-', 9, "walking into an area whose action kills the hero"),
    # Round 9.
    'hitev': ('909', dict(world('hitev'), NEOPETS_TRACE_EVENTS='1'), '1:E;2:E;3:W+;3.5:W-;4:F;4.5:F;5:F;6:F', 9, "a blow meeting a hit area whose action hurts the hero 30"),
    'pressev': ('909', dict(world('pressev'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.5:W-;2:E;3:E;4:E', 7, "Square in a press area whose action hurts the hero 25"),
    'block': ('909', world('block'), '1:W+;1.4:W-;2:E;2.5:W+;5:W-', 9, 'grabbing a block by Square and pushing it onto a plate for blocks (gives 10)'),
    # Round 10: Roberta.
    'roberta': ('909', dict(world('roberta'), NEOPETS_TRACE_EVENTS='1', NEOPETS_DEV_SCRIPT='1', NEOPETS_TRACE_CHEATS='god,onehit'), '1:W+;1.35:W-;5:F;5.6:F;6.2:F;7:F;7.6:F;8.2:F;9:F', 12,
                "walking into an area that switches the hero to Roberta, then her shots at a skeleton ahead"),
    'switchkey': ('909', dict(world('switchkey'), NEOPETS_TRACE_EVENTS='1'), '4:Switch;8:Switch;10:W+;10.4:W-', 13,
                  "the Switch hero key twice (the controls file's), Roberta already in the party, the swap mode free"),
    # Round 11: the hero's own event triggers.
    'usedev': ('909', dict(world('usedev'), NEOPETS_TRACE_EVENTS='1'), '2:Up;2.5:Left;3:Space;4:Up;4.5:Space;5.5:Up;6:Down;6.5:Space;7.5:Up;8:Right;8.5:Space', 11,
               "the quick panel opened four times, an item picked each way and Cross (one way holds the item), a `used ... instead` event taking the use and hurting the hero 20"),
    'lockedev': ('909', dict(world('lockedev'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.4:W-;2:E;3:E;4:E', 7,
                 "Square at a chest locked with a key not held (its locked event gives 7)"),
    'diedev': ('909', dict(world('diedev'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.5:W-', 12,
               "walking into a hazard that kills, the world's `died spare` event healing the hero and dropping it on a point"),
    # Round 12.
    'useitem': ('909', dict(world('usedev'), NEOPETS_TRACE_EVENTS='1', NEOPETS_NET_ITEMCMD='500:1:51:0'), '1:W+;1.3:W-', 9,
                "the item screen's use of item 51 (the joiner's command on its play tick 500; the window alone uses none), a `used ... instead` event hurting the hero 20"),
    'p1died': ('909', dict(world('p1died'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.3:W-', 14,
               "the host's player 1 (standing still at the middle) killed by a hazard a timer turns on 8 seconds in, the world's `died spare` event healing it and dropping it on a point"),
    # Round 13: what enemies do to player 2. Each waits underground (`emerge D`, its own ways: `own`) until a player
    # comes within D; the host's own player stands at the middle, out of reach.
    'archer': ('909', dict(world('archer'), NEOPETS_TRACE_CHARS='every:30'), '1:W+;2:W-', 16,
               "walking to about 9 from a Skeleton Archer waiting underground and standing there (it comes up; its arrows)"),
    'magician': ('909', dict(world('magician'), NEOPETS_TRACE_CHARS='every:30'), '1:W+;2:W-', 16,
                 "walking to about 9 from a Minion Magician waiting underground and standing there (it comes up; its spells)"),
    'poison': ('909', dict(world('poison'), NEOPETS_TRACE_CHARS='every:10'), '1:W+;3.2:W-', 16,
               "walking to about 5 from a Poison Spyder waiting underground 22 ahead and standing there (it comes up; its bites and poison), player 1 about 20 behind"),
    'bossfight': ('909', dict(world('bossfight'), NEOPETS_TRACE_EVENTS='1', NEOPETS_DEV_SCRIPT='1', NEOPETS_TRACE_CHEATS='god,onehit'),
                  '1:W+;1.9:W-;' + ';'.join(f'{6 + 0.5 * k:.1f}:F' for k in range(30)), 26,
                  "walking near the Black Knight of the user's (its fight starts), then swinging every half second (one-hit kills, no one hurt: the developer cheats)"),
    'cure': ('909', dict(world('cure'), NEOPETS_TRACE_EVENTS='1'), '1:W+;1.4:W-;3:Up;3.5:Left;4:Space;5:Up;5.5:Space;6.5:Up;7:Down;7.5:Space;8.5:Up;9:Right;9.5:Space', 14,
             "walking into a poison trap, then the quick panel opened four times, an item picked each way and Cross (one way holds a cure)"),
    'defeat': ('909', dict(world('defeat'), NEOPETS_TRACE_CHARS='every:30', NEOPETS_TRACE_EVENTS='1', NEOPETS_DEV_SCRIPT='1', NEOPETS_TRACE_CHEATS='god,onehit'),
               '1:W+;1.4:W-;2:F;2.5:F;3:F', 12,
               "walking up to a Dumb Skeleton that comes up and swinging at it (one-hit kills, no one hurt: the developer cheats; it drops a potion and 20 Neopoints), the world's defeat event giving 3 more and dropping the hero on a point"),
    # User reports 447 to 452 (2026-12-16, all from a joiner's window).
    'p1switch': ('909', dict(world('p1switch'), NEOPETS_P1_SWITCH_AT='1100', NEOPETS_OUTFIT='5'), '1:W+;1.3:W-', 14,
                 "the host's player 1 switching to Roberta (NEOPETS_P1_SWITCH_AT) while the joiner is in, Tor in the Gilded Plate"),
    'rejoin': ('909', dict(world('rejoin'), NEOPETS_OUTFIT='5'), '1:W+;1.3:W-', 8,
               "a joiner's welcome while the host plays Roberta (switched as the world starts) and Tor wears the Gilded Plate"),
    'showfloat': ('909', world('showfloat'), '1:W+;1.4:W-;2:E;3:E', 9, "picking up an item whose first pickup floats it over the hero"),
    'talkown': ('909', dict(world('talkown'), NEOPETS_COOP_TALK_OWN='1', NEOPETS_TRACE_TALKSOUND='1', NEOPETS_HIDDEN_SOUND='1'), '1:W+;1.2:W-;2:E;5:E', 8,
                "talking to a guard of the user's with Talk boxes set to Only the talker (the box left open three seconds, then moved on)"),
    # User report 460 (2026-12-17): the spin attack (a clockwise stick circle, then attack) on a joiner.
    'spin': ('909', dict(world('spin'), NEOPETS_TRACE_GOD='1'),
             '1:W+,A+;1.15:A-,D+;1.3:W-,S+;1.35:F;1.6:S-,D-;4:W+,A+;4.15:A-,D+;4.3:W-,S+;4.35:F;4.6:S-,D-', 8,
             'with a sword given and held, a clockwise stick circle (forward-left, forward-right, back-right) and an attack, twice: the spin attack'),
    'talkgame': ('909', dict(world('talkgame'), NEOPETS_COOP_TALK_OWN='1', HOST_KEYS='1:E'), '2:E;2.6:E;3.2:E', 8,
                 "talking to one of the game's own characters (Old Man Boggs, world 934; the host closes the world's arrival box) "
                 "with Talk boxes set to Only the talker (he wanders: some runs he is out of reach)"),
}

CONTROLLED = {'alone': 'P1', 'join': 'P2', 'host': 'P2'}


def switch_keys(keys):
    """A key script's Switch (the Switch hero input) as the key it is on in the controls file the windows read
    (private/controls.txt's `key 24`, the first of its two; H when none)."""
    key = 'H'
    try:
        for line in open(os.path.join(ROOT, 'private', 'controls.txt'), encoding='utf-8'):
            name, _, value = line.partition('=')
            if name.strip() == 'key 24':
                first = value.split('|')[0].strip()
                key = first if len(first) == 1 and first.isalpha() else key
    except OSError:
        pass
    return re.sub(r'(?<=:)Switch(?=$|;)', key, keys)

# The test worlds' files (written each run, as scenarios.py's TEST_LEVELS are). 909 (the farm) sends the game to 91000.
GO = 'event 1 enter once ever do go 91000 0'
L = LANE
LEVEL_FILES = {
    FLAT_LEVELS: {'909': GO, '91000': 'name "Flat"\nstart at 0 0 0'},
    LOCKON_LEVELS: {'909': GO,
                    '91000': 'name "Lock"\nstart at 0 0 0\nadd 1 character 754 0 at -5 0 12\nadd 2 character 754 0 at 0 0 15\n'
                             'add 3 character 754 0 at 6 0 12'},
    os.path.join(LEVELS, 'sweep_pickups'): {'909': GO, '91000': f'name "Pickups"\nstart at 0 0 0\nadd 1 item 54 at {L} 0 6\n'
                                                                 f'add 2 item 51 at {L} 0 10\nadd 3 item 54 at {L} 0 14\nbreakable 4 909 3 money 20 once at {L} 0 20'},
    os.path.join(LEVELS, 'sweep_chest'): {'909': GO, '91000': f'name "Chests"\nstart at 0 0 0\nchest 1 790 1 money 50 at {L} 0 6'},
    os.path.join(LEVELS, 'sweep_door'): {'909': GO, '91000': f'name "Door"\nstart at 0 0 0\ndoor 1 go 91001 2 at {L} 0 7 size 3 4 1',
                                         '91001': 'name "Beyond"\nstart at 0 0 0\npoint 2 at 0 0 0'},
    os.path.join(LEVELS, 'sweep_ladder'): {'909': GO, '91000': f'name "Ladder"\nstart at 0 0 0\nsolid 1 box at {L} 0 12 size 8 6 4\n'
                                                                f'ladder 2 at {L} 0 9.75 turn 180 0 0 size 1.6 7.2 0.5'},
    os.path.join(LEVELS, 'sweep_shop'): {'909': GO, '91000': f'name "Shop"\nstart at 0 0 0\nadd 1 item 54 at {L} 0 5 price 30 stock 2\n'
                                                              f'add 2 item 51 at {L} 0 9 price never\nevent 3 enter once do money 200'},
    os.path.join(LEVELS, 'sweep_savepoint'): {'909': GO, '91000': f'name "Save"\nstart at 0 0 0\nsavepoint 1 at {L} 0 5'},
    os.path.join(LEVELS, 'sweep_down'): {'909': GO, '91000': f'name "Down"\nstart at 0 0 0\nhazard 1 cylinder hurt 60 wait 0.3 at {L} 0 8 size 4 2 4'},
    os.path.join(LEVELS, 'sweep_spawner'): {'909': GO, '91000': f'name "Spawner"\nstart at 0 0 0\n'
                                                                 f'spawner 1 character 754 0 count 3 alive 3 every 1 at {L} 0 18 size 8 4 6'},
    os.path.join(LEVELS, 'sweep_motes'): {'909': GO, '91000': 'name "Motes"\nstart at 0 0 0\n'
                                                             'event 2 enter once do give 98 1; give 163 100; give 165 100; equip 165 weapon'},
    os.path.join(LEVELS, 'sweep_spin'): {'909': GO, '91000': 'name "Spin"\nstart at 0 0 0\nevent 2 enter once do give 98 1'},
    os.path.join(LEVELS, 'sweep_plate'): {'909': GO, '91000': f'name "Plate"\nstart at 0 0 0\nplate 1 at {L} 0 6.5 size 2.5 0.3 2.5\n'
                                                               'event 2 switched 1 on once do money 10'},
    os.path.join(LEVELS, 'sweep_hitswitch'): {'909': GO, '91000': f'name "Hit"\nstart at 0 0 0\nhitswitch 1 at {L} 0 8.5\n'
                                                                   'event 2 switched 1 on once do money 10\nevent 9 enter once do give 98 1'},
    os.path.join(LEVELS, 'sweep_statue'): {'909': GO, '91000': f'name "Statue"\nstart at 0 0 0\nstatue 1 step 90 at {L} 0 8.5\n'
                                                                'event 2 when once if facing 1 90 do money 10'},
    os.path.join(LEVELS, 'sweep_sign'): {'909': GO, '91000': f'name "Sign"\nstart at 0 0 0\nsign 1 "Hello there" at {L} 0 8.5'},
    os.path.join(LEVELS, 'sweep_area'): {'909': GO, '91000': f'name "Area"\nstart at 0 0 0\nevent 1 box at {L} 0 6.5 size 3 2 3 once do money 10\n'
                                                              f'event 2 leave box at {L} 0 6.5 size 3 2 3 once do money 5'},
    os.path.join(LEVELS, 'sweep_press'): {'909': GO, '91000': f'name "Press"\nstart at 0 0 0\nevent 1 press "Pull" box at {L} 0 7 size 3 3 3 once do money 10'},
    os.path.join(LEVELS, 'sweep_hitarea'): {'909': GO, '91000': f'name "Hit area"\nstart at 0 0 0\nevent 1 hit box at {L} 0 8 size 3 3 3 once do money 10\nevent 9 enter once do give 98 1'},
    os.path.join(LEVELS, 'sweep_near'): {'909': GO, '91000': f'name "Near"\nstart at 0 0 0\npoint 2 at {L} 0 6.5\nevent 3 when once if near 2 2 do money 10'},
    os.path.join(LEVELS, 'sweep_pickupev'): {'909': GO, '91000': f'name "Pickup"\nstart at 0 0 0\nadd 1 item 54 at {L} 0 6.5\nevent 2 pickup 1 do money 10'},
    os.path.join(LEVELS, 'sweep_brokenev'): {'909': GO, '91000': f'name "Broken"\nstart at 0 0 0\nbreakable 1 909 3 at {L} 0 8.5\nevent 2 broken 1 do money 10\nevent 9 enter once do give 98 1'},
    os.path.join(LEVELS, 'sweep_water'): {'909': GO, '91000': f'name "Water"\nstart at 0 0 0\npoint 2 at {L} 0 2\nwater 1 deep back 2 at {L} 0 10 size 6 2 6'},
    os.path.join(LEVELS, 'sweep_climbwall'): {'909': GO, '91000': f'name "Climb"\nstart at 0 0 0\nclimbwall 1 solid at {L} 0 8 turn 180 0 0 size 4 8 0.5'},
    os.path.join(LEVELS, 'sweep_wade'): {'909': GO, '91000': f'name "Wade"\nstart at 0 0 0\nwater 1 wade at {L} 0 10 size 6 1 10'},
    os.path.join(LEVELS, 'sweep_mover'): {'909': GO, '91000': f'name "Mover"\nstart at 0 0 0\nadd 1 model 1078 58 at {L} 0 6\n'
                                                               f'mover 2 slide 0 0 10 4 loop pause 1 things 1 at {L} 0 6'},
    os.path.join(LEVELS, 'sweep_ledge'): {'909': GO, '91000': f'name "Ledge"\nstart at 0 0 0\nsolid 1 box at {L} 0 10 size 6 2.5 4\nledge 2 at {L} 2.5 8 size 6 0.3 0.5'},
    os.path.join(LEVELS, 'sweep_grabline'): {'909': GO, '91000': f'name "Line"\nstart at 0 0 0\ngrabline 1 at {L} 3 12 size 0.3 0.3 14'},
    os.path.join(LEVELS, 'sweep_dig'): {'909': GO, '91000': f'name "Dig"\nstart at 0 0 0\ndig 1 699 0 money 30 at {L} 0 7\nevent 9 enter once do map 1'},
    os.path.join(LEVELS, 'sweep_boss'): {'909': GO, '91000': f'name "Boss"\nstart at 0 0 0\nboss 1 juppie1 near 6 at {L} 0 14'},
    os.path.join(LEVELS, 'sweep_talk'): {'909': GO, '91000': f'name "Talk"\nstart at 0 0 0\nadd 4 character 724 0 at {L} 0 8.5\ntalk 5 4\nnode 5 1 "Oscar" "Hello there" do money 10'},
    os.path.join(LEVELS, 'sweep_house'): {'909': GO, '91000': f'name "Yard"\nstart at 0 0 0\ndoor 1 go 91001 2 at {L} 0 7 size 3 4 1',
                                          '91001': 'name "House"\ninterior\nstart at 0 0 0\npoint 2 at 0 0 0'},
    os.path.join(LEVELS, 'sweep_heroev'): {'909': GO, '91000': f'name "Traps"\nstart at 0 0 0\npoint 4 at {L} 3 30\n'
                                                                f'event 1 box at {L} 0 6 size 3 2 2 once do hurt 40\n'
                                                                f'event 2 box at {L} 0 9 size 3 2 2 once do heal 20\n'
                                                                f'event 3 box at {L} 0 12 size 3 2 2 once do drop 4'},
    os.path.join(LEVELS, 'sweep_killev'): {'909': GO, '91000': f'name "Kill"\nstart at 0 0 0\nevent 1 box at {L} 0 6 size 3 2 2 once do kill'},
    os.path.join(LEVELS, 'sweep_hitev'): {'909': GO, '91000': f'name "Hit trap"\nstart at 0 0 0\nevent 1 hit box at {L} 0 8 size 3 3 3 once do hurt 30\nevent 9 enter once do give 98 1'},
    os.path.join(LEVELS, 'sweep_pressev'): {'909': GO, '91000': f'name "Press trap"\nstart at 0 0 0\nevent 1 press "Rest" box at {L} 0 7 size 3 3 3 once do hurt 25'},
    os.path.join(LEVELS, 'sweep_roberta'): {'909': GO, '91000': f'name "Roberta"\nstart at 0 0 0\nevent 1 box at {L} 0 4 size 3 2 2 once do give 111 1; swap free; switch roberta effects fade\n'
                                                                 f'add 2 character 754 0 at {L} 0 17'},
    os.path.join(LEVELS, 'sweep_switchkey'): {'909': GO, '91000': 'name "Switch"\nstart at 0 0 0\nevent 1 enter once do swap free; switch roberta'},
    os.path.join(LEVELS, 'sweep_p1switch'): {'909': GO, '91000': 'name "Switch"\nstart at 0 0 0\nevent 1 enter once do swap free'},
    os.path.join(LEVELS, 'sweep_rejoin'): {'909': GO, '91000': 'name "Switch"\nstart at 0 0 0\nevent 1 enter once do swap free; switch roberta'},
    os.path.join(LEVELS, 'sweep_showfloat'): {'909': GO, '91000': f'name "Pickup"\nstart at 0 0 0\nadd 1 item 54 at {L} 0 6'},
    # Both players put beside Old Man Boggs in world 934 (he wanders round (-1084, 57, 1258)).
    os.path.join(LEVELS, 'sweep_talkgame'): {'909': 'event 1 enter once ever do go 934 1', '934': 'point 1 at -1081.6 57 1255'},
    os.path.join(LEVELS, 'sweep_talkown'): {'909': GO, '91000': f'name "Talk"\nstart at 0 0 0\nadd 1 character 1026 3 at {L} 0 5.5 turn 180 0 0\n'
                                                                'talk 2 1\nnode 2 1 "Guard" "Hello there."'},
    os.path.join(LEVELS, 'sweep_usedev'): {'909': GO, '91000': 'name "Use"\nstart at 0 0 0\nevent 9 enter once do give 51 2\nevent 1 used 51 instead do hurt 20'},
    os.path.join(LEVELS, 'sweep_lockedev'): {'909': GO, '91000': f'name "Locked"\nstart at 0 0 0\nchest 1 790 1 money 50 key 70 at {L} 0 6\nevent 2 locked 1 do money 7'},
    os.path.join(LEVELS, 'sweep_diedev'): {'909': GO, '91000': f'name "Died"\nstart at 0 0 0\npoint 4 at {L} 0 24\nhazard 1 cylinder hurt 400 wait 0.3 at {L} 0 8 size 4 2 4\n'
                                                                'event 2 died spare do heal; drop 4'},
    os.path.join(LEVELS, 'sweep_p1died'): {'909': GO, '91000': 'name "Player 1 dies"\nstart at 0 0 0\npoint 5 at 4 0 20\nhazard 1 cylinder hurt 400 wait 0.3 off at 0 0 0 size 2 2 2\n'
                                                                'event 2 died spare do heal; drop 5\nevent 3 enter once do timer boom 8\nevent 4 timer boom once do hazard 1'},
    os.path.join(LEVELS, 'sweep_bossfight'): {'909': GO, '91000': f'name "Boss fight"\nstart at 0 0 0\nboss 1 knight near 6 at {L} 0 14\nevent 2 enter once do give 98 1\nevent 3 defeat 1 do money 9'},
    os.path.join(LEVELS, 'sweep_cure'): {'909': GO, '91000': f'name "Cure"\nstart at 0 0 0\nevent 9 enter once do give 54 2\nhazard 1 status poison 30 once cylinder at {L} 0 3 size 2 2 2'},
    os.path.join(LEVELS, 'sweep_defeat'): {'909': GO, '91000': f'name "Defeat"\nstart at 0 0 0\nadd 1 character 754 0 at {L} 0 6 emerge 4 own drop 51 money 20\npoint 5 at 4 0 20\nevent 2 defeat 1 do money 3; drop 5\nevent 3 enter once do give 98 1'},
    os.path.join(LEVELS, 'sweep_archer'): {'909': GO, '91000': f'name "Archer"\nstart at 0 0 0\nadd 1 character 990 7 at {L} 0 16 emerge 10 own'},
    os.path.join(LEVELS, 'sweep_magician'): {'909': GO, '91000': f'name "Magician"\nstart at 0 0 0\nadd 1 character 1000 0 at {L} 0 16 emerge 10 own'},
    os.path.join(LEVELS, 'sweep_poison'): {'909': GO, '91000': f'name "Poison"\nstart at 0 0 0\nadd 1 character 1250 1 at {L} 0 22 emerge 6 own'},
    os.path.join(LEVELS, 'sweep_block'): {'909': GO, '91000': f'name "Block"\nstart at 0 0 0\nblock 1 room 2 12 at {L} 0 5\nplate 2 blocks at {L} 0 11 size 2.5 0.3 2.5\n'
                                                               'event 3 switched 2 on once do money 10'},
}


def write_levels():
    for folder, files in LEVEL_FILES.items():
        os.makedirs(folder, exist_ok=True)
        for name, body in files.items():
            with open(os.path.join(folder, f'{name}.txt'), 'w', encoding='utf-8', newline='\n') as f:
                f.write('neo-rs level 1\n' + body + '\n')


def chars(path):
    """NEOPETS_TRACE_CHARS blocks: {tick: [(name, (x, y, z)) of each enemy standing, not dead or put away]}."""
    out, t = {}, None
    if not os.path.exists(path):
        return out
    for line in open(path, encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line).rstrip()
        m = re.match(r'^CHARS tick (\d+) world (\d+)', line)
        if m:
            t = int(m.group(1))
            out[t] = []
            continue
        m = re.match(r'^\s+char (.*?) \d+ entity .* at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) inactive (\w+) .* enemy true .* dead (\w+)', line)
        if m and t is not None and m.group(5) == 'false' and m.group(6) == 'false':
            out[t].append((m.group(1), (float(m.group(2)), float(m.group(3)), float(m.group(4)))))
    return out


def start_of(path):
    """The joiner's own player's place on the last sample before its first key: "x,z,y" for NEOPETS_NET_AT."""
    keys, rows, _, _ = parse(path)
    if not keys:
        return None
    # In file order up to the first key: a joiner's ticks count again from 0 after a new welcome (a fight's world).
    before = []
    for r in rows.get('P2', []):
        if r['t'] >= keys[0][0]:
            break
        before.append(r)
    if not before:
        return None
    x, y, z = before[-1]['at']
    return f'{x},{z},{y}'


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
                                                  face=float(g[6]), cam=float(g[7]), hp=int(g[8]), hp_max=int(g[9]), mp=int(g[10]),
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


# Cases whose fight takes the heroes to another world, where the game places them: the window alone isn't moved to where
# the joiner stood in the first world.
OWN_PLACE = {'bossfight'}


def run(exe, case, which, env_add=None):
    """One run of a case: 'alone' (one window) or else the host and joiner pair; `env_add` more settings for every
    window (a scenario's old-rule switches)."""
    pack, extra, keys, secs = CASES[case][:4]
    extra = dict(extra, **(env_add or {}))
    # HOST_KEYS: the host's own key script (from its play tick 240), e.g. to close a world's arrival box.
    host_keys = extra.pop('HOST_KEYS', None)
    host_keyed = dict(NEOPETS_CHAT_KEYS=switch_keys(host_keys), NEOPETS_KEYS_FROM_PLAY='240') if host_keys else {}
    os.makedirs(OUT, exist_ok=True)
    if which == 'alone' and case not in OWN_PLACE:
        # Where the joiner stood before its first key (the pair runs first), on tick 200, before the keys (tick 300 on).
        at = start_of(os.path.join(OUT, f'{case}_join.log'))
        if at:
            extra = dict(extra, NEOPETS_NET_AT='200:' + at)
    # Saves (a save point, the co-op save a joiner keeps) go here, not to the user's files.
    extra = dict(extra, NEOPETS_SAVE_FILE=os.path.join(OUT, f'{case}_{which}.sav'), NEOPETS_COOP_SAVE_FILE=os.path.join(OUT, f'{case}_{which}_coop.sav'))
    common = {k: v for k, v in os.environ.items() if not k.startswith('NEOPETS_')}
    common.update(NEOPETS_HIDDEN_WINDOW='1', NEOPETS_NO_MOVIES='1', NEOPETS_BACKGROUND_INPUT='1', NEOPETS_TRACE_SELF='5',
                  NEOPETS_TRACE_PAGES='1', **extra)
    # From tick 240: a joiner's own moves are drawn from the host's states for its first 150 ticks (play.rs PREDICT_SETTLE).
    keyed = dict(NEOPETS_CHAT_KEYS=switch_keys(keys), NEOPETS_KEYS_FROM_PLAY='240')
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
                                              env=dict(common, NEOPETS_NET_HOST='1', **net, **host_keyed)))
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
    if ha and hj:
        first_a, last_a, first_j, last_j = ha[min(ha)], ha[max(ha)], hj[min(hj)], hj[max(hj)]
        if last_a[:3] != last_j[:3]:
            print(f'   world, Neopoints, items at the end: alone {last_a[:3]}, joined {last_j[:3]} (at the start {first_a[:3]}, {first_j[:3]})')
    # The enemies the joiner draws against the host's (NEOPETS_TRACE_CHARS): for each joiner block, the host block with
    # as many enemies whose places are nearest; the worst a joiner's enemy stood from any of that block's.
    cj, ch = chars(os.path.join(OUT, f'{case}_join.log')), chars(os.path.join(OUT, f'{case}_host.log'))
    if cj and ch:
        worst, counts = 0.0, set()
        for t, js in cj.items():
            if not js:
                continue
            best = None
            for hs in ch.values():
                if len(hs) != len(js):
                    continue
                far = max(min(math.dist(j[1], h[1]) for h in hs) for j in js)
                best = far if best is None else min(best, far)
            if best is None:
                counts.add(len(js))
            else:
                worst = max(worst, best)
        same = [t for t, js in cj.items() if len(js) > 1 and len({(round(p[0], 1), round(p[2], 1)) for _, p in js}) == 1]
        print(f"   enemies: joiner draws up to {max(len(v) for v in cj.values())}, host has up to {max(len(v) for v in ch.values())}; "
              f"worst place off {worst:.1f}" + (f"; joiner counts the host never had {sorted(counts)}" if counts else '')
              + (f"; all in one spot on {len(same)} joiner samples" if same else ''))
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
    a.exe = os.path.abspath(a.exe)
    cases = a.cases or list(CASES)
    write_levels()
    for c in cases:
        if not a.report:
            run(a.exe, c, 'pair')
            run(a.exe, c, 'alone')
        report(c)
        sys.stdout.flush()


if __name__ == '__main__':
    main()
