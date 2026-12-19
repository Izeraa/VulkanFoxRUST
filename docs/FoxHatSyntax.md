# FoxHat Syntax

FoxHat is the 3D DSL, sibling of WolfStorm, and the language for scene
logic, subjects and behavior. Layers organize the interface and scene;
Time blocks describe when actions happen. Filebox organizes subjects and
objects. The author writes FoxHat syntax only; the Rust parser and
translator provide the implementation.

State: **PARTIAL**. The Rust parser for the layer/Time form exists
(`FoxHat/FoxHatParser.rs`, wired through `FoxHat/ConexãoFoxHat.rs` and
Build, with `prebuild/script3d_alice.rs` as the author example). LynxLogic and
SpiderWeb do not exist yet, so the proof output is `FoxHat_Scene.txt`,
the deterministic text of the parsed scene. The richer scene examples
(Form 2) remain unreconciled with Form 1.

## Form 1 — layer / Time

    layer(5) {
      time(00:00) {
          alice.animation("idle")
      }
      time(00:05) {
          alice.animation("walk")
          alice.movex(0.5)m
      }
      time(00:08) {
          alice.animation("jump")
      }
    }

    layer(6) {
      time(00:05) {
          rabbit.run()
      }
    }

- `layer(N) { ... }` — a scene layer (3D layers are 1–150;
  3DMAX uses 1–200).
- `time(mm:ss) { ... }` — when the commands inside happen.
- The old `layer N` and `Time(...)` spellings remain accepted for compatibility; the lowercase parenthesized form is canonical.
- `subject.command(...)` — the subject and the action.
- A unit may follow the closing parenthesis:
  `movex(0.5)m` means 0.5 meters.

This is the canonical implemented DSL form. The Rust parser validates it and
preserves layers, times, subjects, commands, arguments and units in a
typed tree (`Scene -> Layer -> TimeBlock -> Command`). Layer numbers
outside 1-200, duplicate layers, out-of-order Time blocks and unknown
commands produce warnings, not rejection.

## Structural blocks — Script3DBlocos

The structural block catalog lives in `FoxHat/Script3DBlocos.rs`:

- `layer(number) { ... }` groups scene content by layer.
- `time(mm:ss) { ... }` groups commands by timeline position.

These are structural blocks, not subject commands such as `alice.movement.movex(...)`. Layer-number limits remain in `Script3DLayers.rs`.

## Commands and attributes

The initial command catalog is implemented in
`FoxHat/Script3DCommands3D.rs`. It groups the existing commands by
responsibility without making the list closed: unknown commands still
parse and are preserved, with a warning.

| Category | Commands |
| --- | --- |
| Movement | `movex`, `movey`, `movez`, `moveTo`, `walkTo` |
| Animation | `animation`, `play`, `idle` |
| Action | `run`, `jump`, `turn` |
| Visibility | `show`, `hide` |
| Camera | `zoom` |

The catalog exposes `CommandCategory`, `CommandDefinition`,
`COMMANDS`, `find_command()` and `is_known_command()`. The parser
uses this catalog to decide whether to emit an unknown-command warning;
it still stores each command generically in the scene tree as
`Command { subject, name, arguments, unit }`. This keeps parsing
separate from the later interpretation by LynxLogic.

- `alice.animation("walk")` changes the subject animation. Filebox
  identifies the animation asset; the runtime handles the transition.
- `alice.movex(0.5)m` moves the subject 0.5 meters on the x axis.

Attribute groups include `transformatt`, `movementatt` and `animationatt`.
In Rust, they are represented by `TransformAttributes`, `Movement` and
`AnimationAttributes` inside `Core3D`. `TransformAttributes` stores the
spatial state; `Movement` stores movement parameters; movement commands
remain a separate catalog.

The shared mathematical type `Vector` is also defined in
`Script3DAttributes3D.rs`. It stores a magnitude and an `Angle`, whose
3D orientation is described by azimuth and elevation in degrees.
`Vector::to_cartesian()` derives X, Y and Z when a Cartesian representation
is needed. The azimuth is measured in the XY plane from +X toward +Y;
elevation is measured from the XY plane toward +Z. Opposite directions
are represented by different full angular values (for example, 45° and
225°). This is the initial coordinate convention and can be extended
with explicit validation and additional vector operations later.

### Command parameters

The reusable parameter vocabulary lives in
`FoxHat/Script3DCommandParameters3D.rs`:

- `ParameterKind` describes the expected value type
  (`Text`, `Number`, `Identifier` or `Any`).
- `ParameterDefinition` names a positional parameter, gives its type
  and records whether it is required.
- `CommandDefinition.parameters` links a command to its known
  signature. `None` means the signature has not been specified yet;
  it does **not** mean the command accepts no arguments.

Only signatures supported by current authoring examples are filled in:
`animation("idle")` has a required text parameter named `clip`, and
`movex(0.5)m` has a required numeric parameter named `distance`.
Other command signatures remain unspecified until their syntax and
meaning are decided. The parser continues preserving actual arguments
generically as `Argument::Text`, `Argument::Number` or
`Argument::Ident`; this catalog does not yet validate argument counts
or types.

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
then stops before the 2D frontend. The typed attribute groups (`transformatt`, `movementatt`,
`animationatt`) now have Rust data structures; complete DSL parsing
and runtime integration are still planned.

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

## Language blocks and responsibilities

FoxHat has three author-facing blocks with distinct responsibilities:

- `script { }` — ordinary FoxHat logic. It uses readable, full words
  such as `function` rather than Rust abbreviations such as `fn`.
  Its intended scope is deliberately small: basic programming
  constructs, not the whole JavaScript language or runtime.
- `script3D { }` — logic that belongs to the 3D scene and can use
  scene-specific concepts such as subjects, camera, lighting,
  transforms and 3D actions. It also needs ordinary control flow.
- `rustscript { }` — direct Rust for authors who need Rust itself;
  this block is not translated from the FoxHat logic syntax.

The tags separate contexts and responsibilities, not three unrelated
sets of basic programming constructs. A `script3D` block may use the
same ordinary control-flow constructs as `script`; its distinction is
the 3D context and available scene operations.

### Basic logic syntax

The planned `script` syntax is a small, C-familiar language translated
to Rust by LynxLogic. It is **not JavaScript compatibility** and does
not aim to implement the JavaScript language, browser APIs, DOM or
JavaScript runtime.

The basic control-flow constructs include:

- `if`
- `for`
- `while`
- `do ... while`

These constructs are useful in ordinary logic and in 3D logic, so
they are not restricted to one block. The intended syntax and meaning
should stay simple and familiar. Where a construct maps cleanly to
Rust, LynxLogic can translate it directly; syntactic similarity does
not automatically guarantee identical semantics for every C, Rust
and FoxHat expression.

Function declarations use the full word `function` in FoxHat rather
than Rust's abbreviated `fn`. This is a readability decision: the
author writes the construct in the form they find clearest, and the
translator handles the Rust representation underneath.

### Optional alternative branches

FoxHat may favor independent `if` statements and early returns
(guard clauses) to keep the main path shallow and reduce nested
blocks. This is a style preference, not a ban on `else`. An `else`
remains available when two mutually exclusive branches are clearer
as a pair. The language should not force authors to use `else` for
every condition.

### Element lookup block: `get.elememtbyIDD`

WolfStorm elements have IDs. FoxHat's small UI-logic feature can use
that ID to open a block scoped to the selected element:

    get.elememtbyIDD("btn_jogar") {
        if (save_exists) {
            value = "Continuar";
        }

        if (!save_exists) {
            value = "Novo jogo";
        }
    }

The intention is to avoid the repetitive sequence of finding an
element, storing a temporary reference, and then repeatedly accessing
that reference to update its properties. Inside the block, the
selected element is the context, and the author writes the operations
for that element together.

The extra `D` is intentional. `get.elememtbyIDD` is FoxHat's own
block construct, not a claim to implement JavaScript's
`getElementById` API. Keeping a distinct name also leaves the
standard JavaScript name available to a future independent translator
that may choose to support it.

The exact property names, type conversions, missing-ID behavior and
error rules still need specification. The translator should perform
only conversions that are defined by the FoxHat element/property
specification; incompatible values should produce a clear diagnostic
rather than silently changing meaning. This feature is a design
proposal and is not implemented in the parser yet.

## Translator and specification library (planned)

    FoxHat source (.rs DSL)
        -> FoxHat parser
        -> LynxLogic (Rust translator)
        -> LeopardSkate specifications
        -> SpiderWeb (Rust scenario generator)
        -> phase backend artifacts
        -> Hamster

The parser step exists. LynxLogic will walk the FoxHat tree and call
SpiderWeb per element; SpiderWeb will generate the Rust backend data
and logic for each phase. Both currently exist only as connections and
empty preset files. LeopardSkate is the FoxHat specification library
and backend (see TheZoo.md and `docs/regras/FoxHatFamily.md`).

LeopardSkate defines what the three blocks mean — command catalog,
subject API, types, units, element properties and events — so LynxLogic
translates against shared specifications and HareBackend consumes
those same specifications. The parser does not accept the three blocks
yet.

Author file names start with their logic: `script3d_...`,
`script_...` or `rustscript_...` (example: `prebuild/script3d_alice.rs`).
Commands and names are all in English; only documentation may be in
Portuguese.


## Event declarations: explicit event names

FoxHat uses a namespaced event form:

    alice.on.collision {
        animation("fall");
    }

    alice.on.animationEnd {
        animation("idle");
    }

The `subject` in this form is a subject defined and managed by Filebox; it is not an arbitrary variable or a generic placeholder. The event declaration is attached to that Filebox subject.

The structure is:

- `on` identifies the event-declaration category.
- The name after the dot identifies the specific event, such as
  `collision` or `animationEnd`.
- The block contains the behavior to execute when that event occurs.

The complete form is intentionally `subject.on.eventName { ... }`.
The word `on` is not intended to stand alone as an event name:
the event after the dot supplies the specific meaning. This keeps
event declarations consistent while making each event easy to
recognize and remember.

Prefer explicit event names over vague or abbreviated declarations.
For example, use `on.collision` rather than an ambiguous
`on("collide")` string event. Event names belong to the FoxHat
specification catalog; spelling and behavior must be defined there.

This documents the intended authoring syntax. It does not mean that
the parser or runtime already supports these event declarations.


## script3D — struct-style declarations and dot paths

**Design decision (2026-12-18):** the new direction for `script3D`
is a declarative DSL organized around typed, struct-like blocks and
explicit paths separated by dots. This follows the authoring model
already used by WolfStorm: a declaration has a type, a name and a
block; nested blocks preserve hierarchy; fields are explicit; the
Rust implementation belongs to the parser and translator, not to
the author.

The intended style is illustrated by this proposal:

    script3D {
        Scene main() {
            Subject alice() {
                transform.position {
                    .x = 0.0
                    .y = 0.0
                    .z = 0.0
                }

                animation.play = "idle"

                alice.on.collision {
                    animation.play = "fall"
                }

                alice.on.animationEnd {
                    animation.play = "idle"
                }
            }

            Camera camera() {
                transform.position {
                    .z = 10.0
                }
            }

            Sun sun() {
                light.intensity = 1.0
            }
        }
    }

This is an **illustrative design sketch**, not finalized grammar or
implemented parser input. In particular, the exact declaration form
for Filebox subjects, the ownership of event paths inside a subject
block, and the final names of transform and lighting groups must be
confirmed against the existing WolfStorm structures and the FoxHat
specification catalog before implementation.

### Syntax principles

- Use named, typed blocks in the WolfStorm style: type + declared
  name + block.
- Use dot paths to navigate structured properties and actions:
  `alice.position.x`, `alice.animation.play`,
  `alice.on.collision`.
- Prefer complete, explicit names over vague abbreviations.
- Keep declarations descriptive. The DSL does not need to implement
  scene execution, rendering, animation playback or physics itself.
- Preserve the hierarchy in a typed syntax tree; do not flatten
  declarations into untyped key/value maps.
- Reuse WolfStorm's proven parser organization where it makes sense:
  typed element structures, typed attribute groups, a tree that
  preserves parent/child relationships, and a separate translator.
  Do not copy 2D-only attributes or element types into 3D without a
  reason.

### Responsibilities

1. **script3D source:** declares scene structure, Filebox subjects,
   camera, lighting, transforms, animation references and events.
2. **FoxHat parser:** reads the DSL and builds typed structures while
   preserving names, fields, nesting and declaration order.
3. **Translator:** resolves declarations and references, consults the
   FoxHat specification catalog, and performs the heavier conversion.
4. **Backend:** receives the translated representation and performs
   the actual runtime/rendering work.

The DSL is intentionally not a standalone execution engine. Like
WolfStorm, its declarations have operational meaning because the
translator and backend interpret them.

### Relationship with the existing timeline form

The existing `layer / Time` syntax and its parser are historical,
working parts of FoxHat and must not be deleted or silently redefined.
The struct-style scene model is the direction for the author-facing
3D organization. Timeline/layer declarations can later be represented
as typed parts of that scene model, after their exact relationship
and grammar are designed.

**Implementation status:** design direction approved; this section
does not claim that the current parser accepts `script3D`, typed
scene declarations or the new dot-path forms. The existing
`layer / Time` parser remains the currently implemented form.

### Internal event structure: `StructOnEvents`

The internal 3D subject model now includes `StructOnEvents`, exposed
through the subject's `on` field. This makes the author-facing path
`subject.on.eventName` correspond to a real, typed namespace in the
Rust representation rather than treating `on` as an isolated keyword.

`StructOnEvents` keeps an open list of event names instead of defining
a fixed Rust field for every possible event. This allows the event
catalog to grow without changing the structure whenever a new event
such as `collision`, `animationEnd` or `interact` is introduced.
Duplicate registrations are ignored.

The structure represents the event namespace and its declared names.
The event behavior blocks and their commands remain represented in
the scene syntax tree; the translator will connect those declarations
to the corresponding subject and event.

**Implementation status:** the Rust data structure and its registration
and lookup methods are implemented in
`FoxHat/Script3DElements3D.rs`. The new `script3D` source grammar,
parser support for `subject.on.eventName`, and translator integration
are still pending. The existing `layer / Time` parser is unchanged.
