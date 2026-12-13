# Status and Known Problems

Audit of the repository snapshot of 2026-12-13. Legend:
OK = works as described, PARTIAL = exists but incomplete,
PLAN = idea or decision without code.

## Component state

| Piece | State | Notes |
|---|---|---|
| Hamster engine (parse, layout, layers, render, input) | OK | ~13k lines of Rust, ported from C |
| Wayland window + Vulkan present | PARTIAL | UI is rasterized on CPU (HamsterRaster) and copied to the swapchain; the GPU pipeline for 2D is not connected yet (HamsterPipeline only plans) |
| 3D viewport (glTF/GLB) | PARTIAL | offscreen Vulkan with depth, composed into the viewport area; `preview-cena` makes a PNG without a window |
| FBX and .blend import | PLAN | Cargo.toml depends on `wolfstorm_fbx` and `wolfstorm_blender`; those folders only have run.sh |
| WolfStorm (2D DSL) | PARTIAL | only the JS library and the connection are in the snapshot; the Rust sources (Attributes2D, Elements2D, Layers, Tree2D, Translate2D) and WolfStorm/Examples are not |
| DogRock presets | PARTIAL | 8 files: Comum, BodyApi, Button, DockPanel, Fullscreen(+Api), Slider, mod; other elements use the common serialization. Wayland presets absent |
| DogHat (JS translator) | PARTIAL | flat element list only; output does not match what the Hamster reads (see below) |
| BatGalaxy | OK | generated per Screen from `[EVENTS]`; the "heavy" version (Viewport, NodeEditor, Timeline) is a plan |
| AnubisStage | PLAN | README and a JS stub |
| Turtle / Hare backends | OK | Rust, C ABI, loaded by the Hamster |
| Filebox | PARTIAL | file side in Turtle and Hare; no component on top |
| GLSL crate | OK | naga, GLSL to SPIR-V; 2D presets and 3D shaders |
| GLTF crate | PARTIAL | import works (rlib + C ABI); marked "incompleto" in its connection |
| FoxHat | PLAN | JS prototype parses layer/Time; the Rust parser does not exist |
| LynxLogic, SpiderWeb | PLAN | connections only; all 32 preset files are empty |
| LeopardSkate | PLAN | empty |
| Build 2D | OK | see BuildSystem.md |
| Build 1D, 9L, 3D, 3DMAX | PLAN | stubs |
| worlds/ and assets/ | PLAN | not created by any code |
| rusqlite | PLAN | not in any Cargo.toml |

## Blockers: the snapshot does not build as it is

1. `Build.rs` imports three files that do not exist:
   `FoxHat/ConexãoFoxHat.rs`, `Creator/UFBX/ConexãoUFBX.rs`,
   `Creator/Blender/ConexãoBlender.rs`.
   Likely cause for the first: the FoxHat connection content was
   saved as `Creator/EeagleHeart/ConexãoEeagleHeart.rs` (it declares
   `NOME = "FoxHat"`, `PASTA = "FoxHat"`). FoxHat/ has instead
   `ConexaoFoxHat.rs` with English names (`NAME`, `OFFERS`) and no
   `PASTA`/`PAPEL`, which `ping()` in Build.rs needs.
2. `Hamster/Cargo.toml` declares binary `squirrel` with
   `path = "src/main.rs"`, and there is no `src/main.rs`
   (the C version had Hamster_EntryPoint.c). Only `preview-cena`
   has a `main`.
3. `Hamster/Cargo.toml` depends on `../Creator/UFBX` and
   `../Creator/Blender`, which have no Cargo.toml.
4. `Build.rs` only accepts a project root that has
   `WolfStorm/Examples/`, which is missing.
5. `Creator/GLSL/output/` (cache of SPIR-V presets) is empty; the
   GLSL connection regenerates it by running the crate.

`build.log` in the repository comes from the author's full tree
(path `/media/HDK/Z/eagleheart/VulkanFox/C/1_Wolf Rust/`), which has
the missing pieces. The `Build` executable (10 MB) was built there.

## Docs versus code: contradictions found and fixed

- Old docs said Turtle/Hare/DataRabbit work "in C"; Turtle, Hare and
  DataRabbits are Rust today (C headers remain as reference).
- WolfStormSyntax listed `.(rs|h|js)` for every WolfStorm file; only
  `.js` exist in the snapshot (plus the connection in `.rs` and `.js`).
- `ConexaoWolfStorm` has two spellings: `ConexãoWolfStorm.rs` (the one
  Build.rs imports) and `ConexaoWolfStorm.js`. Same for the others.
- JS translators (DogHat) are not wired to the Hamster format:
  - `generateVulkan` emits only `id`, `tag`, `label` and action keys;
    it emits no `parent_index`, measures or colors, so nesting is lost
    (a tested example comes out as a flat list).
  - `generateWayland` emits `id=action`; Build.rs and the Hamster
    expect a `[EVENTS]` section with `id.event=action`.
- FoxHat doc: the `layer / Time / subject.command` form is the only
  one with a parser (JS). `FoxHat/Exemplos/*.rs` use another,
  richer syntax (`foxhat! { scene ... }`) and say they are read by
  `FoxHatParser.rs`, which does not exist. The two syntaxes are not
  reconciled yet (see FoxHatSyntax.md).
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
- `Build.rs`: `escolher_arquivo_js` is unused; in it, entering `0`
  computes `escolha - 1` on a `usize` (underflow). The usage line says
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

1. Restore the three missing connections and `src/main.rs` (or point
   Cargo.toml at the real entry point). Add stub crates for UFBX and
   Blender, or make those dependencies optional.
2. Make DogHat emit the real format (parent_index, measures,
   `[EVENTS]`), or declare DogHat as a pure syntax checker.
3. Register the six unregistered connections in Build.rs.
4. Decide BatGalaxy versus AnubisStage, and LeopardSkate versus
   SpiderWeb as the FoxHat backend.
5. Add rusqlite to the crate that will own the database.
