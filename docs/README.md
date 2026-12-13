# VulkanFoxRUST — Documentation

docs/ is the organized documentation. README/ is Anderson's
place of mess and ideas — drafts, history and experiments live
there, and information may be copied from it into docs/ when it
becomes decision.

## Current decisions (2026-12-13)

- Syntax: struct blocks, simple to write, classic to compile,
  as compatible as possible with C and Rust. Names in English.
  See WolfStormSyntax.md.
- Three sibling projects, same organization and file names:
  VulkanFoxC, VulkanFoxRUST, VulkanFoxJS. Each module has its
  own JS library, united in a single library to help whoever
  is writing. The JS entry syntax avoids declaring main and is
  not a loose .txt without help.
- 2D programs generate .txt. 3D programs work with glib and
  Rust in layers. See WorldsAndAssets.md.
- worlds/ (phases, scenarios) and assets/ (meshes, bitmaps)
  are created by the build in 3D/3DMAX outputs, not stored in
  the repository.
- Filebox organizes subjects/objects. It does not work yet,
  so changing its component now breaks nothing.
- Database: rusqlite. DataRabbit (Anderson's own simple .txt
  database, dynamic variables in C) stays preserved as
  history. See DatabaseRusqlite.md.
- FoxHat is the future 3D: characters walking and animating,
  perhaps downloaded animations, organized by Filebox.
  Anderson does not intend to model 3D.
- Translators (DogHat, BatGalaxy) receive .js and generate
  .c, .rs or .bin. The translator language is a choice; the
  Hamster engine is what matters most.

## From README/ (copied information)

The three main documents in README/ remain the deep reference:
01 - Arquitetura (architecture, state legend OK/PARCIAL/PLANO),
02 - Contexto para IA (operational context for agents),
03 - Guia de Codigo (practical guide for humans).
They may contain contradictions with older drafts in README/;
when they disagree with the decisions above, the decisions
above win, and the code is the final truth.
