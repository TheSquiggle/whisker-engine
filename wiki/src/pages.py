# (file, title, group, markdown)
P = []
def page(f, title, group, md): P.append((f, title, group, md))

page('index', 'Welcome', 'Start', r'''
<div class="front"><div><h1><img src="assets/logo.svg" alt="Whisker Engine" width="221" height="126"></h1><p>A Friday Night Funkin' engine that runs in normal Scratch. Songs, characters, stages, weeks and scripts are all their own sprites, so adding one means duplicating a sprite and changing what is in it.</p><ul class="big"><li><a href="getting-started.html">First mod</a></li><li><a href="song-maker.html">Song Maker</a></li><li><a href="character-maker.html">Character Maker</a></li><li><a href="executable-maker.html">Make an .exe</a></li></ul></div><img src="img/play.webp" alt="Fresh in the engine" width="1280" height="720"></div>

## What it does

- Tutorial and Week 1 with the charts, events, timing windows and scoring of the official game (0.8.7)
- Story, Freeplay, Marathon, Endless and Survival, plus twelve [modifiers](modes.html#modifiers)
- 16:9 in TurboWarp, and in plain Scratch if you switch it on. [More about that](widescreen.html)
- Vector art that stays sharp in full screen. [How to make your own](art.html)
- [Modcharts](modcharts.html) with 39 modifiers, and [events](events.html) for camera moves, flashes, shakes and character changes
- Six [editors](editors.html) inside the project: charts, modcharts, characters, stages, weeks and songs. Press ++7++ in the main menu
- Charts from V-Slice, Psych, Kade, Codename and osu!mania can be [converted](chart-converter.html)
- Ghost tapping, downscroll, middlescroll, scroll speed, offset, key binds and the rest of the usual [options](options.html)

## Where do I find...

| I want to | Go to |
|---|---|
| use the editors | [The editors](editors.html) |
| add a song | [Songs](songs.html) or the [Song Maker](song-maker.html) |
| add a character | [Characters](characters.html) or the [Character Maker](character-maker.html) |
| get an .exe | the [Executable Maker](executable-maker.html) |
| add a background | [Stages](stages.html) |
| put songs into story mode | [Weeks](weeks.html) |
| get sharp pictures | [Art and vectors](art.html) |
| make notes that hurt, heal or play other animations | [Note types](note-types.html) |
| move the camera, flash, shake | [Events](events.html) |
| bend and spin the notes | [Modcharts](modcharts.html) |
| write my own mechanic | [Scripts and hooks](scripts.html) |
| change the menus or the title screen | [Menus and screens](menus.html) |
| add a setting | [Options](options.html) |
''')

page('getting-started', 'Getting started', 'Start', r'''
## Open the project

1. Download [Whisker-Engine.sb3](@@REPO@@/releases/latest/download/Whisker-Engine.sb3).
2. Open [scratch.mit.edu](https://scratch.mit.edu) and create a new project, or start the Scratch app.
3. Choose **File**, then **Load from your computer**, and pick `Whisker-Engine.sb3`.
4. Click the green flag.

Only want to play? Get [Whisker Engine for Windows or Linux](@@REPO@@/releases/latest), unpack it and start `Whisker Engine`.

TurboWarp works too and gives you real [widescreen](widescreen.html) and 60 frames per second, but you do not need it. The engine is made for the normal Scratch 3 player.

## Keys

| Where | Keys |
|---|---|
| Playing | Arrow keys or ++d++ ++f++ ++j++ ++k++. Change them in Options, Controls |
| Pause | ++enter++ or ++p++ |
| Menus | Arrow keys, ++enter++ to choose, ++x++ to go back |
| Story and Freeplay | ++left++ ++right++ changes the difficulty |
| Freeplay | ++m++ opens the [modifiers](modes.html#modifiers) |
| Marathon | ++space++ adds a song to your list |
| Main menu | ++7++ opens the [editors](editors.html) |

The mouse works in every menu as well.

## How the sprites are sorted

The sprite names start with a folder, like `Songs//Fresh`. With the "Sprite folders" addon of TurboWarp or Scratch Addons they turn into real folders. Without it they are still in order.

| Folder | What is in it | Will you change it? |
|---|---|---|
| `Songs//` | one sprite per song: music, charts, events | yes |
| `Characters//` | one sprite per character: poses and health icon | yes |
| `Stages//` | one sprite per background | yes |
| `Weeks//` | one sprite per week | yes |
| `Scripts//` | your own code, and the note types | yes |
| `Gameplay//` | notes, strums, health bar, camera, events | when you want to change the rules |
| `Menus//` | one sprite per screen | when you want a new look |
| `Editors//` | the [editors](editors.html) | no, but you can delete them |
| `Engine//` | start-up, input, pictures, text, sounds | no |

## Your first mod in five minutes

Let's make a copy of Fresh with another opponent.

1. Right-click the sprite `Songs//Fresh` and choose **duplicate**.
2. Open its code. The first script holds the id of the song. Change it from `fresh` to `my-song`.

    ![The setup of a song](img/code-song.png)

3. Click the green flag, press ++enter++ on the title screen and ++7++ in the main menu. That opens the [editors](editors.html).
4. Open the card **Songs** and choose your copy. The id at the top right tells the two apart. Change the title to `My Song` and the opponent to `gf`, and press ++left++ on Girlfriend until it says `-`.
5. Go back with ++x++ and open Freeplay. Your song is in the list.
6. Save the project.

That is the whole idea of this engine: **duplicate, change the id, open the editor**.

!!! tip "Comments are everywhere"
    Every script in the project has yellow notes that say what it does. The ones you will change most are always in the first column, called SETUP.

## Rules that save you trouble

- An **id** is a short name without spaces, such as `my-song`. It must be different from all other ids of its kind.
- Lists inside a chart or an event use **spaces** between values, so a value can not contain a space.
- The editors write into the lists of your sprites. **Save the project** afterwards.
- After duplicating a sprite, change its id before you start the project.
''')

page('modes', 'Modes and modifiers', 'Start', r'''
Choose **Play** in the main menu and flip through the cards.

![The play menu](img/playmenu.webp)

## The five modes

| Mode | What happens |
|---|---|
| **Story** | the songs of a week, one after the other |
| **Freeplay** | any song on any difficulty. The chosen song plays while you look around |
| **Marathon** | pick your own list of songs with ++space++, then play them all in a row. The number shows the order |
| **Endless** | one song that never stops. Every lap is 6% faster |
| **Survival** | random songs against the clock. You start with 30 seconds. Hits give you time, misses take 1.2 seconds, and time runs faster the longer you last |

After a run, the results show the numbers of all its songs together.

![The results](img/results.webp)

<h2 id="modifiers">Modifiers</h2>

Press ++m++ in Freeplay, or choose the last card of the play menu. Switch on as many as you like. Harder modifiers raise the score.

![The modifiers](img/modifiers.webp)

@@MODIFIERS@@

Every point you get is multiplied with the number in the corner. Runs with Botplay, Practice or a speed below 1 are not saved.

## Change the rules

| What | Where |
|---|---|
| the cards | `Menus//Card Menus`, block **write down the cards of this menu**. One `card` block is one card |
| what comes after a song | `Gameplay//Song Clock`, block **choose what comes next** |
| how much faster a lap gets | `Gameplay//Song Clock`, search for `run.lap` |
| the clock of Survival | `Gameplay//Notes`, search for `run.time` |
| the bonus of a modifier | `Menus//Options`, block **work out the score multiplier** |
| the tiles of the modifier menu | the lists `tiles.key`, `tiles.icon` and `tiles.hue` in `Menus//Modifiers`. The picture `drunk` is the costume `mod drunk` of `Engine//Paint` |

The variable `game.mode` holds the mode: `story`, `freeplay`, `marathon`, `endless`, `survival`, or `chart` for a test from the Chart Editor.
''')

page('widescreen', 'Widescreen', 'Start', r'''
## In TurboWarp

Open the project in [TurboWarp](https://turbowarp.org). It is set to a stage of 640 x 360 at 60 frames per second, and the game fills all of it. Nothing to switch on.

## In plain Scratch

The stage of Scratch is always 4:3. Choose **Options**, **Visuals**, **Widescreen**: `On`. The game then plays in 16:9 with black bars above and below, just like a film.

With `Auto` the game fills the whole 4:3 stage.

## What it means for your mod

Everything is always **480 units wide**. Only the height changes:

| Stage | Top edge | Bottom edge |
|---|---|---|
| 4:3 | 180 | -180 |
| 16:9 | 135 | -135 |

The variable `screen.top` holds the right number. So write *screen.top - 20* instead of 160 when something belongs to the upper edge.

| Variable | Meaning |
|---|---|
| `screen.top` | the upper edge, 180 or 135 |
| `screen.wide` | 1 in widescreen |
| `cam.scale`, `hud.scale`, `ui.scale` | already contain the size of the real stage. Multiply with them when you place your own sprites, see [Scripts](scripts.html#pictures) |

Stage pictures should reach a bit farther to the left and right than you think. The floor of `Stages//mainStage` is 750 units wide.
''')

page('editors', 'The editors', 'Add things', r'''
Press ++7++ in the main menu.

![The editors](img/editors.webp)

| Card | What you do there |
|---|---|
| [Charts](charts.html#editor) | place notes and events |
| [Modcharts](modcharts.html#editor) | bend the notes and see it right away |
| [Characters](characters.html#editor) | line up the poses, set size, speed and camera |
| [Stages](stages.html#editor) | put pictures and characters in their places |
| [Weeks](weeks.html#editor) | choose the songs and characters of a week |
| [Songs](songs.html#editor) | title, BPM, characters, stage, difficulties, speed |

New things start in Scratch: duplicate a song, a character, a stage or a week there and change its id. After the next green flag it is in the editors.

## Saving

The editors write into the lists of the sprites. In Scratch, **save the project** when you are done. When somebody else plays your project on the website, their changes are gone when they leave.

In a game made with the [Executable Maker](executable-maker.html), everything you save goes into the folder `mods/My Edits` as normal files. Give that folder a new name and it is a mod you can share. Delete it and the game is back to how it was.

## Make the project smaller

The editors are normal sprites in the folder `Editors//`, and nothing else needs them. Delete the ones you do not use before you share your project. All of them together are about 0.9 MB of the 5 MB that Scratch allows. When the last one is gone, ++7++ does nothing.
''')

page('songs', 'Songs', 'Add things', r'''
A song is one sprite: one block with its id, up to three sounds and six lists.

!!! tip "The quick way"
    The [Song Maker](song-maker.html) turns your music and chart into a finished song sprite.

## By hand

1. Duplicate `Songs//Bopeebo`.
2. Change the id in the first script.

    ![The setup of a song](img/code-song.png)

3. Open the **Sounds** tab and replace the sounds. Keep these names:

    | Sound | What it is | Needed? |
    |---|---|---|
    | `Inst` | the music | yes |
    | `Voices` | the voice of the player. It goes quiet when you miss | no |
    | `Voices-Opponent` | the voice of the opponent | no |

4. Open the [Song Editor](#editor) and set the title, BPM and length.
5. Fill the chart. See [Charts](charts.html).

<h2 id="editor">The Song Editor</h2>

Press ++7++ in the main menu and open the card **Songs**. ++up++ and ++down++ choose, ++left++ and ++right++ change the value, ++enter++ lets you type it.

![The song editor](img/song-editor.webp)

| Line | What it is |
|---|---|
| Title, Artist | the names in Freeplay and on the card at the start of the song |
| BPM | beats per minute. The menus, the camera and the grid of the editors follow it |
| Length | of the music, in seconds. The song ends then |
| Player, Opponent, Girlfriend | three characters. `-` means nobody stands on the speakers |
| Stage | the background |
| Difficulties | one to four names with spaces between them. The first one belongs to the list `chart.1`, the second to `chart.2`, and so on |
| Speeds | the scroll speeds, in the same order |
| Color | the background in Freeplay, 0 to 200 like the color effect of Scratch: 0 is red, 28 yellow, 67 green, 133 blue |

## Lists of a song

| List | Content |
|---|---|
| `chart.1` to `chart.4` | the notes of each difficulty |
| `settings` | what the Song Editor shows, one line each, for example `bpm 120` |
| `events` | camera moves, modcharts and everything else that happens at a certain time. Shared by all difficulties |

To fill a list from a text file: tick the box next to the list in the **Variables** category, right-click the list on the stage and choose **import**. Untick the box when you are done.

## Code for one song only

Every song has a script in its second column that only runs in this song. The first `if` checks that.

![A script for one song](img/code-songscript.png)

More about this on [Scripts and hooks](scripts.html).

## Music files

Scratch plays MP3 and WAV. OGG files, which most mods use, have to be converted first. The Song Maker does that for you, but an MP3 makes a smaller project. A single sound must be smaller than 10 MB.
''')

page('charts', 'Charts', 'Add things', r'''
## The format

One line is one note:

```
time lane length type
```

| Part | Meaning |
|---|---|
| time | milliseconds since the start of the music, or beats with a `b` at the end: `32b` |
| lane | 1 2 3 4 = opponent (left, down, up, right), 5 6 7 8 = player |
| length | how long the note is held, in milliseconds. Leave it out for a normal note |
| type | the name of a [note type](note-types.html). It needs a length before it, use 0 |

```
9600 5
9900 6 450
10200b 7
12000 8 0 hurt
```

The order of the lines does not matter, but loading is faster when they are sorted by time.

## Convert a chart

Use the [Chart Converter](chart-converter.html) for charts from V-Slice, Psych Engine, Kade Engine, Codename Engine and osu!mania.

<h2 id="editor">The Chart Editor</h2>

Press ++7++ in the main menu and open the card **Charts**.

![The chart editor](img/chart-editor.webp)

The red line is the current time. The left half belongs to the opponent, the right half to the player. Events are listed on the left.

| Key | What it does |
|---|---|
| Click | adds a note, or deletes the one under the mouse |
| Drag | makes a long note |
| ++q++ ++e++ | makes the last note shorter or longer |
| ++up++ ++down++ | one grid line up or down |
| ++left++ ++right++ | one measure back or forward |
| ++space++ | plays the music from the red line, with a click on every note |
| ++z++ | changes the grid: quarter notes up to 64ths |
| ++c++ | changes the note type for new notes |
| ++v++ | writes an [event](events.html) at the red line, for example `Flash white 1` |
| ++b++ | deletes the event at the red line |
| ++g++ | next difficulty |
| ++n++ | next song |
| ++enter++ | tests the song |
| ++x++ | saves and leaves |

!!! warning "Save the project"
    The editor writes the chart into the lists of the song sprite. It is only safe when you save the project afterwards. When somebody else plays your project on the website, their changes are gone when they leave.

Scratch can not start a sound in the middle. When you press ++space++ far into a song, the music first races there silently. That takes one second for every eight seconds of music.
''')

page('characters', 'Characters', 'Add things', r'''
A character is one sprite. Its costumes are the poses, and their **names** tell the engine what they are.

!!! tip "The quick way"
    The [Character Maker](character-maker.html) turns a PNG and its XML into a finished character sprite.

## By hand

1. Duplicate `Characters//dad` and change the setup block.

    ![The setup block of a character](img/code-character.png)

2. Delete the old costumes, add yours and name them.
3. Put the centre point of every costume **in the middle of the body**, at the same spot in every picture. Then the poses line up.
4. Click the green flag, open the [Character Editor](#editor) and move the **whole character** until it stands on the floor line.
5. Write the id of the character into the second setup block of a song.

## Costume names

The name is the animation, a space and the number of the frame: `singLEFT 1`, `singLEFT 2`, `singLEFT 3`.

| Animation | When it plays |
|---|---|
| `idle` | on every beat, when nothing else plays |
| `danceLeft`, `danceRight` | instead of idle: the two take turns |
| `singLEFT` `singDOWN` `singUP` `singRIGHT` | when this side hits a note |
| `singLEFTmiss` and so on | when a note is missed. Without them the character turns purple |
| `singLEFT-alt` and so on | for notes of the type `alt` |
| `singLEFT-hold`, `idle-hold` | loops after the normal animation is over, while a long note is held |
| `firstDeath` `deathLoop` `deathConfirm` | game over. Without them the death of `bf` is used. List your character in `gameover.characters` when it has them |
| `drop70` | girlfriend, when you lose a combo of 70 or more |
| `icon 1`, `icon 2` | the health icon: normal and losing. Freeplay shows it too |
| anything else | with the event `PlayAnimation player yourname` |

## The setup block

| Value | Meaning |
|---|---|
| id | the name used by songs and events |
| bar color | the color of the health bar when "Health Bar Colors" is set to Character. A hex color like `#AF66CE` |
| looks to the | `left` or `right`: which way the drawing faces. On the other side of the stage it is mirrored |
| sings for | how many steps (quarter beats) a pose is held. 8 is normal |
| dances every | 1 = every beat, 2 = every second beat |
| stands on the speakers | `yes` for girlfriend: as an opponent she keeps her own spot |

<h2 id="editor">The Character Editor</h2>

Press ++7++ in the main menu and open the card **Characters**. A see-through copy stays in the idle pose, so you can line up the other animations with it.

![The character editor](img/char-editor.webp)

| Key | What it does |
|---|---|
| ++q++ ++e++ | previous or next character |
| ++w++ ++s++ | previous or next animation |
| arrow keys, mouse | moves the chosen thing |
| ++o++ | switches between moving the animation, the whole character and the camera spot |
| ++t++ | step size: 1, 5 or 0.5 |
| ++n++ ++m++ | slower or faster |
| ++l++ | loop on or off |
| ++1++ ++2++ | smaller or bigger. The feet stay on the floor |
| ++3++ ++4++ | zooms the view |
| ++r++ | puts the chosen thing back |
| ++enter++ | saves |
| ++x++ | saves and leaves |

The result is stored in two lists of the character sprite. You can also edit them by hand:

- `animations`: one line per animation, `name speed once/loop x y`. For example `singUP 24 once 0 0`
- `placement`: six numbers. x, y (how high the centre point is above the floor), size, camera x, camera y, size of the health icon

The characters of the game have the size 0.714, because [their costumes are drawn bigger](art.html#sharp) than they are shown.

Then **save the project**.
''')

page('stages', 'Stages', 'Add things', r'''
1. Duplicate `Stages//mainStage` and change the id in its first script.

    ![The setup of a stage](img/code-stage.png)

2. Add your pictures as costumes. Keep the empty costume `size helper`, it is needed for very big and very small pictures.
3. Click the green flag, press ++7++ in the main menu, open the card **Stages** and find your stage with ++e++.
4. Put everything in its place and save.
5. Choose the stage for a song in the [Song Editor](songs.html#editor).

<h2 id="editor">The Stage Editor</h2>

![The stage editor](img/stage-editor.webp)

The list on the left holds the three characters, the camera and all pictures, the farthest one first. Below it are the values of the chosen one. The yellow corners show what the game shows when the camera looks at the chosen character.

| Key | What it does |
|---|---|
| ++w++ ++s++ | previous or next thing |
| ++a++ ++d++ | previous or next value |
| arrow keys | change the value |
| mouse | drags the chosen thing |
| ++t++ | step size |
| ++v++ | adds a picture |
| ++c++ ++b++ | copies or deletes the chosen picture |
| ++u++ ++j++ | moves the picture farther back or closer |
| ++3++ ++4++ | zooms the view |
| ++space++ | shows it like in a song: first the player, then the opponent |
| ++q++ ++e++ | previous or next stage |
| ++h++ | hides the list of keys |
| ++enter++ | saves |
| ++x++ | saves and leaves |

## The values

**Characters** &nbsp; place = where their feet are. camera = moves the camera when it looks at them.

**Camera** &nbsp; the normal zoom. 1 shows an area of 480 x 360, 1.1 is a little closer.

**Pictures**

| Value | Meaning |
|---|---|
| place | where the centre point is. The middle of the world is 0, 0, the same as in Scratch |
| size | 100 is normal |
| scroll | how much it moves with the camera. 1 = like the characters, 0.5 = far away, 0 = stuck to the screen, 1.3 = in front |
| layer | `back` = behind everybody, `middle` = in front of girlfriend, `front` = in front of everybody |
| swing | turns left and right by so many degrees, in time with the music |
| pulse | how see-through it is, from 0 to 100. It lights up on every beat |
| color | the color effect of Scratch, 0 to 200 |
| picture | the name of the costume |

The two lights of the main stage use swing, pulse and color.

## By hand

The editor fills two lists of the stage sprite:

- `spots`: `zoom 1.1`, and for each character `player x y camera-x camera-y`
- `pictures`: one line for each picture, `x y scroll size layer swing pulse color name`

## Other moving pictures

Every picture is a clone with its own number in `my.part`. To move picture 2, add this to **draw picture number my.part**, before the `go to` block: *if my.part = 2, change my.x by 20 * sin(engine.clock * 90)*. Use `engine.clock` (seconds) for movement, never "change by 1 every frame". Then it looks the same on every computer and stops in the pause menu.

## Tips

- Draw [vectors](art.html). The camera zooms in, and bitmaps get soft.
- Make the background wider than the screen, at least 750 units, so [widescreen](widescreen.html) never shows its edge.
- A picture that leaves the stage completely is hidden, because Scratch would push it back to the edge.
''')

page('weeks', 'Weeks', 'Add things', r'''
A week is a list of songs for story mode. It also decides the order in Freeplay.

1. Duplicate `Weeks//Week 1` and change the id in its first script.

    ![The setup of a week](img/code-week.png)

2. Draw a new costume called `title`. It is the name of the week below the yellow band. The original titles are white outlines, about 165 units wide and 30 high.
3. Choose the songs in the [Week Editor](#editor).

![The story menu](img/story.webp)

<h2 id="editor">The Week Editor</h2>

Press ++7++ in the main menu and open the card **Weeks**. ++up++ and ++down++ choose, ++left++ and ++right++ change the value, ++enter++ lets you type it.

![The week editor](img/week-editor.webp)

| Line | Meaning |
|---|---|
| Title | the text at the top right of the story menu |
| In story mode | `no` hides the week in story mode. Its songs are still in Freeplay |
| Order | weeks are sorted by this number |
| Left, Middle, Right | the characters on the yellow band. `-` means nobody. Your own characters work right away |
| Song 1, 2, 3 | the songs. **Add a song** puts another one at the end. Set a song to `-` to take it out |

The values are in the list `settings` of the week sprite, one line each.

Songs that are in no week are shown at the end of the Freeplay list. Songs that do not exist are skipped.

![Freeplay](img/freeplay.webp)
''')

page('art', 'Art and vectors', 'Add things', r'''
Every picture in the engine is a vector, except for the pencil drawing behind the menus. Scratch draws vectors again for every size, so they are sharp in full screen and when the camera zooms in. Bitmaps work too, but they get soft.

## Getting vectors

- **Draw in Scratch**: the costume editor makes vectors when it says *Convert to Bitmap* at the bottom.
- **Draw somewhere else**: Inkscape, Illustrator, Affinity or Figma. Save as SVG and upload it.
- **You only have a PNG**: trace it. In Inkscape that is **Path**, **Trace Bitmap**, with *Multicolor*. Flat drawings with outlines, like most FNF art, turn out well. Blurry or painted art does not.

!!! warning "Keep it simple"
    A traced picture can have thousands of points. Scratch has to draw them all once, so remove speckles and keep a character frame below about 100 KB. Leave out blur, masks and text, because the costume editor of Scratch can not handle them.

<h2 id="sharp">Draw it bigger than you need</h2>

Scratch keeps a few sizes of every vector ready and shrinks the next bigger one. It looks best when the costume is a bit bigger than it appears. So all characters and notes here are drawn 1.4 times too big and shown at 71%.

For your own character: draw it 1.4 times too big, then set the size to 0.714 in the [Character Editor](characters.html#editor). When you leave the size at 1, everything still works.

## The pictures of the menus

They are the costumes of `Engine//Paint`. Any sprite can show them with the block [paint](scripts.html#pictures). Here is what is in there:

| Costumes | What |
|---|---|
| `button`, `card`, `capsule`, `tab`, `tile` | the plates of the menus. The chosen one is called `card on 1` to `card on 3`: three drawings of the same thing, so it wobbles |
| `menu play 1` to `3`, `menu play on 1` to `3` | the words of the main menu, normal and chosen |
| `icon play`, `pic story`, `mod drunk` | the stickers on the buttons, the cards and the tiles of the modifiers |
| `strip top`, `strip bottom`, `side`, `panel wide` | the black shapes that hold the text |

Pictures drawn in red can get another color from the block: 0 is red, 67 green, 133 blue.

The drawing behind the menus is the costume `paper` of `Menus//Background`. It is drawn in reds for the same reason. The record of Freeplay (`disc`) and the paint behind the dancers (`splat`) are in the same sprite.

The letters are the costumes of `Engine//Text`. There are two fonts: the hand-drawn letters of the base game (three drawings of each) and VCR OSD Mono by MrManet.
''')

page('note-types', 'Note types', 'Add things', r'''
Note types are in `Scripts//Note Types`. One block is one type.

![The note types](img/code-notetypes.png)

Use a type by writing its name at the end of a chart line: `9600 5 0 hurt`. In the Chart Editor, press ++c++.

| Value | Meaning |
|---|---|
| note type | the name |
| health when hit | percent of the health bar, such as 12 or -15. Empty = like a normal note |
| when missed | the same for a missed note |
| avoid it? | `yes` = the player must not hit it. Letting it pass is fine, and botplay skips it |
| animation ending | added to the animation: `-alt` plays `singLEFT-alt`. `none` = no animation |
| costumes | leave it empty for normal arrows, or see below |
| hue, brightness | color effects, like the ones in Scratch |

## Own pictures

Write a word such as `fire` into **costumes**. Then add costumes named `fire left`, `fire down`, `fire up` and `fire right` to the sprite `Gameplay//Notes`.

## Own effects

For anything else, answer the hook `onNoteHit` and check `hit.type`. This script steals health when the opponent hits a note:

![A script that answers onNoteHit](img/code-script-hit.png)
''')

page('events', 'Events', 'Effects', r'''
Events are lines in the list `events` of a song: `time name value1 value2 ...`

```
0 FocusCamera opponent
16b ZoomCamera 1.3 2 quadOut
32b Flash white 1
32b Mod drunk 100 4 sineOut
```

The time is in milliseconds, or in beats with a `b`. Lengths are always in **beats**, so they fit the music at any BPM.

## All events

| Event | Values | What it does |
|---|---|---|
| `FocusCamera` | who, beats, ease | looks at the player, opponent or girlfriend. Without beats it follows softly |
| `ZoomCamera` | zoom, beats, ease | 1 is the normal zoom of the stage |
| `CameraBop` | every, power | a bump every so many beats. Normal is `4 1`, off is `4 0` |
| `Bop` | power | one bump right now |
| `Shake` | power, beats | shakes the camera |
| `Flash` | color, beats | white, black, red, blue, green, yellow or purple. Add your own colors as costumes of `Engine//Overlay` |
| `PlayAnimation` | who, animation | for example `PlayAnimation player hey` |
| `ChangeCharacter` | who, new id | swaps a character |
| `Move` | who, x, y, beats, ease | walks a character to a new spot |
| `FadeCharacter` | who, amount, beats | 0 is solid, 100 is invisible |
| `ScrollSpeed` | factor, beats, ease | 1 is the normal speed of the song, 2 is twice as fast |
| `SetBPM` | bpm | for songs that change their tempo |
| `SetHealth` | percent | 50 is the middle |
| `Mod` | modifier, percent, beats, ease, side | bends the notes. See [Modcharts](modcharts.html) |
| `ModReset` | beats, ease | all modifiers back to 0 |

**who** is `player`, `opponent` or `girlfriend`. The names `bf`, `dad` and `gf` work too.

## Eases

An ease is the shape of a movement: `linear`, or one of these words

`sine` `quad` `cube` `quart` `quint` `expo` `circ` `back` `elastic` `bounce`

plus `In` (starts slowly), `Out` (ends slowly) or `InOut` (both). For example `cubeOut` or `elasticInOut`. Without an ease, the movement is linear.

## Start an event from a script

Every song sprite and `Scripts//Example Script` has the block **run event**. It runs any event right now, with the same values:

![run event in a script](img/code-script-beat.png)

## Your own events

An event the engine does not know is sent to your scripts as the hook `onEvent`. Write `32b MyOwnEvent 1` into the event list and answer it:

![A script that answers onEvent](img/code-script-event.png)
''')

page('modcharts', 'Modcharts', 'Effects', r'''
A modchart moves and bends the notes. It is made of events with the name `Mod`:

```
time Mod modifier percent beats ease side
```

`32b Mod drunk 100 4 sineOut` means: from beat 32 on, "drunk" goes to 100 percent within 4 beats. **side** is `player`, `opponent` or `both`. Leave it out for both. `ModReset 2 quadOut` brings everything back to 0.

The song **Modchart Demo** at the end of Freeplay shows many of them. Its `events` list is a good place to steal from.

<h2 id="editor">The Modchart Editor</h2>

Press ++7++ in the main menu and open the card **Modcharts**. The notes at the top move exactly like in the song. The events are on the timeline below them, and the long bar shows how many beats an event takes.

![The modchart editor](img/modchart-editor.webp)

| Key | What it does |
|---|---|
| ++left++ ++right++, mouse on the timeline | walks through the song. When an event is chosen, ++up++ ++down++ change its value |
| ++a++ ++d++ | previous or next event |
| ++w++ ++s++ | previous or next value: modifier, percent, beats, ease, side |
| ++t++ | types the value |
| ++v++ ++b++ | adds or deletes an event |
| ++c++ | copies the event to the red line |
| ++q++ ++e++ | moves the event |
| ++z++ | changes the grid |
| ++space++ | plays the song |
| ++n++ | next song |
| ++enter++ | tests the song |
| ++x++ | saves and leaves |

The modifier `reset` is the event `ModReset`. All difficulties of a song share one modchart.

## Try them

<div id="playground" class="playground"><canvas id="pg" width="480" height="480" role="img" aria-label="Preview of the notes"></canvas><div class="pg-side"><div id="pg-list"></div><p><button class="btn ghost" id="pg-reset">Reset</button></p><pre id="pg-code"></pre></div></div>

## All modifiers

100 is the normal strength. You can go higher or below 0.

| Modifier | What it does |
|---|---|
| `x` `y` | moves all lanes, in Scratch units instead of percent |
| `x1` to `x4`, `y1` to `y4` | moves one lane, in Scratch units |
| `angle` | turns the arrows, in degrees |
| `rotate` | turns the whole field around its middle, in degrees |
| `confusion` | the arrows spin with the beat |
| `dizzy` | notes spin while they come closer |
| `reverse` | 100 = the other scroll direction |
| `split` | right half reversed |
| `cross` | the two middle lanes reversed |
| `alternate` | every second lane reversed |
| `center` | the strums move to the middle of the screen |
| `flip` | swaps left and right |
| `invert` | swaps neighbours |
| `drunk` | lanes sway from side to side |
| `tipsy` | strums bob up and down |
| `beat` | lanes jump on every beat |
| `wave` | notes get faster and slower on their way |
| `boost` | notes speed up near the strums |
| `brake` | notes slow down near the strums |
| `speed` | adds to the scroll speed of this side |
| `tornado` | notes twist through all lanes |
| `zigzag` | notes zigzag |
| `bounce` | notes bounce to the side |
| `bumpy` | notes grow and shrink on their way |
| `mini` | everything smaller. 100 is half the size, negative is bigger |
| `hidden` | notes fade out before they arrive |
| `sudden` | notes appear late |
| `blink` | everything blinks with the beat |
| `alpha` | makes notes and strums see-through, 100 is invisible |
| `stealth` | the same for the notes only |
| `dark` | the same for the strums only |

Players can turn modcharts off in the options.

## Invent a modifier

1. Add its name to the list of **add modifier** blocks in `Gameplay//Events and Modchart`. Put it at the **end**.
2. In `Gameplay//Notes`, add a line to **load the modifiers** that reads its number.
3. Use it in **bend lane**. There you can change `p.x`, `p.y`, `p.size`, `p.angle` and `p.ghost`. `my.d` is the distance to the strum.
''')

page('scripts', 'Scripts and hooks', 'Effects', r'''
A script is a sprite with your own code. Duplicate `Scripts//Example Script`, set `script.on` to 1 and change what you like.

Scripts work with **hooks**. A hook is a message the engine broadcasts when something happens. Use the block *when I receive*.

![A script on the beat](img/code-script-beat.png)

## Hooks

| Hook | When | Useful variables |
|---|---|---|
| `onCreate` | the song is loaded, before the countdown | `song.id`, `song.difficulty` |
| `onCountdownTick` | three, two, one, go | `countdown.step` (1 to 4) |
| `onSongStart` | the music starts | |
| `onBeatHit` | every beat | `beat.current` |
| `onStepHit` | every quarter beat | `step.current` |
| `onUpdate` | every frame, in every screen | `engine.dt`, `engine.clock`, `game.state` |
| `onNoteHit` | somebody hit a note | `hit.side` (player or opponent), `hit.lane`, `hit.type`, `hit.rating`, `hit.ms` |
| `onNoteMiss` | the player missed | `miss.lane`, `miss.type` |
| `onEvent` | an event the engine does not know | `event.name`, `event.value1` to `event.value5` |
| `onPause`, `onResume` | the pause menu | |
| `onGameOver` | the player lost | |
| `onSongEnd` | the song is over | `play.score` |

Hooks go to **all** sprites. Start with an `if song.id = ...` when the code belongs to one song.

## Variables you can read and change

| Variable | Meaning |
|---|---|
| `play.health` | 0 to 2, starts at 1 |
| `play.score`, `play.combo`, `play.misses`, `play.accuracy` | the numbers of this round |
| `song.time` | position in the song in milliseconds |
| `song.beat`, `song.step` | the same in beats and steps, with decimals |
| `song.speed` | the scroll speed right now |
| `cam.x`, `cam.y`, `cam.zoom` | the camera |
| `game.mode` | `story`, `freeplay`, `marathon`, `endless`, `survival` or `chart` |
| `screen.top` | the upper edge of the screen, 180 or 135 in [widescreen](widescreen.html) |
| `role.x`, `role.y`, `role.ghost`, `role.scale` | lists: item 1 is the player, 2 the opponent, 3 girlfriend |
| `strum.x`, `strum.y` | lists with the 8 strums, read only |
| `mod.values` | the numbers of all modifiers |
| `input.held`, `input.pressed` | lists: is lane 1 to 4 held or just pressed? |

## Run any event

The block **run event** starts all [events](events.html) from code. Leave the values you do not need empty.

## Write text

The block **write** puts text on the screen for one frame. Use it in `onUpdate`.

![Writing text](img/code-script-update.png)

- align: `left`, `center` or `right`
- style: `white`, `dim`, or a color: `red` `orange` `yellow` `green` `cyan` `blue` `purple` `pink` `rose`
- add `bold` for the hand-drawn menu letters and `wave` to make the letters dance: `bold pink`, `bold wave`
- size: 100 makes capital letters 17 units high (`bold`: 26)

Set `draw.fade` (0 to 100) before the block to make the text see-through, and back to 0 after it.

<h2 id="pictures">Show pictures</h2>

**The easy way**: the block **paint** shows a costume of `Engine//Paint` for one frame. Add your own pictures to that sprite. Later pictures lie on top of earlier ones. You do not have to hide or clean up anything.

**With your own sprite**: your script sprite can have costumes and move like any other sprite. To put it in the right place between the others, answer one of the layer broadcasts with *go to front layer*. They are sent from back to front:

`layer 00 backdrop`, `layer 01 stage back`, `layer 02 girlfriend`, `layer 03 stage middle`, `layer 04 opponent`, `layer 05 player`, `layer 06 stage front`, `layer 07 lane darkness`, `layer 08 health bar`, `layer 09 long notes`, `layer 10 strums`, `layer 11 notes`, `layer 12 splashes`, `layer 12 popups`, `layer 13 menu pictures`, `layer 14 icons`, `layer 14 text`, `layer 15 overlay`, `layer 16 song card`, `layer 17 song card letters`

| It should stick to | Position | Size |
|---|---|---|
| the world | *x * cam.scale - cam.px* and *y * cam.scale - cam.py* | *100 * cam.scale* |
| the screen | *x * hud.scale* and *y * hud.scale* | *100 * hud.scale* |

Hide yourself when you receive `state: leave`.

## Smooth movement

Let things glide to their goal instead of jumping there: *change my.x by (goal - my.x) * ease.mid*. The three variables `ease.slow`, `ease.mid` and `ease.fast` are made for this. They take the frame rate into account, so it looks the same at 30 and 60 frames per second.

`menu.pulse` is 1 on every beat and falls to 0 before the next one. Add a bit of it to a size and it bounces with the music, in menus and in songs.

!!! tip "Three rules for clean scripts"
    1. Measure time with `engine.dt` or `song.time`, never by counting frames.
    2. Do not use *wait* in `onUpdate`. The next frame would restart the script.
    3. Name your own variables with a word in front, like `boss.health`.
''')

page('menus', 'Menus and screens', 'Change the engine', r'''
Every screen is a **state** with its own sprite in `Menus//`. The variable `game.state` holds the name of the current one:

`title`, `main menu`, `play menu`, `story menu`, `freeplay`, `modifiers`, `options`, `credits`, `play`, `pause`, `game over`, `results`, `editors`, `character editor`, `chart editor`, `modchart editor`, `stage editor`, `week editor`, `song editor`

![The main menu](img/mainmenu.webp)

## Go to another screen

Set `game.next` to the name and broadcast `state: change`. Three strokes of paint cover the screen, the old screen gets `state: leave`, the new one gets `state: enter`, and the paint moves on. In the menus the block **open the screen** does this for you.

![How screens change](img/code-state.png)

## Add a button to the main menu

Add one item to each of these lists. The buttons make room by themselves.

| List | Content |
|---|---|
| `menu.items` | the word on the button |
| `menu.screens` | the state it opens |
| `menu.pictures` | the drawn word in `Engine//Paint`: `play` means `menu play 1` to `3`, and `menu play on 1` to `3` for when it is chosen. Use `-` if you have no drawing, then the word is written in the bold letters |
| `menu.icons` | a sticker of `Engine//Paint`, without the word icon: `play` means `icon play` |
| `menu.hues` | its color, 0 to 200 |
| `menu.help` | the line at the bottom |

The dancer next to the buttons is the character in the variable `menu.dancer`.

## Make a new screen

1. Duplicate `Menus//Credits`. It is the smallest one.
2. Replace `credits` with your own name everywhere.
3. Add a button to the main menu, or a card to `Menus//Card Menus`.

Every menu has the same **menu toolbox** at the end of its code:

| Block | What it does |
|---|---|
| `strips` | the strips at the top and bottom, with title and help |
| `slide item` | sets `ui.slide`: 1 while the item is outside, 0 when it has arrived. Add *300 * ui.slide* to an x position and it slides in |
| `chosen picture` | shows a picture that has three drawings, so it wobbles |
| `measure in bold letters` | how wide some words are, so you can put something next to them |
| `menu character in role` | puts a character into the menu. It dances to the music |
| `menu sound` | `scroll`, `confirm` or `cancel` |
| `open the screen` | changes the screen |

Pictures and words are drawn with [paint and write](scripts.html#pictures), once per frame. For the keys, use `ui.up`, `ui.down`, `ui.left`, `ui.right`, `ui.accept`, `ui.back` and `ui.click`. They are 1 for one frame.

## The background

`Menus//Background` shows the pencil drawing behind all menus. Set these when your screen opens:

| Variable | Meaning |
|---|---|
| `back.look` | `color`, `dark` for dark grey, or `none` for black |
| `back.hue` | the color, 0 to 200. It changes softly |
| `back.prop` | a thing behind the character: `disc`, `splat` or empty. `back.prop_x`, `back.prop_y` and `back.prop_size` place it |
| `back.band` | 1 shows the yellow band of the story menu |
| `back.move` | change this number when another item is chosen, and the drawing moves a little |

## Change the title screen

The intro is in `Menus//Title`. Every line shows from one beat of the menu music to another.

![The intro](img/code-title.png)

The random lines are in the list `intro.lines`, with `--` where the text breaks. The logo and the dancer are costumes of the same sprite.

## Other things people like to change

| What | Where |
|---|---|
| the name of the engine | the variable `engine.name` |
| the menu music | `Engine//Menu Music`: add a sound, change its name, length and BPM in the first script |
| the credits | the list `credits.lines`. A `*` makes a headline |
| the score line | `Gameplay//HUD`, block **write the HUD** |
| the box with the song name | `Gameplay//Song Card`, block **write the words on the card** |
| timing windows, points and health | `Gameplay//Notes`, block **judge the hit** |
| the arrows | the costumes of `Gameplay//Notes` and `Gameplay//Strums` |
| the rating pictures | the costumes of `Gameplay//Ratings` |
| sounds | `Engine//Sounds`. Play one with `sfx.name` and the broadcast `sfx: play` |
''')

page('options', 'Options', 'Change the engine', r'''
![The options](img/options.webp)

@@OPTIONS@@

## Add your own option

1. Open `Menus//Options`. The first script has one block per option.
2. Copy a block and change it. The option shows up in the menu by itself.
3. Read it in your script: *item (item # of `your key` in `options.key`) of `options.value`*.

| Kind | Values |
|---|---|
| `toggle` | 0 is off, 1 is on |
| `number` | uses min, max and step |
| `choice` | the texts in **choices**, separated by `/`. The value counts from 0 |
| `key` | a control |

A new word in the first value makes a new section.

Options keep their values until the page is closed. When you save the project, the current values are saved as well, so set them back before you share it.
''')

page('how-it-works', 'How it works', 'Change the engine', r'''
You do not need this page to make mods. It is for people who want to change the engine itself.

## Start

`Engine//Core` runs when the green flag is clicked:

1. it empties all lists and broadcasts `options: setup`
2. it broadcasts `mods: setup`. Now every song, character, stage, week and note type adds itself to the lists `songs.id`, `characters.id`, `stages.id`, `weeks.id` and `types.id`
3. it starts the main loop and opens the title screen

## One frame

There is one loop for the whole engine. It sends these broadcasts in this order, once per frame:

| Broadcast | Who answers | What happens |
|---|---|---|
| `frame: input` | Input | reads the keys |
| `frame: song` | Song Clock | works out `song.time` and the beat |
| `frame: events` | Events and Modchart | runs events, moves tweens and the camera |
| `frame: notes` | Notes | hits, misses, long notes, health |
| `frame: hooks` | Core | sends the waiting hooks |
| `onUpdate` | your scripts | |
| `frame: camera` | Events and Modchart | moves the camera to its goal |
| `frame: draw` | everybody | shows costumes and writes down pictures and text |
| `frame: paint` | Paint | shows all pictures |
| `frame: icons` | Characters | shows health icons in menus |
| `frame: text` | Text | writes all text |

The song, events and notes steps only run while playing.

## Loading a song

When the state `play` starts, the Song Clock sends `song: load` (the song gives its chart), `song: prepare` (everybody goes back to the start), `stage: load`, `song: make characters`, `camera: place`, the layers, then `song: warm up`, and at last the hook `onCreate`.

**Warming up** means that every pose is shown once behind the paint. Scratch draws a vector the first time it is needed, and that would make the song stutter.

## Time

Everything uses seconds and milliseconds, never frames. The game plays the same at 30 and at 60 frames per second. `song.time` comes from the timer and is lined up with the frame in which the music starts.

## Why pausing is special

Scratch can not pause a sound, and it can not start one in the middle. While the game is paused, the music is muted and goes on at 1/8 of its speed. After about 12 seconds it would be too far ahead. Then it is started again and rushes silently to the right place. If you resume in that moment, you see "Get ready" for a little while.

## Limits of Scratch

| Limit | What the engine does |
|---|---|
| 300 clones | notes, pictures and letters reuse their clones. A normal song needs about 200, so there is room for about 100 of your own |
| sprites can not leave the stage | anything outside is hidden |
| sprites stand on whole units only | everything that belongs together is moved by the same whole number, so nothing trembles |
| the first look at a vector is slow | all poses are shown once while the song loads |
| clones have their own copy of "for this sprite only" lists | shared data is always global |
| a project file must be below 5 MB, a sound or picture below 10 MB | long charts and many costumes count. The project starts at about 4 MB without its assets |

## Names

`song.` `play.` `cam.` `role.` and so on are global. `my.` means "for this sprite only". Two sprites can both have a `my.id`.
''')

page('chart-converter', 'Chart Converter', 'Tools', r'''
Turns charts of other engines into the lists of this one. Everything happens in your browser, nothing is uploaded.

<label class="drop"><input type="file" id="cc-files" multiple accept=".json,.osu"><b>Choose the chart files or drop them here</b><span>You can choose several files at once</span></label>
<p id="cc-status" class="status" role="status"></p>
<div id="cc-out"></div>

## Which files?

| Engine | Files |
|---|---|
| V-Slice (the official game) | `song-chart.json` and `song-metadata.json` together |
| Psych Engine, Kade Engine, the old game | one file per difficulty, plus `events.json` if there is one |
| Codename Engine | the chart files, plus `meta.json` |
| osu!mania | `.osu` files with 4 keys |

## How to use the result

1. Save the text files.
2. Open your song sprite in Scratch and tick the box next to the list `chart.1`.
3. Right-click the list on the stage, choose **import** and pick the file.
4. Do the same with the other lists, then untick the boxes.

Events the engine does not know are kept with their old name. They do nothing until a script answers them with [`onEvent`](events.html).
''')

page('song-maker', 'Song Maker', 'Tools', r'''
Makes a finished song sprite from your music and chart. Everything happens in your browser, nothing is uploaded.

<div class="form">
<label class="drop"><input type="file" id="sm-chart" multiple accept=".json,.osu"><b>1. Chart files</b><span>V-Slice, Psych, Kade, Codename or osu!mania. Leave it empty to chart in the editor</span></label>
<div class="row3">
<label class="drop"><input type="file" id="sm-inst" accept="audio/*,.ogg,.mp3,.wav"><b>2. Inst</b><span>the music, needed</span></label>
<label class="drop"><input type="file" id="sm-voices" accept="audio/*,.ogg,.mp3,.wav"><b>3. Voices, player</b><span>or the only voice file</span></label>
<label class="drop"><input type="file" id="sm-voices2" accept="audio/*,.ogg,.mp3,.wav"><b>4. Voices, opponent</b><span>if it is a separate file</span></label>
</div>
<div class="grid">
<label>Title<input type="text" id="sm-title" placeholder="My Song"></label>
<label>Id<input type="text" id="sm-id" placeholder="my-song"></label>
<label>Artist<input type="text" id="sm-artist"></label>
<label>BPM<input type="number" id="sm-bpm" value="100" min="1" step="any"></label>
<label>Player<input type="text" id="sm-player" value="bf"></label>
<label>Opponent<input type="text" id="sm-opponent" value="dad"></label>
<label>Girlfriend<input type="text" id="sm-gf" value="gf"></label>
<label>Stage<input type="text" id="sm-stage" value="mainStage"></label>
<label>Difficulties<input type="text" id="sm-diffs" value="normal"></label>
<label>Scroll speeds<input type="text" id="sm-speeds" value="1.5"></label>
<label>Freeplay color <span id="sm-swatch" class="swatch"></span><input type="range" id="sm-color" min="0" max="199" value="130"></label>
</div>
<p><button class="btn" id="sm-go">Make the sprite</button></p>
<p id="sm-status" class="status" role="status"></p>
</div>

## Then

1. In Scratch, hover over the round **Choose a Sprite** button and click **Upload Sprite**.
2. Click the green flag. The song is in Freeplay.
3. The characters and the stage must exist in the project. A name that does not exist leaves its place empty.

!!! warning "Only use music you may share"
    Scratch projects are public when you share them. Ask the musician, or credit them when their rules allow it.
''')

page('character-maker', 'Character Maker', 'Tools', r'''
Makes a character sprite from a Sparrow atlas: a PNG with all frames and an XML file with their places. Psych, Kade, Codename and the official game use this format. Everything happens in your browser.

<div class="form">
<div class="row3">
<label class="drop"><input type="file" id="ch-png" accept="image/png"><b>1. Picture (PNG)</b><span>needed</span></label>
<label class="drop"><input type="file" id="ch-xml" accept=".xml"><b>2. Frames (XML)</b><span>needed</span></label>
<label class="drop"><input type="file" id="ch-json" accept=".json"><b>3. Psych character (JSON)</b><span>optional: brings names, speeds and offsets</span></label>
</div>
<label class="drop"><input type="file" id="ch-icon" accept="image/png"><b>4. Health icon (PNG)</b><span>optional: one picture, or two next to each other</span></label>
<div class="grid">
<label>Id<input type="text" id="ch-id" placeholder="my-character"></label>
<label>Bar color<input type="color" id="ch-color" value="#AF66CE"></label>
<label>The drawing looks to the<select id="ch-side"><option value="right">right (like dad)</option><option value="left">left (like bf)</option></select></label>
<label>Size<input type="number" id="ch-scale" value="1" min="0.1" max="8" step="0.05"></label>
<label>Costumes<select id="ch-sharp"><option value="1">Keep every pixel (sharper)</option><option value="0">Bitmaps (loads faster)</option></select></label>
</div>
<div id="ch-table"></div>
<datalist id="ch-names"><option>idle<option>danceLeft<option>danceRight<option>singLEFT<option>singDOWN<option>singUP<option>singRIGHT<option>singLEFTmiss<option>singDOWNmiss<option>singUPmiss<option>singRIGHTmiss<option>hey<option>cheer<option>firstDeath<option>deathLoop<option>deathConfirm</datalist>
<p><button class="btn" id="ch-go">Make the sprite</button></p>
<p id="ch-status" class="status" role="status"></p>
</div>

## Then

1. In Scratch, hover over **Choose a Sprite** and click **Upload Sprite**.
2. Write the id into the setup blocks of a song.
3. Open the [Character Editor](characters.html#editor) and check every animation. Without a Psych JSON the poses are lined up at their feet, which is only a first guess.

Every frame becomes a costume. Untick animations you do not need, because a Scratch project gets slow to load with thousands of costumes.

**Keep every pixel** puts the frames into vector costumes at their full size, so they stay as sharp as the original picture in full screen. Without it they are normal bitmaps. Those load faster, which is better for characters with hundreds of frames. For lines that are sharp at any size, [draw or trace real vectors](art.html).
''')

page('executable-maker', 'Executable Maker', 'Tools', r"""
Turns a Scratch project into a real program: an `.exe` with its files sorted like a Friday Night Funkin' mod. There is no browser and no Electron inside. The blocks run in a small player made for this engine, and it plays the same as in Scratch, only faster. Everything on this page happens in your browser, nothing is uploaded.

## Make the game

<div class="form">
<label class="drop"><input type="file" id="ex-file" accept=".sb3"><b>1. Your project (.sb3)</b><span>Whisker Engine, or any other Scratch project</span></label>
<div class="grid">
<label>Name<input type="text" id="ex-title" placeholder="My Game"></label>
<label>For<select id="ex-system"><option value="windows">Windows</option><option value="linux">Linux</option><option value="both">Windows and Linux</option></select></label>
<label>Stage size<input type="text" id="ex-stage" value="640x360" list="ex-stages"></label>
<label>Window<select id="ex-window"><option value="540">small</option><option value="720" selected>normal (720p)</option><option value="1080">big (1080p)</option></select></label>
<label>Frames per second<select id="ex-fps"><option value="display">as many as the screen shows</option><option value="60">60</option><option value="30">30 (like Scratch)</option></select></label>
<label>Remember<input type="text" id="ex-save" placeholder="high score, coins"></label>
</div>
<datalist id="ex-stages"><option>640x360<option>480x360</datalist>
<p><label><input type="checkbox" id="ex-smooth" checked> Smooth movement</label> &nbsp; <label><input type="checkbox" id="ex-full"> Start in full screen</label></p>
<label class="drop"><input type="file" id="ex-icon" accept="image/png,image/jpeg"><b>2. Icon (PNG)</b><span>optional, best with 256 x 256 pixels</span></label>
<p><label><input type="checkbox" id="ex-exe-icon"> Put the icon on the .exe file too</label></p>
<p><button class="btn" id="ex-go">Make the game</button></p>
<p id="ex-status" class="status" role="status"></p>
</div>

1. Unpack the zip. The program needs the `assets` folder next to it.
2. Start the game. ++f11++ switches to full screen.
3. Windows shows a blue warning for programs that are not signed. Click **More info**, then **Run anyway**. Tell your players about it.
4. *Windows cannot access the specified device, path, or file* means that an antivirus is still checking the game. Some do that once with every program they have never seen. Wait a few minutes and start it again.

Your **icon** is always shown in the window of the game. The file itself keeps the arrow of Whisker Engine, so the program is exactly the same in every game. Windows trusts a program more when many people have started the same file. With your icon on the file it is a new, unknown program, and the warnings stay longer.

**Remember** lists the variables and lists that are kept when the game is closed, separated by commas. `scores.*` means all names that start with `scores.`. For Whisker Engine the options, keys and scores are already filled in.

## The folder

```
Whisker Engine/
  Whisker Engine.exe
  config.json                          window, frames per second, what is remembered
  assets/
    songs/bopeebo/Inst.mp3             music and voices
    data/bopeebo/bopeebo-hard.json     charts, in the format of Psych Engine
    data/bopeebo/events.json
    data/bopeebo/meta.json             BPM, artist, characters, stage, speeds
    characters/dad.json                animations and their speeds
    images/characters/dad/             one picture for every frame
    images/icons/icon-dad.svg
    stages/mainStage.json
    images/stages/mainStage/
    weeks/week1.json
    images/storymenu/week1.svg
    images/notes, images/ui, images/menus, images/fonts
    sounds, music
    scripts/                           the blocks of the engine
  mods/
    My Mod/
```

Change a file, start the game again, and the change is there. A picture may be replaced by an SVG, PNG or JPG, and a sound by an MP3, OGG or WAV. The new file is fitted into the size of the old one, so a picture with twice the pixels is simply sharper.

In other Scratch projects, sprites called `Folder//Name` get the folder `images/Folder/Name`.

## Mods

A mod is a **folder** inside `mods`. It has the same folders as `assets`, but only holds what it adds or changes:

```
mods/
  modsList.txt                         "My Mod|1" is on, "My Mod|0" is off
  My Mod/
    pack.json
    songs/my-song/Inst.ogg, Voices.ogg
    data/my-song/my-song.json, my-song-hard.json, events.json
    characters/my-guy.json
    images/characters/my-guy.png, my-guy.xml
    images/icons/icon-my-guy.png
    stages/my-stage.json
    weeks/my-week.json
    images/storymenu/my-week.png
```

This is the layout of Psych Engine, and its files are understood, so many Psych mods work when you copy their folder into `mods`:

| File | What is used |
|---|---|
| charts | Psych 0.6, 0.7 and 1.0, and the older engines. All difficulties, up to four |
| events | the usual ones, like in the [Chart Converter](chart-converter.html) |
| characters | JSON with PNG and XML: animations, offsets, speed, size, icon and bar color |
| stages | positions, zoom and pictures from the JSON, and simple pictures from Lua |
| weeks | songs, colors, characters, title picture |
| Lua and HScript | not run |

What you change in the [editors](editors.html) of the game lands in the mod `My Edits`.

A mod can also replace a single file. `mods/My Mod/images/characters/bf/idle 1.png` changes one frame of Boyfriend, and `mods/My Mod/data/fresh/fresh-hard.json` changes one chart. When two mods change the same file, the upper one in `modsList.txt` wins. `log.txt` next to the game names files that are missing.

## Make a mod folder

Songs, characters, stages, weeks and scripts you made in Scratch become a mod folder here. Drop in their `.sprite3` files, or your whole project and pick what belongs to the mod.

<div class="form">
<label class="drop"><input type="file" id="md-files" accept=".sprite3,.sb3" multiple><b>Sprites (.sprite3) or a project (.sb3)</b><span>more than one is fine</span></label>
<div id="md-list"></div>
<div class="grid">
<label>Name of the mod<input type="text" id="md-name" placeholder="My Mod"></label>
<label>Description<input type="text" id="md-text"></label>
</div>
<p><button class="btn" id="md-go">Make the mod folder</button></p>
<p id="md-status" class="status" role="status"></p>
</div>

The [Song Maker](song-maker.html) and the [Character Maker](character-maker.html) make `.sprite3` files that fit in here.

## Good to know

- `config.json` can be changed at any time. `"fps"` is a number or `"display"`, `"fullscreen"` is true or false.
- Text to speech, video, translate and hardware blocks do nothing, and a microphone is never used. All other blocks work, also pen and music.
- The player needs a graphics driver with OpenGL 3.3. Every computer of the last ten years has it.
- Someone who gets your game can open its files. That is how mods of Friday Night Funkin' work too.

!!! warning "Only share what you may share"
    The art and music of the base game belong to The Funkin' Crew. Keep the credits, and do not sell a game that uses them.
""")

page('faq', 'Questions and problems', 'Help', r'''
**My song is not in Freeplay.** Click the green flag again: sprites introduce themselves only at the start. Check that the first script of the song still begins with *when I receive mods: setup*.

**The song shows up twice, or its id ends in "-copy".** Two sprites have the same id. Change one of them.

**The song starts, but there are no notes.** The chart is in the wrong list. The first difficulty is `chart.1`, the second `chart.2`. Also check that there are spaces and no commas between the values.

**The notes do not fit the music.** Is the BPM right? Is there silence at the start of an MP3 that was not in the original file? You can move everything with **Note Offset** in the options, but it is better to fix the file.

**A character is invisible.** Its id in the song is different from the id in the character sprite, or there is no costume called `idle 1`.

**A character floats or stands in the floor.** Open the Character Editor, press ++o++ until it says *whole character*, and move it onto the floor line.

**The poses of a character jump around.** The centre point has to be at the same spot of the body in every costume. Small jumps are easy to fix in the Character Editor.

**My pictures are blurry.** Bitmaps get soft when the camera zooms in. Use [vectors](art.html).

**My changes in the editors are gone.** The editors change the lists of the project, so the project has to be saved afterwards.

**Scratch says the project is too large.** The code and all lists together may have 5 MB. The [editors](editors.html) are 0.9 MB of it, so delete the ones you do not need. Then remove songs you do not need, or costumes you never use. A single sound or picture may have 10 MB.

**It lags.** Turn off Note Splashes and Rating Popups in the options, and set Lane Darkness to 0. Close other tabs. Long notes and many letters on the screen cost the most.

**Can I make an .exe?** Yes, with the [Executable Maker](executable-maker.html). It does not use Electron, and the finished game has a `mods` folder.

**Windows says it "cannot access the specified device, path, or file".** The game is fine. An antivirus holds new programs back until it has checked them, for example ESET LiveGuard. It says so in its own notifications. Wait a few minutes and start the game again. You do not have to turn anything off.

**Can I use this for my own mod?** Yes. Please keep the credits screen and add yourself to it.

## Credits

Friday Night Funkin' is made by [The Funkin' Crew](https://github.com/FunkinCrew/Funkin): ninjamuffin99, PhantomArcade, evilsk8r, Kawai Sprite and many others. Its code is under the Apache 2.0 license. **Its art and music belong to The Funkin' Crew**, all rights reserved. This engine is a fan project and is not connected to them. Keep these credits when you share a mod that uses their assets, and do not make money with it.

The menus and the modes are inspired by Mic'd Up by Verwex. More ideas came from Psych Engine, Codename Engine, Kade Engine, V-Slice and NotITG. The hand-drawn letters are those of the base game. The other font is VCR OSD Mono by Riciery Leal (MrManet), free to use.
''')
