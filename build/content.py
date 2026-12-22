# The content of the project: every sprite with its costumes, sounds and code. Runs inside build.py.
CARDS = [
('WELCOME!', """This engine is made of small sprites. Every song, character, stage, week and script is its own sprite.

To ADD one: right-click a sprite of the same kind, choose "duplicate", and change the id at the top left of its code. Then press 7 in the main menu: the editors do the rest.
To REMOVE one: delete the sprite.
To SHARE one: right-click it and choose "export". Anybody with this engine can upload it into their own project.

There is no list to update anywhere. When the green flag is clicked, every sprite introduces itself."""),
('ADD A SONG', """1. Duplicate "Songs//Bopeebo".
2. Change the id in its first block (a short name without spaces).
3. Sounds tab: replace Inst, Voices and Voices-Opponent. Keep these names.
4. Click the green flag, press 7 in the main menu and open SONGS. Set the title, the BPM, the length, the characters and the stage.
5. Make the chart in CHARTS. Got one already? Import it into the lists chart.1 (the first difficulty), chart.2 and so on. The wiki has a converter for charts of other engines."""),
('ADD A CHARACTER', """1. Duplicate "Characters//dad" and change the id.
2. Name the costumes after the animation plus a number: "idle 1", "idle 2", "singLEFT 1"...
3. Press 7 in the main menu, open CHARACTERS and line everything up.
4. Choose the character for a song in SONGS."""),
('ADD A STAGE', """1. Duplicate "Stages//mainStage" and change the id.
2. Add your pictures as costumes. Keep the small costume "size helper".
3. Press 7 in the main menu, open STAGES and put everything in its place.
4. Choose the stage for a song in SONGS."""),
('ADD A WEEK', """1. Duplicate "Weeks//Week 1", change the id and draw a new costume "title".
2. Press 7 in the main menu, open WEEKS and choose the songs and the characters."""),
('WRITE A SCRIPT', """Look at "Scripts//Example Script". A script answers hooks such as onBeatHit and onNoteHit, and uses the "run event" block to make things happen."""),
('MAKE A MODCHART', """Press 7 in the main menu and open MODCHARTS. N goes to the next song. "Modchart Demo" shows what is possible.

Everything lands in the list "events" of the song. One line is one event. For example

32b Mod drunk 100 4 sineOut

means: on beat 32 the modifier "drunk" goes to 100% within 4 beats."""),
('KEYS', """Playing: arrow keys or D F J K. Enter or P pauses.
Menus: arrow keys or the mouse, Enter, X to go back.
7 in the main menu: the editors.

The editors change the lists inside your sprites. SAVE THE PROJECT afterwards to keep the changes."""),
('PICTURES', """All pictures here are vectors, so they stay sharp in full screen. Yours can be bitmaps too, both work.

The characters are drawn 1.4 times too big on purpose and shown at 71%. That keeps them sharp when the camera zooms in.

Menus are painted by the sprite "Engine//Paint" and written by "Engine//Text". Any sprite can use them with the blocks "paint" and "write"."""),
]


sprite('READ ME', '', drawn(ui.readme()))['_cards'] = CARDS

# ------------------------------------------------------------------ songs
def song_code(sid, extra=''):
    return f'''
section "1. SONG SETUP" "Everything about this song is in its lists. The editors fill them: press 7 in the main menu."

## HOW TO MAKE A NEW SONG
## 1. Duplicate this sprite and change the id (a short name without spaces).
## 2. Sounds tab: replace Inst, Voices (the player) and Voices-Opponent. Keep the names. Voices are optional.
## 3. Click the green flag, press 7 in the main menu and open SONGS. Set the title, the BPM, the length in seconds, the characters and the stage. That fills the list "settings".
## 4. Make the chart in CHARTS, or put one into the lists chart.1 to chart.4, one list per difficulty. The wiki has a converter for charts of other engines.
when bc "mods: setup":
    song("{sid}")
{extra}
llist settings
llist chart.1
llist chart.2
llist chart.3
llist chart.4
llist events
''' + src('song') + WORDS


HOOK_EXAMPLE = '''
section "2. SONG SCRIPT" "Things that only happen in this song. Always check song.id first. Every hook also works in any other sprite."

## Runs on every beat. This example does nothing yet: put blocks inside the "if".
when bc "onBeatHit":
    if song.id == my.id and game.state == "play":
        if beat.current == 0:
            run("Bop", "1", "", "", "", "")
'''
SONGS = {}
def add_song(folder, sid, title, cast, color, audio=None, length=None, diffs=('easy', 'normal', 'hard'), charts=None, evs=None, extra=HOOK_EXAMPLE, bpm=None):
    a = audio or sid; meta = metadata(a)
    cs = [chart(a, d) for d in diffs] if charts is None else charts
    code = song_code(sid, extra); settings = [f'title {title}', f"artist {meta['artist']}", f"bpm {num(bpm or meta['timeChanges'][0]['bpm'])}", f'length {length}'] + [f"{w} {c or '-'}" for w, c in zip(('player', 'opponent', 'girlfriend', 'stage'), cast)] + ['difficulties ' + ' '.join(diffs), 'speeds ' + ' '.join(num(c[1]) for c in cs), f'color {color}']
    if 'run(' in extra: code = code + '\n' + COMMAND
    t = sprite(f'Songs//{folder}', code, [EMPTY('no costume needed')],
               [sound('Inst', f'{a}-Inst.mp3'), sound('Voices', f'{a}-Voices.mp3'), sound('Voices-Opponent', f'{a}-Voices-Opponent.mp3')])
    SONGS[t['name']] = ([c[0] for c in cs], events(a) if evs is None else evs); t['_lists'] = {'settings': settings}


add_song('Tutorial', 'tutorial', 'Tutorial', ('bf', 'gf', '', 'mainStage'), 180, length=67.2)
add_song('Bopeebo', 'bopeebo', 'Bopeebo', ('bf', 'dad', 'gf', 'mainStage'), 141, length=81.6)
add_song('Fresh', 'fresh', 'Fresh', ('bf', 'dad', 'gf', 'mainStage'), 141, length=84)
add_song('Dadbattle', 'dadbattle', 'Dadbattle', ('bf', 'dad', 'gf', 'mainStage'), 141, length=89.36)

# The demo uses Fresh and shows every kind of modifier, event and special note.
DEMO = events('fresh') + '''
0 CameraBop 2 1
8b Mod drunk 60 2 sineOut
24b Mod drunk 0 1 linear
24b Mod tipsy 100 2 sineOut
40b Mod tipsy 0 1 linear
40b Mod beat 100 1 linear
40b Flash white 1
56b Mod beat 0 1 linear
56b Mod reverse 100 2 quadInOut
56b Mod wave 60 2 linear
70b Mod wave 0 1 linear
70b Mod reverse 0 2 backOut
72b Mod flip 100 1 cubeOut
76b Mod flip 0 1 cubeOut
76b Mod invert 100 1 cubeOut
80b Mod invert 0 1 cubeOut
80b Mod tornado 60 2 sineInOut
88b Mod tornado 0 2 sineInOut
88b Mod split 100 2 backOut
96b Mod split 0 2 backOut
96b Mod cross 100 2 backOut
104b Mod cross 0 2 backOut
104b Flash white 1
104b Mod mini 50 1 quadOut
104b Mod drunk 50 2 linear
104b Mod bumpy 100 2 linear
120b ModReset 2 quadOut
120b Mod center 60 4 sineInOut player
128b Mod center 0 4 sineInOut player
128b Mod confusion 25 0
136b ModReset 1 quadOut
136b Mod boost 60 1 linear
144b ModReset 1 linear
144b Mod rotate 20 4 sineInOut
148b Mod rotate -20 4 sineInOut
152b ModReset 2 sineInOut
'''.strip().split('\n')
demo_chart = chart('fresh', 'hard')[0]
used = {float(r.split()[0]) for r in demo_chart}
hurt = [f'{t} 5 0 hurt' for t in range(250 * 97, 250 * 160, 4000) if all(abs(t - u) > 180 for u in used)]
demo_chart = sorted(demo_chart + hurt, key=lambda r: float(r.split()[0]))
DEMO_SCRIPT = '''
section "2. SONG SCRIPT" "The same effects can also be started with blocks instead of the events list."

## Example: a small shake every time the player loses a combo in this song.
when bc "onNoteMiss":
    if song.id == my.id:
        run("Shake", "3", "1", "", "", "")
'''
add_song('Modchart Demo', 'modchart-demo', 'Modchart Demo', ('bf', 'dad', 'gf', 'mainStage'), 120, audio='fresh', length=84, diffs=('hard',), charts=[(demo_chart, 1.8)], evs=DEMO, extra=DEMO_SCRIPT)

# ------------------------------------------------------------------ characters
CH = {'bf': ('#31B0D1', 'left', 'no'), 'dad': ('#AF66CE', 'right', 'no'), 'gf': ('#A5004D', 'right', 'yes')}
def char_code(cid, color, side, speakers):
    return f'''
section "1. CHARACTER SETUP" "Everything about this character."

## HOW TO MAKE A NEW CHARACTER
## 1. Duplicate this sprite and change the id. Choose it for a song in the Song Editor.
## 2. Costumes: the name is the animation plus a number, like "singLEFT 1", "singLEFT 2".
##    Needed: idle (or danceLeft and danceRight), singLEFT, singDOWN, singUP, singRIGHT, icon 1, icon 2.
##    Optional: singLEFTmiss and so on, hey, cheer, and anything you want to play with the PlayAnimation event.
##    The centre point of every costume is the middle of the body: the same spot in every picture, so the poses line up.
## 3. The Character Editor (press 7 in the main menu) sets speed, position and size. It fills the lists "animations" (name fps once/loop x y) and "placement" (x, y = how high the centre point is above the floor, size, camera x, camera y, size of the icon).
when bc "mods: setup":
    character("{cid}", "{color}", "{side}", 8, 1, "{speakers}")
llist animations
llist placement = [0, 75, 1, 0, 0, 1]
''' + src('character')


for cid, (color, side, sp) in CH.items():
    m = META[cid]; t = sprite(f'Characters//{cid}', char_code(cid, color, side, sp), art(cid))
    t['_animations'] = [f"{n} {fps} {'loop' if lp else 'once'} 0 0" for n, fps, lp, *_ in m['rows']]
    t['_placement'] = [0, round(m['h'] / 2 * .375, 1), .714, round(m['dcamx'] * .375, 1), round((m['h'] / 2 - m['dcamy']) * .375, 1), .714]

# ------------------------------------------------------------------ stage
STAGE = '''
section "1. STAGE SETUP" "Everything about this stage is in its lists. The Stage Editor fills them: press 7 in the main menu."

## HOW TO MAKE A NEW STAGE
## 1. Duplicate this sprite and change the id.
## 2. Add your pictures as costumes. Keep the small costume "size helper".
## 3. Click the green flag, press 7 in the main menu and open STAGES. Put the pictures and the characters in their places. That fills the lists "spots" and "pictures".
## 4. Choose this stage for a song in the Song Editor.
when bc "mods: setup":
    stage("mainStage")
llist spots
llist pictures
''' + src('stage') + WORDS + LAYER
pl = META['places']; pic = lambda n, x, y, s, z, swing=0, pulse=0, hue=0: f'{num(x)} {num(y)} {num(s)} {num(z)} back {num(swing)} {num(pulse)} {num(hue)} {n}'; low = [pic(*l) for l in META['layers']]
STAGE_LISTS = {'spots': ['zoom 1.1'] + [f'{who} ' + ' '.join(num(v) for v in pl[k]) for who, k in (('player', 'bf'), ('opponent', 'dad'), ('girlfriend', 'gf'))],
               'pictures': low[:2] + [pic('light', -150, 235, .95, 100, 16, 34, 150), pic('light', 150, 235, .95, 100, -16, 34, 104)] + low[2:]}   # two lights that swing to the beat
sprite('Stages//mainStage', STAGE, [HELPER(), costume(*ui.stage_light())] + art('mainStage'))['_lists'] = STAGE_LISTS

# ------------------------------------------------------------------ weeks
def week(name, wid, costumes, *settings):
    sprite(f'Weeks//{name}', f'''
section "1. WEEK SETUP" "A week is a list of songs."

## HOW TO MAKE A NEW WEEK
## 1. Duplicate this sprite and change the id.
## 2. The costume "title" is the picture in the story menu. Draw a new one.
## 3. Click the green flag, press 7 in the main menu and open WEEKS. Choose the songs and the characters. That fills the list "settings".
when bc "mods: setup":
    week("{wid}")
llist settings
''' + src('week') + WORDS, costumes)['_lists'] = {'settings': list(settings)}


week('Tutorial', 'tutorial', [costume('title', *ui.art('title tutorial')[0][1:])], 'title TEACHING TIME', 'songs tutorial', 'characters gf bf -', 'order 0', 'story yes')
week('Week 1', 'week1', [costume('title', *ui.art('title week1')[0][1:])], 'title DADDY DEAREST', 'songs bopeebo fresh dadbattle', 'characters dad bf gf', 'order 1', 'story yes')
week('Extras', 'extras', [EMPTY('title')], 'title EXTRAS', 'songs modchart-demo', 'characters dad bf gf', 'order 99', 'story no')

# ------------------------------------------------------------------ scripts
SCRIPT = '''
section "EXAMPLE SCRIPT" "A script is a sprite that answers hooks. This one is switched off. Set script.on to 1 to try it. Duplicate it for your own ideas."
local script.on = 0

## onCreate: the song is loaded, the countdown has not started yet.
when bc "onCreate":
    if script.on == 1:
        run("CameraBop", "1", "1", "", "", "")

## onBeatHit: every beat. beat.current is the number of the beat (0 is the first beat of the song).
when bc "onBeatHit":
    if script.on == 1 and beat.current % 8 == 7:
        run("PlayAnimation", "player", "hey", "", "", "")

## onNoteHit: hit.side (player or opponent), hit.lane (1 to 8), hit.type, hit.rating, hit.ms
when bc "onNoteHit":
    if script.on == 1 and hit.side == "opponent":
        run("Bop", "0.6", "", "", "", "")
        ## The opponent steals health, but never kills.
        if play.health > 0.2:
            play.health -= 0.02

## onNoteMiss: miss.lane, miss.type
when bc "onNoteMiss":
    if script.on == 1:
        run("Shake", "4", "1", "", "", "")

## onEvent: an event from a song's list that the engine does not know. Here: "32b HideHUD 1"
when bc "onEvent":
    if event.name == "MyOwnEvent":
        say.dummy = event.value1
local say.dummy = 0

## onUpdate: every frame. Use engine.dt (seconds since the last frame) for movement, so the speed is the same on every computer.
when bc "onUpdate":
    if script.on == 1 and game.state == "play":
        write(join("Beat ", beat.current), 230, 60, 50, "right", "yellow")

## More hooks: onStepHit, onSongStart, onSongEnd, onCountdownTick, onPause, onResume, onGameOver
'''
SCRIPT = SCRIPT.replace('\n## More hooks', '\n# More hooks').replace('local say.dummy = 0\n', 'local my.value = ""\n').replace('say.dummy', 'my.value').replace('"32b HideHUD 1"', '"32b MyOwnEvent 1"')
sprite('Scripts//Example Script', SCRIPT + COMMAND + COMMON, [EMPTY('no costume needed')])
sprite('Scripts//Note Types', src('notetypes'), [EMPTY('no costume needed')])

# ------------------------------------------------------------------ gameplay
notes_art = art('Notes')
sprite('Gameplay//Notes', src('notes') + LAYER, notes_art)
sprite('Gameplay//Strums', src('strums') + LAYER, art('Strums'))
sprite('Gameplay//Splashes', src('splashes') + LAYER, art('Splashes'))
sprite('Gameplay//Health Bar', src('healthbar') + LAYER, drawn(ui.health()))
sprite('Gameplay//Ratings', src('ratings'), art('Ratings'))
sprite('Gameplay//Countdown', src('countdown'), art('Countdown'))
sprite('Gameplay//HUD', src('hud') + COMMON)
G = glyphs(); G2 = [g for g in G if g[0][:2] == 'w:']
sprite('Gameplay//Song Card', src('songcard'), drawn(ui.song_card()) + [costume(*g[:4]) for g in G2]); setlist('letters.width', [0] * len(drawn(ui.song_card())) + [g[4] for g in G2])
sprite('Gameplay//Lane Darkness', src('lanecover'), drawn(ui.lanes()))
sprite('Gameplay//Events and Modchart', src('events'))
sprite('Gameplay//Song Clock', src('conductor'))
sprite('Gameplay//Game Over', src('gameover') + COMMON)

# ------------------------------------------------------------------ menus
sprite('Menus//Title', src('title') + MENU + LAYER, art('Title'))
sprite('Menus//Main Menu', src('mainmenu') + MENU)
sprite('Menus//Card Menus', src('cards') + MENU)
sprite('Menus//Story Mode', src('story') + MENU)
sprite('Menus//Freeplay', src('freeplay') + MENU)
sprite('Menus//Modifiers', src('modifiers') + MENU)
sprite('Menus//Options', src('options') + MENU)
sprite('Menus//Pause', src('pause') + MENU)
sprite('Menus//Results', src('results') + MENU)
sprite('Menus//Credits', src('credits') + MENU)
sprite('Menus//Background', src('backdrop') + LAYER, drawn(ui.backdrop()) + [bitmap(r['name'], r['file'], r['cx'], r['cy']) for r in ui.ART['costumes'] if 'bitmap' in r])

# ------------------------------------------------------------------ editors
sprite('Editors//Character Editor', src('chareditor') + COMMON + CANVAS + LAYER, drawn(ui.character_editor()))
sprite('Editors//Chart Editor', src('charteditor') + PLAYHEAD + COMMON + CANVAS + LAYER, drawn(ui.chart_editor()) + [c for c in notes_art if re.match(r'note |hold32 ', c['name'])])
sprite('Editors//Modchart Editor', src('modcharteditor') + PLAYHEAD + COMMON + CANVAS + LAYER, drawn(ui.modchart_editor()))
sprite('Editors//Stage Editor', src('stageeditor') + COMMON + CANVAS + LAYER, drawn(ui.stage_editor()))
sprite('Editors//Week and Song Editor', src('formeditor') + MENU)

# ------------------------------------------------------------------ engine
sprite('Engine//Core', src('core'))
sprite('Engine//Input', src('input'))
sprite('Engine//Paint', src('paint') + LAYER, drawn(ui.paint()))
sprite('Engine//Text', src('text') + LAYER, [costume(*g[:4]) for g in G]); setlist('font.width', [g[4] for g in G]); setlist('bold.letters', [g[0][2:] for g in G if g[0][:2] == 'b:' and not 'a' <= g[0][2:] <= 'z']); setlist('bold.width', [g[4] for g in G if g[0][:2] == 'b:' and not 'a' <= g[0][2:] <= 'z'])
sprite('Engine//Overlay', src('overlay') + LAYER, drawn(ui.overlay()))
sprite('Engine//Sounds', src('sound'), None, [sound(n, n + '.wav') for n in ('scroll', 'confirm', 'cancel', 'hit', 'miss 1', 'miss 2', 'miss 3', 'intro 1', 'intro 2', 'intro 3', 'intro 4', 'death', 'retry')])
sprite('Engine//Menu Music', src('music').replace('GOLEN', '38.4'), None, [sound('menu', 'menu.mp3'), sound('game over', 'gameover.mp3')])
P.stage['costumes'] = [costume('black', *ui.doc(660, 380, '<rect width="660" height="380"/>'))]
setlist('credits.lines', ['*Whisker Engine', 'Engine by TheSquiggle', '', "*Friday Night Funkin'", 'ninjamuffin99 - programming', 'PhantomArcade - art and animation', 'evilsk8r - art', 'Kawai Sprite - music',
        'and The Funkin Crew', '', '*Ideas from', "Mic'd Up by Verwex", 'Psych Engine', 'Codename Engine', 'Kade Engine', 'V-Slice', 'NotITG (modifiers)', '', '*Font', 'VCR OSD Mono by MrManet', '', '*Thank you', 'for playing!'])

# Which sprite lies on top of which one when the project opens.
LAYERS = ['READ ME']

# ------------------------------------------------------------------ data that goes into sprite lists
def fill(t, name, items):
    k = uid('llist', t['name'], name); t['lists'][k] = [name, items]


_compile = compile_sprite
def compile_sprite(P, t, code):
    c = _compile(P, t, code)
    if t['name'] in SONGS:
        cs, ev = SONGS[t['name']]
        for i in range(4): fill(t, f'chart.{i + 1}', cs[i] if i < len(cs) else [])
        fill(t, 'events', ev)
    for name, items in t.get('_lists', {}).items(): fill(t, name, items)
    if '_animations' in t: fill(t, 'animations', t['_animations']); fill(t, 'placement', t['_placement'])
    return c
