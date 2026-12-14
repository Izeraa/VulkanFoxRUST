# WolfStorm Syntax

The syntax Anderson wants for WolfStorm, in every project
(VulkanFoxC, VulkanFoxRUST, VulkanFoxJS): simple to write,
classic to compile, and as compatible as possible with C and Rust.

State: the form below is the **target syntax** and works in the JS
prototype (DogHat). The Rust library that the build compiles
(`WolfStorm/Examples/*.rs`) is not in this snapshot, and older
examples (see Creator/GLTF/README.md) still use a C-macro form
(`static body3d(scene) ... END`). Treat the struct-block form as the
decision and the macro form as the older draft.

## Principles

- Syntax is very important. It is the door: if writing scares
  people, they never start.
- Names and functions in English. Programming is written in
  English so people from every country can use it. It is the
  standard, and that is fine.
- Based on structs, with blocks. The dream is objects, but
  translating loose objects to C or Rust would be bad. A struct
  keeps the soul of an object with a declared shape: simple and
  declarative.
- The writing form comes from C — for, if, while, braces,
  structs — the same form JS, Rust and the whole family share.
  Learn it once, carry it for life. (Portugol teaches a form
  that exists nowhere; that is wasted time.)
- Complexity is optional. Start loose, evolve: JS-style entry
  syntax, then struct blocks, then real C or Rust. The screen
  does not change, only the writing matures.
- Low level stays possible. C and Rust keep full control
  underneath; the simple syntax is the door, not the ceiling.

## The form

An element is a struct with a name and a block. Properties are
grouped inside the block, fields written as .field = value,
like a C designated initializer.

    Head titulo() {
        core.id = "titulo"
        core.htmlatt { .text = "VulkanFox - Menu do Jogo" }
        core.styleatt { .fontcolor = "#f9fafb", .fontsize = "4vh" }
    }

    Main menu() {
        Button btn_jogar() {
            core.htmlatt { .text = "Jogar" }
            core.scriptatt { .onclick = "screen:2" }
        }
        Button btn_fechar() {
            core.htmlatt { .text = "Fechar" }
            core.scriptatt { .onclick = "window:close" }
        }
    }

- Element inside element is meant to become a child in the tree.
  (The JS translator DogHat currently returns a flat list; the
  parent link is not emitted yet. The Hamster needs `parent_index`.)
- Property groups: core.htmlatt, core.styleatt, core.layoutatt,
  core.scriptatt, core.dockatt.
- Every element has `core` (id + html + style + script). Blocks have
  children and accept any element; there are no tags and no
  hierarchy validation.
- Position and size go in `core.layoutatt { .x, .y, .width, .height }`
  (DogRock also accepts them in styleatt, plus `.left`/`.top`).
  Example: WolfStorm/Examples/menu_jogo.js (copy it to prebuild/ to
  build it).
- Sizes and positions follow the WolfStorm law: width/x in vw,
  height/y in vh. Without vw/vh there is no responsiveness.
- onclick declares the action as text; AnubisStage answers it.
  Actions seen in the code: `screen:N` (switch screen),
  `window:close`, `layer:...` commands (see Architecture.md), and the
  ready answers `toggle_sidebar`, `toggle_sidebar_right`,
  `toggle_menu_baixo`, `toggle_dropdown`.

## Why it translates well

Everything the translator needs is declared: type, name,
grouped fields, children, action. Nothing to guess.

- To C: struct with designated initializers.
- To Rust: struct with fields (.field = value becomes
  field: value).
- To JS: the library checks the writing and builds the tree.
- To the Hamster: FrontEnd_Vulkan.txt (what to draw) and
  FrontEnd_Wayland.txt (`[EVENTS]`, what to do). See Architecture.md.

## The tree and the translation (WolfTree, WolfTranslate)

WolfTree is the DOM-like tree that assembles the pieces.
WolfTranslate walks it and writes the .txt files. In JS this is
`WolfStormTree2D.js` (`child`, `walk`) and `WolfStormTranslate2D.js`
(`translate` returns `{ elements, events }`, taking events from every
element that has `scriptatt.onclick`).

## The JS entry syntax

The idea is not that JS compiles — if it does, great. The idea
is to use JS so people do not have the problem of declaring
main, and so it is not a loose .txt written without help.
Each module has its own JS library, and in the end everything
is united in a single library to help whoever is writing.
`WolfStorm/wolfstorm.js` already does this: `elemento(tag, nome,
corpo)` rejects unknown tags, and `htmlatt`, `styleatt`, `scriptatt`
and `dockatt` fill the groups.
Many AIs and environments compile and test C and JS; Rust is
heavier. A syntax that translates to C or JS can be proven
anywhere.

## LibWolffStorm.js — the single library that helps the writer

`WolfStorm/LibWolffStorm.js` joins in one file what is spread over
`WolfStormElements2D.js`, `WolfStormLayers.js`,
`WolfStormSpecialElements.js`, `WolfStormAttributes2D.js`,
`WolfStormTree2D.js`, `WolfStormTranslate2D.js` and `wolfstorm.js`.
Joining does not delete anything: those files stay where they are
(same names as Rust and C). The lib is only a helper for the person
who writes in `prebuild/`: element names, attribute groups, layer
ranges and the tree, in one `require`.

    const W = require('../WolfStorm/LibWolffStorm.js');

| Group | Exports |
|---|---|
| Lists | `ELEMENTS` (lowercase), `ELEMENTOS` (as written: Button, Main), `SPECIAL_ELEMENTS`, `LAYERS` |
| Attributes | `htmlatt`, `styleatt`, `layoutatt`, `scriptatt`, `dockatt` |
| Elements | `elemento(tag, nome, corpo)` rejects unknown tags |
| Tree | `child`, `walk` |
| Translation | `translate(root)` returns `{ elements, events }` |

It has no `require` of its own, so it runs on its own with Node. The
Build does not run it: the Build reads the text of the file in
`prebuild/`. `layoutatt` is new in the lib and matches the syntax
(`.x`, `.y`, `.width`, `.height`).

## Elements

The JS library knows 27: div, span, head, foot, header, footer, main,
section, article, aside, nav, h1, h2, h3, p, ul, li, form, input,
select, button, label, a, img, canvas, dockarea, dockpanel
(`WolfStormElements2D.js`; `wolfstorm.js` writes them in PascalCase).
The Rust WolfStorm is documented by the author as having 102
elements; that file is not in this snapshot, so the number is not
verified here. DogRock has its own emitter only for body3d
(BodyApi), button, dockpanel, fullscreen and slider; the rest use the
common serialization.

## Organization and standard

Same folders, same file names, same syntax in every project —
only the extension changes:

    WolfStorm/WolfStormAttributes2D.(rs|h|js)
    WolfStorm/WolfStormElements2D.(rs|h|js)
    WolfStorm/WolfStormLayers.(rs|h|js)
    WolfStorm/WolfStormSpecialElements.(rs|h|js)
    WolfStorm/WolfStormTree2D.(rs|h|js)    (the .rs reads the syntax)
    WolfStorm/WolfStormTranslate2D.(rs|h|js)
    WolfStorm/ConexãoWolfStorm.rs   (Rust: Build.rs imports it, with tilde)

In this snapshot the `.js` versions of the first six exist, plus
`WolfStormTree2D.rs`, which the Build uses to read the syntax.
`WolfStormLayers.js` holds the same four ranges as Hamster
(1–150, 151–200, 201, 202–210); `WolfStormSpecialElements.js` is an
empty list.

Organization and standard are what let three projects in three
languages be one project.

## Future: FoxHat and 3D

The same writing grows into 3D scenes and editing (3DMAX):
layers organize the interface and the scene, Time says when
things happen, and the same code moves several characters at
once, each in its own layer. See FoxHatSyntax.md.

    layer 5 {
      Time (00:05) {
          alice.movex(0.5)m
      }
    }

Classes and properties will be the hard part — in Rust and JS
they are native; in C they are built with glibc (or with the Hare
backend). The syntax hides that pain in the translator, not in the
creator's hands.
