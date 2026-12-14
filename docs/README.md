# VulkanFoxRUST — Documentation

docs/ is the organized documentation. README/ (when present in the
author's tree) is Anderson's place of mess and ideas — drafts,
history and experiments live there, and information may be copied
into docs/ when it becomes decision.

Every statement in these files was checked against the code of the
repository snapshot. Where something is a plan and not a fact, it is
marked **[PLAN]**. Where docs and code disagree, the code is the
final truth and the disagreement is listed in Status.md.

## Reading order

| File | What it answers |
|---|---|
| Architecture.md | How the pieces fit: pipeline, Hamster, backends, layers |
| Connections.md | The telephone rule: only the Build knows the map |
| BuildSystem.md | What Build.rs does today, prebuild/, Output/ layout, connections |
| Status.md | What works, what is partial, what is plan, known problems |
| WolfStormSyntax.md | The 2D DSL: syntax and organization |
| FoxHatSyntax.md | The 3D/backend DSL: syntax and prototype state |
| WorldsAndAssets.md | worlds/ and assets/ for 3D (plan) |
| DatabaseRusqlite.md | DataRabbit today, rusqlite as the decision |
| JsTransition.md | Why there is JS next to Rust |
| TheZoo.md | The meaning of every name |

## Current decisions (2026-12-13)

- Syntax: struct blocks, simple to write, classic to compile, as
  compatible as possible with C and Rust. Names in English.
  See WolfStormSyntax.md.
- Three sibling projects, same organization and file names:
  VulkanFoxC, VulkanFoxRUST, VulkanFoxJS. This repository is the
  Rust one. Each module has its own JS library, united in a single
  library to help whoever is writing. The JS entry syntax avoids
  declaring main and is not a loose .txt without help.
- 2D programs generate .txt (FrontEnd_Vulkan.txt and
  FrontEnd_Wayland.txt, read by the Hamster). 3D programs work with
  glib and Rust in layers **[PLAN]**. See WorldsAndAssets.md.
- worlds/ (phases, scenarios) and assets/ (meshes, bitmaps) are to
  be created by the build in the 3D/3DMAX outputs, not stored in the
  repository **[PLAN — not implemented in Build.rs yet]**.
- Filebox organizes subjects/objects. It does not work yet, so
  changing its component now breaks nothing. Turtle and Hare
  already have its file-side code.
- Database: rusqlite **[PLAN — not yet a dependency of any
  Cargo.toml]**. DataRabbit (Anderson's own simple .txt database)
  stays preserved as history. See DatabaseRusqlite.md.
- FoxHat is the future 3D: characters walking and animating,
  perhaps downloaded animations, organized by Filebox. Anderson does
  not intend to model 3D.
- Translators (DogRock in Rust, DogHat in JS) turn WolfStorm into
  FrontEnd_Vulkan.txt and FrontEnd_Wayland.txt. The translator
  language is a choice; the Hamster engine is what matters most.
- The WolfStorm backend is AnubisStage. It replaced BatGalaxy,
  which stays in Creator/BatGalaxy only as history. Elements that
  declare an action pass through AnubisStage: the build generates
  AnubisStage.rs and the output gets AnubisStage.bin.

## Repository map

    Build.rs            the maestro (menu + 2D build)
    Build               compiled binary of Build.rs (committed)
    prebuild/           the creator's .js files: what the Build reads
    WolfStorm/          2D DSL: syntax reader (WolfStormTree2D.rs),
                        JS library (LibWolffStorm.js joins the pieces),
                        connection, Examples/*.js (samples)
    FoxHat/             3D/backend DSL: JS prototype (Libfoxhat.js joins
                        the pieces) + examples
    Hamster/            engine/runtime (Rust crate, bin "squirrel")
    Creator/            translators, backends, compilers
      DogRock/          translator: WolfStorm tree -> Vulkan/Wayland .txt
      DogHat/           same idea, JS
      AnubisStage/      WolfStorm backend: generates AnubisStage.rs/.bin
      BatGalaxy/        previous backend (history)
      GLSL/             GLSL -> SPIR-V crate (naga)
      GLTF/             glTF/GLB importer crate
      LynxLogic/        FoxHat translator (presets still empty)
      SpiderWeb/        FoxHat scenario generator (presets empty)
      LeopardSkate/     FoxHat backend (empty, JS/Rust connection)
      EeagleHeart/      notes, 3D API sketch, SVG idea
      UFBX/, Blender/   connection + run.sh; the Build option 14
                        downloads the external projects into them
    Libraries/          Backend (Turtle, Hare, DataRabbit...),
                        EternalLibraries, Fonts, data/models
    Output/             build products (empty in the repository)
    Hamster/docs/       Engine_e_UI.txt (most up to date notes)

## From README/ (copied information)

The three main documents in README/ remain the deep reference:
01 - Arquitetura (architecture, state legend OK/PARCIAL/PLANO),
02 - Contexto para IA (operational context for agents),
03 - Guia de Codigo (practical guide for humans).
They are not part of this snapshot. They may contain contradictions
with older drafts; when they disagree with the decisions above, the
decisions above win, and the code is the final truth.
