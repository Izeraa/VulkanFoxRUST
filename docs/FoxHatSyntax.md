# FoxHat Syntax

FoxHat is the 3D DSL, sibling of WolfStorm, and the language for scene
logic, subjects and behavior. Layers organize the interface and scene;
Time describes when actions happen. Filebox organizes subjects and
objects. The author writes FoxHat syntax only; the Rust parser and
translator provide the implementation.

State: **PLAN**. The parser will be implemented in Rust. The examples
currently show two unreconciled authoring forms.

## Form 1 — layer / Time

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

- `layer N { ... }` — a scene layer (3D layers are 1–150;
  3DMAX uses 1–200).
- `Time (mm:ss) { ... }` — when the commands inside happen.
- `subject.command(...)` — the subject and the action.
- A unit may follow the closing parenthesis:
  `movex(0.5)m` means 0.5 meters.

This is a proposed DSL form. A Rust lexer/parser must validate it and
preserve layers, times, subjects, commands, arguments and units.

## Commands and attributes

The planned command catalog includes animation, movex, movey, movez,
run, jump and idle. Attribute groups include `transformatt` and
`animationatt`.

- `alice.animation("walk")` changes the subject animation. Filebox
  identifies the animation asset; the runtime handles the transition.
- `alice.movex(0.5)m` moves the subject 0.5 meters on the x axis.

## Rust implementation

The lexer, parser, typed scene tree, command catalog and attribute
groups will be implemented as Rust modules. Build reads the author's
`.rs` file as text and passes it to the FoxHat parser. The source is
DSL text, not an ordinary Rust program; the author does not write
Rust implementation code or a `main()` function.

FoxHat does not generate output yet.

## Form 2 — scene examples

    foxhat! {
        scene minima {
            set "Scenery/Sala";
        }
    }

The examples (minima, cutscene, platformer, rpg) show a richer
language: `camera`, `lighting`, subjects bound to Filebox paths,
a `time` block with `at 1s subject.command(...)`, `collider`,
`zone`, `spawn`, `rules` with input bindings, `on interact/enter`
blocks and embedded `rust { ... }` blocks. Units are written with
the number (`3m`, `90deg`, `0.5s`, `25m/s2`).

These examples describe the intended DSL. The Rust parser does not
yet exist, and the examples are not compiled directly as Rust.

**Open decision:** which form is the standard. Form 1 follows the
"struct blocks, simple to write" principle; Form 2 is closer to a full
game description. They can coexist if layer/Time becomes the timeline
part of a scene.

## Principles

Same as WolfStorm: syntax is important, names are in English, blocks
are simple to write and classic to compile, complexity is optional,
and low-level control remains possible underneath the DSL.

3D programs work with Rust and the planned runtime layers. worlds/
(phases, scenarios) and assets/ (meshes, bitmaps) are meant to be
created by Build; this is not implemented yet (see WorldsAndAssets.md).

## Pipeline (planned)

    FoxHat source (.rs DSL)
        -> LynxLogic (Rust translator)
        -> SpiderWeb (Rust scenario generator)
        -> phase backend artifacts
        -> Hamster

LynxLogic walks the FoxHat tree and calls SpiderWeb per element.
SpiderWeb generates the Rust backend data and logic for each phase.
Both currently exist only as connections and empty preset files.
LeopardSkate is planned as the FoxHat backend (see TheZoo.md).

See also: `regras/FoxHatFamily.md` for the FoxHat family roles and pipeline.
