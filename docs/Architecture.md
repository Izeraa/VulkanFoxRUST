# Architecture

## Graphics API priority

Vulkan is the primary graphics API of VulkanFox. The architecture and implementation should be designed and developed Vulkan-first. OpenGL is a secondary, optional compatibility target; it is not an equal-priority backend and must not drive the architecture.

This priority does not imply that every rendering path is already implemented on the GPU. The current 2D path still rasterizes on the CPU before Vulkan presentation, while the 3D viewport has a partial offscreen Vulkan path. See Status.md for the verified state.

## The whole pipeline (2D, the only mode implemented)

    source file (.rs)             written in WolfStorm DSL,
                                  kept in prebuild/
            |  Build.rs picks the DSL: WolfStorm or FoxHat
            |  (today only WolfStorm generates output)
            v
    WolfStorm                     reads the syntax -> neutral nodes
            |                     (WolfStormParser2D.rs)
            v
    DogRock                       translates visual elements
            |                 primarily to Vulkan
            v
    FrontEnd_Vulkan.txt           what to draw (elements, measures)
    FrontEnd_Wayland.txt          what to do ([EVENTS] id.event=action)
            |                              |
            |                              +--> AnubisStage.rs -> .bin
            v                                   (only if some element
                                                 declares an action)
    Hamster (executable "squirrel")  reads the .txt, lays out in
            |                        vw/vh, rasterizes, presents
            v                        through Wayland + Vulkan
    window on screen

**The program's initial/entry source file is `.rs` from the beginning.**
The creator writes the WolfStorm DSL directly in that file; it is not a
JavaScript entry file. TigerGold has a separate input path for JavaScript
or C source, translating it to generated Rust and then a binary.
Build must read this `.rs` file as DSL text, not compile it as an
ordinary Rust program. The Hamster never sees WolfStorm source. It only reads the .txt files
and loads the backend libraries. That is why the language can change
without touching the engine ("the language commands; the engine
adapts").

## The connections (see Connections.md)

Folders do not talk to each other. Every folder has a connection
file (`Conexão<Name>.rs`) that is its telephone to the Build, and
only the Build knows the map. In the current 2D flow the Build calls
`connection_wolfstorm::recognizes` and `connection_wolfstorm::read`,
hands neutral nodes to `connection_dogrock::translate`, and then to the
AnubisStage connection. What travels between folders uses only std types
(a flat list of `(kind, id, parent, groups)`), so no folder imports a type
from another. New implementation names are English; Portuguese names that
remain are legacy to migrate.
Downloads work the same way: the Build passes the downloader to the
UFBX, Blender and McpBlender connections.

## Hamster (Hamster/, crate `hamster_engine`)

Library `hamster_engine` plus two binaries declared in Cargo.toml:
`squirrel` (the UI) and `preview-cena` (headless 3D preview to PNG).
All modules are declared in `src/cargohamster.rs`, because the files
are PascalCase and need `#[path]`.

| Module | Role |
|---|---|
| HamsterWindow | Wayland window, event loop, starts the backends, swapchain |
| HamsterParse | Reads FrontEnd_Vulkan.txt (see format below) |
| HamsterLayout | Computes pixels from vw / vh / % on every resize |
| HamsterLayers | 210 semantic layers, modes, runtime layer commands |
| HamsterRender | Order, visibility, hit-test, vertices (no Vulkan inside) |
| HamsterRaster | CPU rasterization fallback for the swapchain |
| HamsterPipeline | Plans which Vulkan pipelines are needed (no objects yet) |
| HamsterVulkan3D | Offscreen 3D renderer with depth buffer |
| HamsterPresets3D | Data tree describing how to render 3D |
| HamsterCamera3D | Camera math (column-major, right-handed, looks to -Z) |
| HamsterAssets / HamsterGltf | Load glTF/GLB into body3d scenes. FBX and .blend answer with a warning until their importers exist |
| HamsterInput | Clicks, keys, focus, animation state, actions |
| HamsterBackendRuntime | dlopen of Turtle, Hare and AnubisStage per Screen |
| HamsterPaths | Finds paths from the executable; works from any cwd |
| HamsterFont / HamsterPng / HamsterClock | Font atlas, PNG writer, fixed-step clock |
| HamsterTypes | Shared types (`Element`, `UiState`, `Module`) |

Rule everywhere: "the UI never stops". Invalid lines or values become
warnings (at most 50 kept) and the rest of the file stays valid.

### FrontEnd_Vulkan.txt (what HamsterParse accepts)

    # comment
    [ELEMENT_0]
    tag=window
    id=janela
    [ELEMENT_1]
    parent_index=0        # always an EARLIER element
    tag=button
    width=8.00vw          # units: vw, vh, %, px, cm
    height=5.00vh
    bg_rgba=0.2314,0.5098,0.9647,1.0000

First repeated key wins; unknown keys are ignored (the format may
grow). 3D scenes are declared on `body3d`/`viewport` elements with
`asset_file` and `asset_format`.

### FrontEnd_Wayland.txt

Section `[EVENTS]`, one line per event: `element_id.event = action`
(example: `btn_fechar.onclick = window:close`). Build.rs extracts only
this section to build AnubisStage.

## Backends (dynamic libraries with a C ABI)

All three are compiled by Build.rs with `rustc --crate-type=cdylib`
into `.bin` files and loaded by the Hamster with `libloading`.

| Backend | Source | Symbols the Hamster looks for | Job |
|---|---|---|---|
| TurtleBackend | Libraries/Backend/Turtle/TurtleBackend.rs | `turtle_abi_version` | Screen and Filebox structure: folders and files. Never reads or edits properties; for each Subject only prepares an empty Properties.sqlite. Does not exit: failure becomes a code. |
| HareBackend | Libraries/Backend/Hare/HareBackend.rs | `hare_abi_version`, `hare_new`, `hare_free` | Classes, objects, properties. Reads Class.sqlite and Properties.sqlite with rusqlite, validates type and range, keeps extra fields, writes Properties.sqlite. Legacy Class.txt/Properties.txt are read once for migration. Does not list files. |
| TigerGold (legacy AnubisStage) | generated Rust source / binary; historical per-Screen ABI details remain legacy | historical `anubisstage_*` symbols | Current role: translate JavaScript or C source into Rust and compile it into a binary. The older AnubisStage event-backend implementation is historical and must not be conflated with the current translator definition. |

A missing or failing backend is logged and the UI continues without it.
The old C sources of Turtle and Hare are kept only as migration
reference (Libraries/Backend/Turtle/*.c, Hare/Nova pasta/).

## Layers and modes

Each element has a layer. The active mode decides which layers are
rendered, to save FrontEnd and BackEnd resources. Higher number draws
on top.

| Mode | Layers | Use | Activation |
|---|---|---|---|
| 3D | 1–150 | 3D games | `3D_Activate()` |
| 2D | 151–200 | HTML-like apps | `2D_Activate()` |
| 3DMAX (200L, Edit3D) | 1–200 | 3D editing | `200L_Activate()` |
| 1D | 201 | MiniApp | `1D_Activate()` |
| 9L | 202–210 | LightApps | `9L_Activate()` |

The 210 positions are **semantic** (arrays that order drawing and
separate responsibilities). They are not 210 render passes, pipelines
or GPU layers. At runtime the program can change them with text
commands: `layer:mode:2d|3d|3dmax|1d|9l`, `layer:range:MIN:MAX`,
`layer:show|hide|toggle|lock|unlock:N`, `layer:solo:N|off`,
`layer:reset`.

## Screens (SPA)

One program, several screens, each with its own folder in the output:

    Screen/N/FrontEnd/   FrontEnd_Vulkan.txt, FrontEnd_Wayland.txt, shaders/
    Screen/N/BackEnd/    AnubisStage.rs, AnubisStage.bin, AnubisStage.events.txt

Build.rs currently generates only Screen/0. The `screen:N` action is
handled by the Hamster; creating Screen N from the build menu
(option 12) is **[PLAN]**.

## Filebox

Organizes objects and classes as a directory tree plus metadata:

    Filebox/ -> Category/ -> Subject/ -> { Models/, SRC/, 3D/, Music/ }

Category = class, Subject = object, both first-class with their own
properties. Heavy files (binary or text) stay on disk, referenced by
the Subject. Turtle owns the structure, Hare owns the properties.
Not finished.

## Libraries/

    Backend/           Turtle, Hare, DataRabbit, DBHeart, EagleHeart (C and Rust)
    EternalLibraries/  stb_truetype.h, xdg-shell protocol (client header + .c)
    Fonts/             TTF fonts
    data/              models/ (glTF, FBX, PNG), rabbit.txt, juca.sqlite
                       (the .fbx sample is not loaded yet)

HamsterPaths still names legacy module slots in Libraries/BackEnd
(BackEnD.bin, Extras.bin, Basic.bin, egleheart.bin, DBHEART.bin,
rabbit.txt, rabbit.sqlite) inherited from the C version. The current
build does not produce them.

## Adaptation properties

Elements are interface pieces. Adaptation properties are not elements:
they say how an element changes between desktop and mobile. The catalog
has 157 WolfStorm element variants. Elements that need adaptation receive
a DogRock preset; simple elements such as Button, Text, Label, Icon,
Checkbox and Image receive none by default. The author may replace a
preset with `core.adaptatt { .adaptation = "LeftSideAdaptation" }`.

DogRock emits `adaptation=...` and `adaptation_priority=...` in
`FrontEnd_Vulkan.txt`. Hamster reads those fields and applies the behavior:
side panels open/close on mobile, side adaptation becomes a mini sidebar,
stack adaptation piles children, overflow removes excess from flow,
balloon floats in overlay, safe area keeps margins, keyboard adaptation
raises the focused element, and collapse respects the collapsed state.
See `regras/ResponsivenessPrinciples.md` and `Hamster.md`.


## World composition, visual resources and render-control objects (2026-12-18)

The responsibilities are distinct:

- **Filebox** organizes reusable subjects/objects, assigns their properties, and is intended to support class construction. It stores or references heavy resources such as models, animation files and SVG compositions.
- **SpiderWeb** describes and builds the world/phase/scenario. Its generated .rs artifact may contain coordinates, placement, relationships and references to Filebox resources; it should not embed large model or animation files. It may resolve and load SVG animation resources referenced by the scene.
- **Assets/** is a separate collection of example and reusable 3D resources for a future world creator/organizer aimed at games and anime/video creation. It is source material, not the world description and not a replacement for Filebox.
- **Camera and light sources** (for example, a Sun) are functional scene/render-control objects of the program. They are not visible sprites by default. Their settings and references can be organized through Filebox, without making Filebox their renderer or owner.
- **OwnProgram / EagleHeart direction**: a future 3D viewer/editor pipeline can render selected views and animation frames to PNG images organized inside SVG compositions. Each animation may have its own SVG; one SVG may contain multiple frame groups/layers. PNG remains raster content—the SVG is the named, layered composition container.

The 210 semantic layers make it possible to select/render parts by responsibility, but they are not 210 independent GPU render passes. A mouth layer can be changed independently for lip-sync while the body animation continues. Camera, lighting and layer separation are inputs/outputs of a future rendering pipeline, not features claimed as fully implemented today.

For post-render lighting changes, a flat PNG alone is insufficient for physically correct relighting. The pipeline may need auxiliary passes (such as masks, normals or depth) or a fresh render. A simple stylized lighting overlay can be independent where the art direction allows it.

All of this is a design direction, not a claim that the complete 3D world creator, SVG animation pipeline or lip-sync system is implemented.
