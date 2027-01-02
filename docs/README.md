# VulkanFoxRUST — Documentation

docs/ is the organized documentation. README/ (when present in the author's tree) is Anderson's place for drafts, history and experiments. Information may be copied into docs/ when it becomes a decision.

Statements are checked against the repository. Plans are marked **[PLAN]**; known disagreements are listed in Status.md.

## Mandatory rule for AI agents

Read [AI_REVIEW_RULES.md](AI_REVIEW_RULES.md) before reviewing, refactoring, or generating code. It defines the non-negotiable `.rs`-only entry-file rule and explains how to treat remaining `.js` references as legacy migration leftovers—not supported architecture.

## Graphics priority — Vulkan first

**Vulkan is the primary graphics API of VulkanFox.** Architecture, new graphics work, translators, shaders, integration, tests and maintenance must prioritize Vulkan. OpenGL is not an equal-priority backend; it may be considered only as a secondary compatibility path when there is a concrete reason. VulkanFox does not promise support for devices whose GPU or driver lacks Vulkan support.

This is a priority decision, not a claim that every Vulkan rendering path is complete or GPU-accelerated. Check [Status.md](Status.md) for verified implementation state.

## Reading order

| File | What it answers |
|---|---|
| AI_REVIEW_RULES.md | Mandatory constraints for AI review and code changes |
| Architecture.md | Pipeline, Hamster, backends and layers |
| Connections.md | The rule that only Build knows the subsystem map |
| BuildSystem.md | Build.rs, source files, Output/ and connections |
| Status.md | Working parts, partial work, plans and known problems |
| WolfStormSyntax.md | The 2D DSL and its Rust implementation |
| WolfStormElements.md | WolfStorm element catalog and what each family means |
| Hamster.md | Hamster runtime: parse, layout, input, render and adaptation |
| TigerGold.md | TigerGold: JavaScript/C-to-Rust translator, generated Rust and binary output; historical names |
| TigerSilver.md | Filebox 3D object instructions translated to Vulkan-first graphics through generated Rust and binary output |
| planned/CameraGameplayAndGravityProfiles.md | [PLAN] Camera, world, gameplay and gravity profiles; development priorities and EagleHeart integration |
| DatabaseDocumentationConvention.md | [RULE] Required `nome+sql.txt`, `nome+regras.txt` and `nome+funções.txt` companions for every SQLite database |
| regras/ResponsivenessPrinciples.md | Adaptation properties and which elements receive them |
| planned/InputCapabilities.md | [PARTIAL] Device-independent input capabilities, including `requires-keyboard` |
| regras/DogRock.md | DogRock translator rules and generator folders |
| regras/AnubisStage.md | Complex-element presets and backend role |
| regras/Build2DAnd2DMax.md | 2D txt output versus future 2D MAX Rust/binary output |
| legacy/README.md | Old documentation audit rules; legacy is memory, not automatic truth |
| FoxHatSyntax.md | The 3D/backend DSL; layer/Time parser implemented, scene form planned |
| EagleHeart.md | Baking 3D into named SVG/PNG layers; game gets progressively lighter |
| WorldsAndAssets.md | worlds/ and assets/ for 3D |
| DatabaseRusqlite.md | DataRabbit and the rusqlite decision |
| TheZoo.md | Meaning and role of project names |

## Current decisions

- Vulkan is the primary graphics API. New graphics architecture and implementation prioritize Vulkan; OpenGL is secondary and optional for compatibility, not an equal-priority target.
- This Vulkan-first decision does not mean all graphics paths are already GPU-accelerated or complete; see Status.md.

- WolfStorm and FoxHat are domain-specific languages (DSLs).
- The initial/entry source file for WolfStorm and FoxHat DSL programs is `.rs` from the beginning. It contains only DSL syntax, is read as text by Build and interpreted by Rust parsers. It is not an ordinary Rust program and does not need `main()`, imports or Rust boilerplate.
- TigerGold is a separate translation path: it accepts JavaScript or C source, translates that code to generated Rust (`.rs`), and compiles the generated Rust into a binary. This does not change the `.rs`-only entry rule for WolfStorm/FoxHat DSL programs.
- Parser, typed structures, translators, connections and infrastructure are implemented in Rust.
- JavaScript/C inputs belong to TigerGold, not to the WolfStorm/FoxHat DSL entry-file workflow.
- 2D programs generate `FrontEnd_Vulkan.txt` and `FrontEnd_Wayland.txt`, read by Hamster.
- 3D programs, worlds/ and assets/ remain planned; see WorldsAndAssets.md.
- Filebox organizes subjects and objects. Turtle and Hare already have file-side code.
- Database: rusqlite **[PLAN — not yet a dependency of any Cargo.toml]**. DataRabbit remains preserved as history.
- **Every SQLite database must have three companion documentation files:** `nome+sql.txt`, `nome+regras.txt` and `nome+funções.txt`. This applies repository-wide, not only to gameplay modules. See DatabaseDocumentationConvention.md.
- DogRock translates WolfStorm visual elements with Vulkan as its primary graphics target; OpenGL, if supported, is secondary. Its existing 2D text outputs remain part of the documented pipeline; its Rust generator path produces `.rs` source for compilation into a binary.
- Code and commands are in English; only file headers and documentation may be in Portuguese.
- Elements and adaptation properties are different concepts. The catalog has 157 element variants; 104 elements that need adaptation receive a translator preset, while simple elements receive none by default.
- DogRock emits `adaptation=...`; Hamster reads it and applies mobile/desktop behavior in layout and input.
- `requires-keyboard` is an input-capability attribute (`InputAttributes`, declared with `core.inputatt { .requires_keyboard = true }`), distinct from `KeyboardAdaptation`. DogRock emits `requires_keyboard=true/false`; Hamster requests keyboard input when the element receives focus. Opening a virtual keyboard still depends on platform integration.
- Build menu starts with `1) 2DMAX` as a placeholder and `2) 2D` as the implemented txt path. 2D MAX is documented, not implemented.
- TigerGold is the current translator name, with historical naming BatGalaxy → AnubisStage → TigerGold. It translates JavaScript or C source into Rust and compiles the generated Rust into a binary. See [TigerGold.md](TigerGold.md).
- TigerSilver translates Filebox 3D object instructions to Vulkan-first graphics through generated Rust and binary output; OpenGL is a secondary compatibility possibility. See [TigerSilver.md](TigerSilver.md).

## Repository map

    Build.rs            central coordinator and build menu
    Build               compiled Build executable
    prebuild/           author-written .rs files containing DSL text
    WolfStorm/          2D DSL: Rust parser, typed structures and connection
    FoxHat/             3D/backend DSL: Rust layer/Time parser and examples
    Hamster/            engine/runtime (Rust crate, binary "squirrel")
    Creator/            translators, backends and compilers
      DogRock/          WolfStorm -> Vulkan/Wayland translator
      AnubisStage/      WolfStorm backend
      BatGalaxy/        previous backend, preserved as history
      GLSL/             GLSL -> SPIR-V crate (naga)
      GLTF/             glTF/GLB importer crate
      LynxLogic/        planned FoxHat translator
      SpiderWeb/        planned FoxHat scenario generator
      LeopardSkate/     FoxHat specification library and backend
      EeagleHeart/      notes and 3D API sketch
      UFBX/, Blender/   external project connections
    Libraries/          backends, fonts, data and shared libraries
    Output/             build products
    Hamster/docs/       engine notes

## From README/

The three main documents in README/ remain the deep reference: architecture, AI context and code guide. They are not part of this snapshot. When older drafts disagree with current decisions, the decisions above and the code take precedence.
