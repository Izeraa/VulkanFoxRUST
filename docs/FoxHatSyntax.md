# FoxHat Syntax

FoxHat is the 3D DSL, sibling of WolfStorm, and the language for scene
logic, subjects and behavior. Layers organize the interface and scene;
Time describes when actions happen. Filebox organizes subjects and
objects. The author writes FoxHat syntax only; the Rust parser and
translator provide the implementation.

State: **PARTIAL**. The Rust parser for the layer/Time form exists
(`FoxHat/FoxHatParser.rs`, wired through `FoxHat/ConexãoFoxHat.rs` and
Build, with `prebuild/script3d_alice.rs` as the author example). LynxLogic and
SpiderWeb do not exist yet, so the proof output is `FoxHat_Scene.txt`,
the deterministic text of the parsed scene. The richer scene examples
(Form 2) remain unreconciled with Form 1.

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

This is the implemented DSL form. The Rust parser validates it and
preserves layers, times, subjects, commands, arguments and units in a
typed tree (`Scene -> Layer -> TimeBlock -> Command`). Layer numbers
outside 1-200, duplicate layers, out-of-order Time blocks and unknown
commands produce warnings, not rejection.

## Commands and attributes

The planned command catalog includes animation, movex, movey, movez,
run, jump and idle. Attribute groups include `transformatt` and
`animationatt`.

- `alice.animation("walk")` changes the subject animation. Filebox
  identifies the animation asset; the runtime handles the transition.
- `alice.movex(0.5)m` moves the subject 0.5 meters on the x axis.

## Rust implementation

The parser and typed scene tree are implemented in Rust
(`FoxHat/FoxHatParser.rs`). Build reads the author's `.rs` file as
text and passes it to the FoxHat parser through the connection. The
source is DSL text, not an ordinary Rust program; the author does not
write Rust implementation code or a `main()` function.

`FoxHat/referencia/` holds old FoxHat files kept as reference and
history. They do **not** define the author's writing form and must not
be treated as syntax authority; the author's form is the approved
layer/Time struct-block syntax above.

FoxHat does not generate a phase yet: selecting a FoxHat source in the
Build 2D flow parses the scene and writes `FoxHat_Scene.txt` as proof,
then stops before the 2D frontend. Attribute groups
(`transformatt`, `animationatt`) are still planned.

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

**Decision (2026-12-18):** start with Form 1. Form 2 is not deleted;
it is the future full scene description, and layer/Time is expected to
live inside it as the timeline part.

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

The parser step exists. LynxLogic will walk the FoxHat tree and call
SpiderWeb per element; SpiderWeb will generate the Rust backend data
and logic for each phase. Both currently exist only as connections and
empty preset files. LeopardSkate is the FoxHat specification library
and backend (see TheZoo.md and `docs/regras/FoxHatFamily.md`).

FoxHat has three functions: a readable logic language, a 3D language,
and Rust compatibility for whoever wants to write Rust directly. The
planned blocks are `script { }` (FoxHat's readable high-level logic,
translated to Rust by LynxLogic), `script3D { }` (3D scene logic) and
`rustscript { }` (direct Rust, no translation). The name `script` does
not mean JavaScript.
LeopardSkate is the library that knows what the three logics mean —
command catalog, subject API, types, units and events — so LynxLogic
translates pointing at it and HareBackend consumes the same
specifications. The parser does not accept the three blocks yet.

Author file names start with their logic: `script3d_...`,
`script_...` or `rustscript_...` (example: `prebuild/script3d_alice.rs`).
Commands and names are all in English; only documentation may be in
Portuguese.

## The JavaScript logic (design, 2026-12-18)

The JavaScript logic will have a different name than `script`
(not decided yet). Its intention is **not** to translate all of
JavaScript: only the basics, like the basics learned in a
programming course, and very compatible with C. Full readable words
stay (`function`, not `fn`): the author writes legibly, LynxLogic
translates to Rust underneath. Whoever wants Rust directly uses
`rustscript`.

Of the eleven proposed modules, six are marked important:

- Variables
- Operators
- Control Structures and Loops
- Functions
- Object-Oriented Programming
- Asynchronous Programming

Out for now: Data Structures, Data Manipulation, Communication and
Networking, Advanced Features and Modules.

### `getElementByIdD` with a block

Everything in WolfStorm has an id, made for this: the logic grabs
the element by id, as in the DOM. The improvement over JavaScript
is a block form with a slightly different name, `getElementByIdD`
(extra D), like a WolfStorm element. The common JavaScript name
`getElementById` stays free: if someone in the future wants to
translate JavaScript directly, the common JavaScript behavior can
be taken as it is, without colliding with our block form.
Inside the block the author is inside the element, with the same
attribute groups as the declaration, and logic such as `if` can
live inside:

```js
getElementByIdD("btn_jogar") {
    if (save_exists) {
        core.htmlatt { .text = "Continuar" }
    } else {
        core.htmlatt { .text = "Novo jogo" }
    }
    core.scriptatt { .onclick = "screen:2" }
}
```

Declaring and changing an element become the same writing. The
element is a struct and the dot already navigates it
(`btn_jogar.core.htmlatt.text`), the same in JavaScript, C and Rust;
`getElementByIdD` is the known door for whoever comes from the
browser, and underneath it returns the element struct. The honest
list of what the translation knows lives in
`Creator/LeopardSkate/LeopardSkateScript.rs`; outside it, the
translator warns instead of pretending. None of this is implemented
in the parser yet.

The 3D code is divided like WolfStorm, one job per file:

```text
FoxHat/
  Script3DAttributes3D.rs     transformatt, animationatt groups
  Script3DElements3D.rs       subjects that can exist in the scene
  Script3DLayers.rs           layers 1-150 (3D) and 1-200 (3DMAX), Time
  Script3DSpecialElements.rs  spawn, zone, collider, trigger, checkpoint
  Script3DTree3D.rs           typed scene tree the parser mounts
  ScriptVariables.rs          Variables module
  ScriptOperators.rs          Operators module
  ScriptControlStructuresAndLoops.rs  if/else, for, while
  ScriptFunctions.rs          Functions module (function -> fn)
  ScriptObjectOrientedProgramming.rs  class -> struct + impl
  ScriptAsynchronousProgramming.rs    async/await
  ScriptElements.rs           getElementByIdD block by id
  ScriptTree.rs               typed logic tree joining the modules
  FoxHatParser.rs             layer/Time parser
  ConexãoFoxHat.rs            telephone to Build

Creator/LeopardSkate/
  LeopardSkateTypes.rs        types and units
  LeopardSkateCommands.rs     command catalog
  LeopardSkateScript.rs       basic JavaScript names of `script`
  LeopardSkateScript3D.rs     Filebox, SpiderWeb, assets/worlds specs
  LeopardSkateRustScript.rs   screen, onclick and VulkanFox actions
  ConexaoLeopardSkate.rs      telephone to Build
```

See also: `regras/FoxHatFamily.md` for the FoxHat family roles and pipeline.
