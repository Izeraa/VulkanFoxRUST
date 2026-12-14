# FoxHat Syntax

FoxHat is the 3D DSL, sibling of WolfStorm, and also the backend
language: logic, subjects and behavior behind the scene. Layers
organize the interface and the scene, Time says when things happen,
and the same code moves several characters at once, each in its own
layer. Filebox organizes the subjects/objects; Anderson does not
intend to model 3D — characters walk and animate, perhaps with
downloaded animations.

State: **prototype**. A JS parser exists (FoxHat/FoxHatParser.js).
There is no Rust parser yet, and the Rust examples use a second,
different syntax. Both are documented below so the choice can be made.

## Form 1 — layer / Time (implemented in JS)

    layer 5 {
      Time (00:00) {
          alice.animation("idle")
      }
      Time (00:05) {
          alice.animation("walk")
          alice.movex(0.5)m
      }
      Time (00:08) {
          alice.animation("jump")
      }
    }

    layer 6 {
      Time (00:05) {
          rabbit.run()
      }
    }

- layer N { ... } — a layer of the scene (3D layers are
  1-150; 3DMAX uses 1-200).
- Time (mm:ss) { ... } — when the commands inside happen.
- subject.command(...) — the subject, a dot, what happens.
  Learn one command, learn them all.
- A number glued after the closing parenthesis is the unit:
  `movex(0.5)m` means 0.5 meters.

This exact example was run through FoxHatParser.js and produces two
layers with the expected times, subjects, commands, arguments and
units.

Parser limits (regex based): the closing brace of `layer` must be at
the start of a line, or the layer is not found; a `Time` block cannot
contain `}` inside; each command needs parentheses.

### Commands

The JS library knows: animation, movex, movey, movez, run, jump, idle
(`FoxHatTypes.js`). Attribute groups: `transformatt`, `animationatt`
(`FoxHatAttributes3D.js`).

- alice.animation("walk") — change the subject animation.
  Filebox knows where the animation lives; the machine finds
  the file, blends the transition and plays it at the right
  time. Simple and practical: one command, no manual.
- alice.movex(0.5)m — move the subject 0.5 meters in x.
  The unit is written with the number.

## Libfoxhat.js — the single library that helps the writer

`FoxHat/Libfoxhat.js` joins in one file what is spread over
`FoxHatTypes.js`, `FoxHatAttributes3D.js`, `FoxHatTree.js`,
`FoxHatLexer.js` and `FoxHatParser.js`. Joining does not delete
anything: those files stay where they are (same names as Rust), and
`FoxHat.js` still gathers them with `require`. The lib is only a
helper for the person who writes FoxHat: commands, attribute groups,
the scene tree and the reader, in one `require`, with no `require`
of its own.

    const F = require('../FoxHat/Libfoxhat.js');

| Group | Exports |
|---|---|
| Types | `COMMANDS` |
| Attributes | `transformatt`, `animationatt` |
| Tree | `layer`, `time`, `subject` |
| Lexer | `tokenize` |
| Parser | `parse` (the layer / Time form above) |

It behaves exactly like the separate files (same exports, same
`parse` and `tokenize` results), so the parser limits listed above
apply to it too. The Build does not run it; FoxHat does not generate
output yet.

## Form 2 — scene (examples in FoxHat/Exemplos, not parsed yet)

    foxhat! {
        scene minima {
            set "Scenery/Sala";
        }
    }

The four examples (minima, cutscene, platformer, rpg) show a richer
language: `camera`, `lighting`, subjects bound to Filebox paths
(`alice = "Characters/Alice" { position (0m, 0m, 0m); }`), a `time`
block with `at 1s subject.command(...)`, `collider`, `zone`, `spawn`,
`rules` with input bindings, `on interact/enter(...) { ... }` and
embedded `rust { ... }` blocks. Units are written with the number
(`3m`, `90deg`, `0.5s`, `25m/s2`).

The files say they are read by `FoxHatParser.rs`, which does not
exist, and are not compiled by Rust.

**Open decision:** which form is the standard. Form 1 follows the
"struct blocks, simple to write" principle and is the one in the
docs; Form 2 is closer to a full game description. They can coexist
if layer/Time becomes the timeline part of a scene.

## Principles

Same as WolfStorm: syntax is very important, names in
English, struct blocks, simple to write and classic to
compile, complexity optional, low level always possible.
3D programs work with glib and Rust in layers; worlds/
(phases, scenarios) and assets/ (meshes, bitmaps) are meant to be
created by the build (not yet implemented, see WorldsAndAssets.md).

## Pipeline (planned)

    FoxHat source -> LynxLogic (translator) -> SpiderWeb (generator)
                  -> SpiderWeb.rs / .bin per phase -> loaded by the Hamster

LynxLogic walks the FoxHat tree and calls SpiderWeb per element;
SpiderWeb writes the Rust backend (data and logic) of each phase.
Both exist only as connections and empty preset files.
LeopardSkate is announced as the fast FoxHat backend (see TheZoo.md).
