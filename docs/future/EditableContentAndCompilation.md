# Editable Content, Compilation and Creation

Status: **[FUTURE DIRECTION]**. This document records an architectural direction, not a claim that the complete creator or pipeline is implemented.

## Goal

VulkanFox is intended to become a 3D creation program for making games, videos and animations. The long-term goal is to let creators and players inspect, edit, reuse and recombine game content instead of keeping every useful resource locked inside compiled code.

A player should be able to change an existing experience—for example, choose a different starting character, edit dialogue or translate the game—and eventually reuse its objects and resources to assemble a new SpiderWeb project.

The creator/editor itself will be opened up further in the future. The current priority is to build the foundations it will use.

## Main principle

> Editable during creation, compiled when necessary, efficient during execution.

Not everything should use the same storage or execution format. Choose the format according to the job:

| Format | Intended responsibility |
|---|---|
| `.sqlite` | Structured, editable content and persistent data, such as object properties, character attributes, dialogue and translations |
| Source files / DSL | Human-editable instructions and composition, including WolfStorm and FoxHat source |
| `.bin` | Compiled code, generated runtime data or packaged artifacts that should be loaded efficiently |

A binary is an output format, not the mandatory destination for every resource. Content that should remain editable or be replaceable by players can stay in SQLite or another suitable source format. The build may generate binary artifacts from selected content when that improves loading or execution.

## Rust and the build pipeline

The engine, UI and implementation infrastructure are written and compiled with Rust. Rust is responsible for the actual implementation: runtime systems, parsers, typed structures, translators, build tools and native modules.

WolfStorm and FoxHat are DSLs. Their authored `.rs` files contain DSL text and are read by Build as source text; they are **not** ordinary Rust modules and are not passed directly to `rustc` as conventional Rust programs.

A future creation/build pipeline can:

1. Read DSL source and editable content.
2. Parse and validate instructions and references.
3. Resolve FileBox resources and SpiderWeb relationships.
4. Generate the typed data or code required by the runtime.
5. Compile Rust implementation code and selected generated modules.
6. Produce `.bin` artifacts or packages where useful.
7. Keep intentionally editable databases and resources available to the project.

The exact artifact formats, cache rules and packaging mechanism remain open for later design.

## FileBox: editable content and reusable pieces

FileBox is intended to organize reusable game and creation content, including subjects/objects and their associated data.

SQLite can store structured information that creators may want to edit without recompiling the engine, for example:

- Character and object properties.
- Gameplay attributes such as life, attack, defense and mana.
- Movement properties such as speed and acceleration.
- Dialogue lines and localized text for multiple languages.

A game can request a dialogue entry by a stable identifier and use the selected language's SQLite data. A community translator can provide or edit a language database without changing the engine's Rust source.

The same principle applies to editable properties: the engine/runtime reads structured values from storage rather than requiring every value to be hard-coded into compiled code.

## SpiderWeb: recomposing content

FileBox stores and organizes reusable pieces; SpiderWeb describes how pieces are connected and composed into a project or scene.

A future creator should let a user select existing FileBox objects and resources, arrange them, define relationships and create a new SpiderWeb. The user should be able to build on existing content instead of starting from an empty project.

The intended separation is:

- **FileBox:** stores and organizes reusable content and its editable data.
- **SpiderWeb:** connects and composes content into a scene, experience or project.
- **Script3D / FoxHat:** describes scene elements and their behavior.
- **VulkanFox runtime:** executes and presents the resulting experience.

## Modding and user freedom

The long-term direction is to support player-created variations and community content, such as:

- Changing a game's starting character.
- Editing character and object properties.
- Replacing or adding dialogue.
- Translating a game through language data.
- Reusing models, animations, sounds and other resources.
- Building alternate scenes, stories or games from existing pieces.

This is a creation-oriented architecture: the engine supplies tools and runtime capabilities, while projects supply content and composition. The degree of freedom can be defined by each project, but the underlying formats should make reuse and editing possible.

User-created content and scripts will still need validation and appropriate execution boundaries. Editability should not mean that untrusted content automatically receives unrestricted access to the host system.

## Current implementation boundary

This document describes a future direction. It does not mean that the complete 3D creator, open modding workflow, player-facing FileBox editor, SpiderWeb generation pipeline, localization workflow or content-to-binary compiler already exists.

Some Rust backends are already compiled into `.bin` dynamic libraries, and existing project documents describe current FileBox and 3D work. Those implemented pieces are not evidence that the full future workflow is finished.

Related documents:

- [Architecture](../Architecture.md)
- [Build System](../BuildSystem.md)
- [Worlds and Assets](../WorldsAndAssets.md)
- [FoxHat Syntax](../FoxHatSyntax.md)
