# WolfStorm Syntax

WolfStorm is the 2D interface DSL of VulkanFox. Its authoring files use the `.rs` extension, but their content is WolfStorm syntax, not ordinary Rust. Build reads each source as text and the Rust parser interprets the DSL.

The author writes only WolfStorm: no imports, Rust runtime boilerplate, `fn main()` or compiler infrastructure is required.

## Principles

- Syntax is the door: writing should be simple and approachable.
- Names and functions are in English.
- The language uses typed, struct-like blocks and explicit fields.
- Its grammar is inspired by C and Rust, but it is its own DSL.
- The parser and translator are implemented in Rust; the author does not need to know Rust to write WolfStorm.
- The source extension does not turn DSL text into a Rust program.

## The form

An element has a type, a name and a block. Properties are grouped inside `core`, with fields written as `.field = value`.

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

- An element inside another element becomes its child in the tree.
- Property groups: `core.htmlatt`, `core.styleatt`, `core.layoutatt`, `core.scriptatt`, `core.dockatt`, `core.adaptatt` and `core.inputatt`.
- Every element has `core` (identity and attributes). Blocks contain children and preserve hierarchy.
- Position and size go in `core.layoutatt { .x, .y, .width, .height }`.
- Width and x use vw; height and y use vh. Explicit units such as px, %, cm, vw and vh are preserved.
- Adaptation properties are optional in the author file: elements that need them receive a translator preset, and `core.adaptatt { .adaptation = "LeftAdaptation" }` replaces that preset.
- `onclick` declares an action as text; AnubisStage handles it. Examples include `screen:N`, `window:close` and `layer:...`.
- `core.inputatt { .requires_keyboard = true }` declares the `requires-keyboard` input capability: the element needs keyboard input. It is an attribute (`InputAttributes` in `WolfStormAttributes2D.rs`, carried by every element's `core`), not a device or operating-system rule, and it is separate from `KeyboardAdaptation`. DogRock translates it to `requires_keyboard=true` in `FrontEnd_Vulkan.txt`; Hamster reads it and, when the element receives focus, requests keyboard input from the platform. See `planned/InputCapabilities.md`.

## Rust implementation

The WolfStorm implementation is divided by responsibility:

- `WolfStormElements2D.rs`: element types and structures.
- `WolfStormAttributes2D.rs`: typed attribute groups.
- `WolfStormLayers.rs`: semantic layer ranges.
- `WolfStormSpecialElements.rs`: special element definitions.
- `WolfStormTree2D.rs`: typed tree, parent/child relationships and lookup.
- `WolfStormTranslate2D.rs`: traversal and translation.
- `ConexãoWolfStorm.rs`: interface between Build and WolfStorm.

The parser must preserve types, fields, nesting and parent-child relationships. It must not flatten the tree or replace typed structures with untyped maps. DogRock receives the parsed representation and generates `FrontEnd_Vulkan.txt` and `FrontEnd_Wayland.txt` for Hamster.

## Source organization

    prebuild/*.rs                         creator-authored DSL programs
    WolfStorm/WolfStormAttributes2D.rs    typed attributes
    WolfStorm/WolfStormElements2D.rs      typed elements
    WolfStorm/WolfStormLayers.rs          layer definitions
    WolfStorm/WolfStormSpecialElements.rs special elements
    WolfStorm/WolfStormTree2D.rs          parser tree and hierarchy
    WolfStorm/WolfStormTranslate2D.rs     traversal and translation
    WolfStorm/ConexãoWolfStorm.rs         Build interface

The files in `prebuild/` and the implementation files both end in `.rs`, but they are not interchangeable: the first contain DSL source text; the others contain ordinary Rust implementation code.

## Future: FoxHat and 3D

FoxHat extends the same authoring principle to 3D scenes and behavior. Layers organize the interface and scene; Time describes when actions happen. See FoxHatSyntax.md.
