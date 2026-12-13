# Build System (Build.rs)

Build.rs is the maestro: one Rust file at the root, compiled to the
`Build` executable, with an interactive menu and command-line
arguments. Each folder answers through its own connection file.

## Running

    ./Build              interactive menu
    ./Build 2D           (also: 1) build the 2D output
    ./Build 6            (also: ALL) build everything
    ./Build 13           (also: CARGO) cargo build via Hamster, GLSL, GLTF
    ./Build 17           (also: PING) ping all connections

Accepted arguments: `2D|1`, `1D|2`, `9L|3`, `3D|4`, `3DMAX|5`,
`6|ALL`, `13|CARGO`, `17|PING`. Anything else prints the usage line.
Build.rs must find the project root: it walks up from the current
directory (then from the executable) until it finds a folder that
has both `Build.rs` and `WolfStorm/Examples/`.

## Menu: what exists today

| Option | Action | State |
|---|---|---|
| 1 | 2D — choose a WolfStorm `.rs` from WolfStorm/Examples, build Output/2D | **implemented** |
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
| 16 | WolfStorm: choose file and generate .txt | stale: asks for a `.c` file, does nothing after choosing |
| 17 | Ping all connections | implemented |

## What option 13 (Compile everything) does

For each of the connections Hamster, GLSL and GLTF, Build.rs sends
`cargo build --manifest-path <MANIFEST>` (debug profile), where
`MANIFEST` is the constant declared by that connection
(`Hamster/Cargo.toml`, `Creator/GLSL/Cargo.toml`,
`Creator/GLTF/Cargo.toml`). Paths therefore live in the connections,
not in Build.rs. A failure is logged (details in build.log) and the
next connection still runs; the last line reports how many succeeded.
It does not copy anything to Output/ (that is option 1).

## What option 1 (2D) does, in order

1. Lists `WolfStorm/Examples/*.rs`; you pick one.
2. `rustc` compiles it to `Output/.stage/wolfstorm_calculadora`.
3. Runs that generator with `Output/.stage/calculadora` as argument;
   it must write `FrontEnd_Vulkan.txt` and `FrontEnd_Wayland.txt`.
4. `cargo build --release --manifest-path Hamster/Cargo.toml --bin
   squirrel` (target dir: `$CARGO_TARGET_DIR` or
   `Output/.stage/cargo-target`). This step does not depend on step 3.
5. GLSL connection: reuses existing SPIR-V or runs the GLSL crate.
6. Backends: compiles TurtleBackend and HareBackend to
   `Output/2D/Libraries/BackEnd/*.bin`; extracts `[EVENTS]` into
   `Output/2D/Screen/0/BackEnd/BatGalaxy.events.txt`, generates
   `BatGalaxy.rs` and compiles `BatGalaxy.bin`.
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
        BackEnd/        BatGalaxy.rs, BatGalaxy.bin, BatGalaxy.events.txt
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
(`ensure_compiled`, the `SHADERS` catalog), and BatGalaxy's generates
the backend source (`fonte_backend`).

Registered in Build.rs (11): WolfStorm, FoxHat, Hamster, DogRock,
BatGalaxy, GLSL, GLTF, UFBX, Blender, Libraries, EternalLibraries.

Not registered: DogHat, AnubisStage, LeopardSkate, LynxLogic,
SpiderWeb, EeagleHeart. Their connection files exist but Build.rs
does not import them.

Files named by Build.rs that are **missing in this snapshot**:
`FoxHat/ConexãoFoxHat.rs` (the folder has `ConexaoFoxHat.rs`, with
English constant names), `Creator/UFBX/ConexãoUFBX.rs` and
`Creator/Blender/ConexãoBlender.rs`. Until they exist, Build.rs does
not compile. See Status.md.

## The JS connections

`Conexao<Name>.js` (no tilde) are the JS counterparts:
`module.exports = { name, offers, ping }`. Rust connections are the
ones Build.rs uses; the JS ones only prove the idea.
