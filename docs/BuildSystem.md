# Build System (Build.rs)

Build.rs is the maestro: one Rust file at the root, compiled to the
`Build` executable, with an interactive menu and command-line
arguments. Each folder answers through its own connection file.

## prebuild/ — where the creator's DSL source files live

`prebuild/` is a folder in the project root. The **initial source file
of every authored program is `.rs`** and contains WolfStorm or FoxHat
DSL from the start. This is the entry file selected by Build—not a
JavaScript file and not a JavaScript file converted later. Build must
read it as DSL text; it must not compile it as an ordinary Rust program.

This is the project's required architecture. The current `Build.rs`
implementation still contains `.js` selection paths; those are legacy
code that must be migrated to `.rs`, not a reason to author new `.js`
files.

    prebuild/
      menu_jogo.rs        one file = one program (WolfStorm DSL)
      outro_app.rs
      README.md           short note (the Build ignores it)

Rules:

- The required input is a `.rs` file directly inside `prebuild/`; the
  Build must not select `.js` files. It does not look in subfolders.
  Each selected `.rs` file is parsed as DSL text.
- The Build creates `prebuild/` when it does not exist and warns
  when it is empty. The project root is found without it, so
  deleting the folder is safe.
- The engine's own ready-made examples stay in `WolfStorm/Examples/`
  (not read by the Build): copy one into `prebuild/` to build it.
- The Build never writes into `prebuild/`; everything it produces
  goes to `Output/`.
- Which DSL a file belongs to is decided by the Build/parser: a file with
  `layer N { Time (...) }` is FoxHat; a file with `Type name() { ... }`
  is WolfStorm.

## Running

    ./Build              interactive menu
    ./Build 2D           (also: 1) build the 2D output
    ./Build 6            (also: ALL) build everything
    ./Build 13           (also: CARGO) cargo build via Hamster, GLSL, GLTF
    ./Build 14           (also: BAIXAR) download UFBX, Blender, Blender MCP
    ./Build 17           (also: PING) ping all connections

Accepted arguments: `2D|1`, `1D|2`, `9L|3`, `3D|4`, `3DMAX|5`,
`6|ALL`, `13|CARGO`, `14|BAIXAR`, `17|PING`. Anything else prints the usage line.
Build.rs must find the project root: it walks up from the current
directory (then from the executable) until it finds a folder that
has both `Build.rs` and `WolfStorm/`.

## Menu: what exists today

| Option | Action | State |
|---|---|---|
| 1 | 2D — choose the initial `.rs` DSL file from prebuild/, build Output/2D | **migration pending in Build.rs** |
| 2 | 1D MiniApp | stub: warns "no generator", produces nothing |
| 3 | 9L LightApps | stub |
| 4 | 3D games | stub |
| 5 | 3DMAX | stub |
| 6 | Build all (runs 1–5) | works, but only 2D produces output |
| 7 | Run the Hamster runtime | TODO |
| 8 | Run a mode | TODO |
| 9 | Clean Output/ | TODO |
| 10 | List outputs | TODO |
| 11 | WolfStormGLSL presets | TODO (GLSL runs inside option 1) |
| 12 | New Screen in a mode | TODO |
| 13 | Compile everything: `cargo build` on the Hamster, GLSL and GLTF connections | **implemented** |
| 14 | Download UFBX, Blender and Blender MCP | **implemented** |
| 16 | WolfStorm: choose a `.rs` DSL file from prebuild/ and generate the two `.txt` into Output/.stage/<name>/ | **migration pending** |
| 17 | Ping all connections | implemented |

## What option 13 (Compile everything) does

Build.rs calls one function in each of the three connections:
`conexao_hamster::cargo_build_release(root)`,
`conexao_glsl::cargo_build_release(root)` and
`conexao_gltf::cargo_build_release(root)`.

Each function lives inside its connection and runs
`cargo build --release --manifest-path <MANIFEST>`
(`Hamster/Cargo.toml`, `Creator/GLSL/Cargo.toml`,
`Creator/GLTF/Cargo.toml`). It returns a sentence on success or the
Cargo error output. A failure is logged (details in build.log) and
the next one still runs; the last line reports how many succeeded.
It does not copy anything to Output/ (that is option 1).

## What option 14 (download) does

Build.rs asks each connection to create its folder and download its
project (`baixar(root)`, shared code in `Libraries/BaixarRepositorio.rs`):

| Connection | Folder created | Source |
|---|---|---|
| ConexãoUFBX.rs | `Creator/UFBX/UFBX` | https://github.com/ufbx/ufbx |
| ConexãoBlender.rs | `Creator/Blender/blender` | https://projects.blender.org/blender/blender.git, then the GitHub mirror https://github.com/blender/blender.git |
| ConexãoMcpBlender.rs | `Creator/RustBlenderMcp/rust-blender-mcp` | https://github.com/EL4CTEO/rust-blender-mcp |

The connection only decides the folder and the addresses; the Build
passes the downloader (`baixar(root, baixador)`). It runs `git clone --depth 1`; without git, GitHub addresses are
downloaded as a tarball with curl and tar. A folder that already has
files is left alone. A failure is logged and the next one still runs.
The Blender source is large, so Build asks `[s/N]` before it
downloads. The addresses and folders are the constants `DESTINO` and
`REPOSITORIOS` at the top of each connection.

## What option 1 (2D) does, in order

1. **Required behavior:** lists `prebuild/*.rs`; you pick the program's
   initial source file. That `.rs` file already contains DSL text and is
   read as text—not compiled as a Rust program. The current Build.rs still
   has legacy `.js` selectors, so this step is not yet implemented as specified.
2. The Build chooses the DSL: the FoxHat connection recognizes
   `layer N { Time (...) }`; today it only warns, because only
   WolfStorm generates output.
3. WolfStorm reads the syntax into a tree (`WolfStormTree2D.rs`) and
   DogRock translates it into `FrontEnd_Vulkan.txt` and
   `FrontEnd_Wayland.txt` (`Output/.stage/calculadora/`). A syntax
   error stops this step with the line number; unknown elements,
   fields and bad values are warnings.
4. `cargo build --release --manifest-path Hamster/Cargo.toml --bin
   squirrel` (target dir: `$CARGO_TARGET_DIR` or
   `Output/.stage/cargo-target`). This step does not depend on step 3.
5. GLSL connection: reuses existing SPIR-V or runs the GLSL crate.
6. Backends: compiles TurtleBackend and HareBackend to
   `Output/2D/Libraries/BackEnd/*.bin`. If any element declares an
   action, it extracts `[EVENTS]` into
   `Output/2D/Screen/0/BackEnd/AnubisStage.events.txt`, generates
   `AnubisStage.rs` and compiles `AnubisStage.bin`. With no actions
   there is no AnubisStage in the output.
7. Publishes the two frontend files and the shaders to both
   `Libraries/FrontEnd` and `Screen/0/FrontEnd`, copies
   `Libraries/data/models` to `Output/2D/Libraries/data/models`,
   writes `Libraries/conf/mode.conf` and copies the executable to
   `Output/2D/squirrel`.

Every step is isolated: a failure is logged and the build goes on.
If the frontends were not generated the output is reported as
**partial**.

## Output/2D layout

    Output/2D/
      squirrel
      Libraries/
        BackEnd/        TurtleBackend.bin, HareBackend.bin
        FrontEnd/       FrontEnd_Vulkan.txt, FrontEnd_Wayland.txt,
                        shaders/ (ghost.*.spv, presets/*.spv, mesh3d, unlit)
        conf/mode.conf
        data/models/
      Screen/0/
        FrontEnd/       same files and shaders
        BackEnd/        AnubisStage.rs, AnubisStage.bin, AnubisStage.events.txt
    Output/.stage/      temporary build files (generator, cargo target)

`mode.conf` written for 2D:

    mode=2d
    activate=2D
    activation_call=2D_Activate()
    layer_min=151
    layer_max=200
    layout=libraries
    ui_tier=standard
    units=vw,vh

(There is no `storage=` key; see DatabaseRusqlite.md.)

## build.log

Zeroed on every run. Limits: 5 MB total, 200 lines per message, 500
characters per line. The terminal shows only 5 lines of an error's
detail; the rest is in the file, so the disk and the syslog never fill.
Markers: `[✓]` ok, `[!]` warning, `[✗]` error, `[i]` information.

## Connections

Each folder has a `Conexão<Name>.rs` that answers `ping()` with
`"pong"` and exposes constants: `NOME`, `PASTA`, `PAPEL`, plus
whatever applies (`RECEBE_DE`, `ENTREGA_PARA`, `OFERECE`, `ESTADO`,
`MANIFEST`...). The GLSL connection also does work
(`ensure_compiled`, the `SHADERS` catalog), and AnubisStage's generates
the backend source (`fonte_backend`); WolfStorm's reads the syntax
(`ler`) and DogRock's translates it (`traduzir`).

Registered in Build.rs (11): WolfStorm, FoxHat, Hamster, DogRock,
AnubisStage, GLSL, GLTF, UFBX, Blender, Libraries, EternalLibraries.

Not registered: BatGalaxy (replaced), LeopardSkate, LynxLogic,
SpiderWeb, EeagleHeart. Their connection files exist but Build.rs
does not import them.

The connections for FoxHat, UFBX, Blender and McpBlender that
Build.rs imports exist (`FoxHat/ConexãoFoxHat.rs`, `Creator/UFBX/ConexãoUFBX.rs`,
`Creator/Blender/ConexãoBlender.rs`, `Creator/RustBlenderMcp/ConexãoMcpBlender.rs`).
UFBX and Blender have no crate yet; the connections only download
the external projects (option 14).

Every connection is implemented in Rust (docs/Connections.md).
Connections never import each other: the Build is the only place that
knows the map.
