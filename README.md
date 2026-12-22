<h1 align="center"><img src="wiki/assets/logo.svg" alt="Whisker Engine" width="440"></h1>

A modular Friday Night Funkin' engine made in vanilla Scratch, with a wiki and the Executable Maker, which turns any .sb3 into a native program.

- **Play or mod it:** [Releases](https://github.com/TheSquiggle/whisker-engine/releases/latest)
- **Wiki and Executable Maker:** [thesquiggle.github.io/whisker-engine](https://thesquiggle.github.io/whisker-engine/)

## Folders

| Folder | What is inside |
|---|---|
| `src`, `lang`, `build` | the engine, the language it is written in, and the scripts that turn it into an .sb3 |
| `assets` | pictures and sounds |
| `player` | the native player (Rust) |
| `wiki` | the source of the wiki. The finished pages are in the branch `gh-pages` |
| `rig`, `tests` | tests in the real Scratch VM and in the player |

`Whisker Engine.sb3` belongs into `game/`, `player.exe` and `player-linux` into `player/built/`. All three are in the release. `python player/make.py` builds the player on your own computer (it needs Rust, and the Windows SDK for the icon), and `python player/make.py --linux` builds the Linux one from any computer (it needs Rust and Zig).

## Credits

Friday Night Funkin' is made by [The Funkin' Crew](https://github.com/FunkinCrew/Funkin): ninjamuffin99, PhantomArcade, evilsk8r, Kawai Sprite and many others. **Its art and music belong to The Funkin' Crew**, all rights reserved. This engine is a fan project and is not connected to them. Keep these credits when you share a mod that uses their assets, and do not make money with it.

The menus and the modes are inspired by Mic'd Up by Verwex. More ideas came from Psych Engine, Codename Engine, Kade Engine, V-Slice and NotITG. The hand-drawn letters are those of the base game. The other font is VCR OSD Mono by Riciery Leal (MrManet), free to use.
