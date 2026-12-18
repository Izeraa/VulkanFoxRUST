# Status and Known Problems

Updated audit of the repository on 2026-12-15. Legend:
OK = works as described, PARTIAL = exists but incomplete,
PLAN = idea or decision without code.

## Component state

| Piece | State | Notes |
|---|---|---|
| Hamster engine (parse, layout, layers, render, input) | OK | Compiles; reads `adaptation=` from DogRock and applies mobile/desktop adaptation in layout/input; 143 unit tests plus adaptation layout test pass |
| Wayland window + Vulkan present | PARTIAL | UI is rasterized on CPU (HamsterRaster) and copied to the swapchain; the GPU pipeline for 2D is not connected yet (HamsterPipeline only plans) |
| 3D viewport (glTF/GLB) | PARTIAL | offscreen Vulkan with depth, composed into the viewport area; `preview-cena` makes a PNG without a window |
| FBX and .blend import | PLAN | no importer crate; HamsterAssets answers with a warning. Option 14 of the Build downloads UFBX and Blender |
| WolfStorm (2D DSL) | PARTIAL | Author file is `.rs` containing only WolfStorm, no required flags and no Rust `main`; neutral parser `WolfStormParser2D.rs` closes the minimal path; typed catalog has 157 variants and 104 adaptation presets; typed-tree consolidation is still open |
| DogRock | PARTIAL | Translates WolfStorm to Vulkan/Wayland txt, emits adaptation presets and accepts `core.adaptatt`; old typed presets are not wired; Generators/TXT and Generators/RS are declared folders not yet the real output route; Rust output for 2D MAX is not generated yet |
| AnubisStage | OK | the WolfStorm backend: generated per Screen from the actions DogRock translated; the Hamster loads `AnubisStage.bin`. Replaced BatGalaxy (kept as history) |
| Turtle / Hare backends | OK | Rust, C ABI, loaded by the Hamster |
| Filebox | PARTIAL | file side in Turtle and Hare; no component on top |
| GLSL crate | OK | naga, GLSL to SPIR-V; 2D presets and 3D shaders |
| GLTF crate | PARTIAL | import works (rlib + C ABI); marked "incompleto" in its connection |
| FoxHat | PARTIAL | Rust parser for the layer/Time form (`FoxHat/FoxHatParser.rs`) reads the scene into a typed tree and writes `FoxHat_Scene.txt` as proof; LynxLogic/SpiderWeb and the rich scene form remain plan |
| LynxLogic, SpiderWeb | PLAN | connections only; all 32 preset files are empty |
| LeopardSkate | PLAN | FoxHat specification library and backend (command catalog, subject API, types, units, events for script/script3D/rustscript); documented and registered in Build, implementation does not exist yet |
| Build 2D | OK/PARTIAL | Minimal path closes: `prebuild/menu.rs` -> WolfStorm parser -> DogRock -> AnubisStage -> `Output/2D`; menu starts `1) 2DMAX` placeholder, `2) 2D`; legacy Portuguese names and stage folder naming remain |
| Build 2DMAX, 1D, 9L, 3D, 3DMAX | PLAN | 2DMAX is documented as future Rust/binary output; all are placeholders/stubs today |
| worlds/ and assets/ | PLAN | not created by any code |
| rusqlite | PLAN | not in any Cargo.toml |

## Blockers

None for the minimal 2D flow: `prebuild/menu.rs` is read as WolfStorm, DogRock generates the two frontend txt files with adaptation properties, AnubisStage is generated from declared actions, and Build publishes `Output/2D`. Still open:

1. The committed `Cargo.lock` files need a recent Rust (the `image`
   crate asks for 1.88); with an older compiler Build option 13 fails
   for GLTF.
2. FBX and .blend models are not loaded (see the table above).
3. The window itself was not opened in this audit (no Wayland
   compositor available): only the build, the parser and the tests.

`build.log` in the repository comes from the author's full tree
(path `/media/HDK/Z/eagleheart/VulkanFox/C/1_Wolf Rust/`), which has
the missing pieces. The `Build` executable (10 MB) was built there.

## Docs versus code: contradictions found and fixed

- Old docs said Turtle/Hare/DataRabbit work "in C"; Turtle, Hare and
  DataRabbits are Rust today (C headers remain as reference).
- The program's initial source file is required to be `.rs` and contain
  DSL text from the start. `.js` is not an authoring or entry format.
  Build.rs still has legacy `.js` selectors; this code/documentation
  mismatch is an explicit migration task, not an alternative workflow.
- `ConexãoWolfStorm.rs` is the connection imported by Build.rs. Connections
  are Rust infrastructure; DSL authoring files are separate `.rs` text sources.
- The Rust WolfStorm parser and DogRock integration must preserve the typed
  tree and parent-child relationships through translation.
- FoxHat started with the `layer / Time / subject.command` form
  (2026-12-18): the Rust parser reads it and Build writes the scene
  text as proof. The richer `foxhat! { scene ... }` examples remain
  the future full scene form, not yet parsed (see FoxHatSyntax.md).
- Docs README referred to README/ as if it were present; it is not in
  the snapshot.
- Zoo: the three FoxHat-family roles were inconsistent. SpiderWeb is
  documented as "FoxHat backend", while LeopardSkate's README says
  LeopardSkate is the backend and SpiderWeb is not exactly a backend.
  TheZoo.md now records both and marks the choice as open.
- `WolfStorm/Engine_e_UI.txt` is an older copy of
  `Hamster/docs/Engine_e_UI.txt` (it still says Turtle is a static
  C backend and DataRabbit a C database). Prefer the Hamster one, or
  delete the old copy.
- `Hamster/docs/Engine_e_UI.txt` still mentions C-era files
  (`Hamster_EntryPoint.c`, `Hamster_Types.h`, `Hamster_*_internal.h`),
  says the UI config is `Libraries/conf/conf.txt` (the build writes
  `mode.conf`) and says the 102 elements/`core` structure lives in
  Rust files that are not in this snapshot.

## Code observations (not changed, for the author to decide)

- `Libraries/Backend/Basic.h`, `Extras.h`, `Module_ONE/TWO/THREE.h`,
  `SyntaxDynamite.h` and `Libraries/data/juca.sqlite` are byte-for-byte
  the same 3683-byte text file. They are placeholders, and
  `juca.sqlite` is not a SQLite database.
- `Libraries/Fonts/Emoji.ttf` and `Comfortaa-Bold.ttf` are identical
  files (same checksum): the emoji font is a copy of Comfortaa.
- `Libraries/Backend/backend.h` and `Libraries/data/rabbit.txt` are
  empty.
- `Creator/EeagleHeart` is spelled with a double "e"; the module is
  EagleHeart everywhere else.
- `Build.rs`: source-file selection still contains `.js` paths and must
  be changed to select the initial `.rs` DSL file only. The usage line says
  `Build.rs` while the executable is `Build`; the menu footer says
  `build_tool.bin`. Option 16 still asks for `.c` files.
- `Creator/SpiderWeb/Presets/*` and `Creator/LynxLogic/Presets/*` hold
  32 empty `.rs` files (8 Vulkan + 8 Rust in each) with the same names
  as DogRock's.
- `Creator/RustBlenderMcp/` holds only a link to an external project
  (EL4CTEO/rust-blender-mcp) and a logo.
- Files with no content for the project (`sxaxxs`, `aaa.txt`,
  `Arquivo de texto.*`, "Nova pasta") could be removed or renamed.

## Suggested next steps, in order

1. Use `translation.events` directly for AnubisStage instead of re-reading `FrontEnd_Wayland.txt`.
2. Wire `Creator/DogRock/Generators/TXT/` as the real DogRock txt destination; Build copies from there per mode.
3. Decide typed consolidation: wire typed elements/attributes/tree/presets as a real WolfStorm library, or port presets into neutral DogRock.
4. Grow complex-element presets/backend in AnubisStage one element at a time, proving state and behavior beyond the action table.
5. Only after the 2D path is solid, implement 2D MAX Rust generation into `Generators/RS/`; the translator must not be limited and Build copies the right output per mode.
6. Write the FBX importer (UFBX) and Blender importer, then connect them in HamsterAssets again.
7. Decide LeopardSkate versus SpiderWeb as the FoxHat backend and implement the FoxHat parser.
8. Add rusqlite to the crate that will own the database.
