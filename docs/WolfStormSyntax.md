# WolfStorm Syntax

The syntax Anderson wants for WolfStorm, in every project
(VulkanFoxC, VulkanFoxRUST, VulkanFoxJS): simple to write,
classic to compile, and as compatible as possible with C and Rust.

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

- Element inside element becomes a child in the tree.
- Property groups: core.htmlatt, core.styleatt,
  core.scriptatt, core.dockatt.
- Sizes and positions follow the WolfStorm law: width/x in vw,
  height/y in vh. Without vw/vh there is no responsiveness.
- onclick declares the action as text; BatGalaxy answers it.

## Why it translates well

Everything the translator needs is declared: type, name,
grouped fields, children, action. Nothing to guess.

- To C: struct with designated initializers.
- To Rust: struct with fields (.field = value becomes
  field: value).
- To JS: the library checks the writing and builds the tree.

## The JS entry syntax

The idea is not that JS compiles — if it does, great. The idea
is to use JS so people do not have the problem of declaring
main, and so it is not a loose .txt written without help.
Each module has its own JS library, and in the end everything
is united in a single library to help whoever is writing.
Many AIs and environments compile and test C and JS; Rust is
heavier. A syntax that translates to C or JS can be proven
anywhere.

## Organization and standard

Same folders, same file names, same syntax in every project —
only the extension changes:

    WolfStorm/WolfStormAttributes2D.(rs|h|js)
    WolfStorm/WolfStormElements2D.(rs|h|js)
    WolfStorm/WolfStormLayers.(rs|h|js)
    WolfStorm/WolfStormSpecialElements.(rs|h|js)
    WolfStorm/WolfStormTree2D.(rs|h|js)
    WolfStorm/WolfStormTranslate2D.(rs|h|js)
    WolfStorm/ConexaoWolfStorm.(rs|h|js)

Organization and standard are what let three projects in three
languages be one project.

## Future: FoxHat and 3D

The same writing grows into 3D scenes and editing (3DMAX):
layers organize the interface and the scene, Time says when
things happen, and the same code moves several characters at
once, each in its own layer.

    layer 5 {
      Time (00:05) {
          alice.movex(0.5)m
      }
    }

Classes and properties will be the hard part — in Rust and JS
they are native; in C they are built with glibc. The syntax
hides that pain in the translator, not in the creator's hands.
