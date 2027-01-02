# Mandatory Rules for AI Review and Code Changes

> **ARCHITECTURAL RULE — DO NOT OVERRIDE**
>
> The initial source file of every WolfStorm or FoxHat program is a
> `.rs` file from the very beginning. That file contains the project's
> DSL syntax as plain text. It is not an ordinary Rust program and does
> not require `main()`, imports, Rust structs, or Rust implementation
> boilerplate.

## Required interpretation

- `.rs` is the only permitted extension for an authored program's
  initial/entry source file.
- Build must select the initial `.rs` file and pass its contents as
  text to the appropriate Rust DSL parser.
- WolfStorm and FoxHat are DSLs. Their syntax is not JavaScript and is
  not ordinary Rust source code.
- Rust is used to implement Build, lexers/parsers, typed structures,
  syntax trees, translators, connections, and runtime infrastructure.
- The DSL source file is not compiled directly with `rustc`.
- WolfStorm/FoxHat DSL entry files are not JavaScript, and their
  parser pipeline does not include JavaScript-to-Rust conversion.
- TigerGold is a separate supported translation path: it accepts
  JavaScript or C source and translates it into generated Rust (`.rs`),
  which is then compiled into a binary.

## Prohibited changes

Do not:

- introduce `.js` files as program entry points or authoring sources;
- add JavaScript parsers, JavaScript runtimes, or JavaScript libraries
  to implement WolfStorm or FoxHat DSL parsing;
- route JavaScript or C source through the WolfStorm/FoxHat DSL entry
  pipeline instead of the separate TigerGold translation path;
- restore deleted JavaScript files or recreate their former role;
- preserve a legacy `.js` selector merely for backward compatibility;
- reinterpret the DSL source `.rs` file as a conventional Rust module;
- add `fn main()`, Rust imports, or implementation boilerplate to DSL
  authoring files.
- require flags in a DSL authoring file. The author writes only the
  documented WolfStorm syntax; DogRock receives the parsed tree and
  translates it. Flags, `main()`, and Rust structure belong to the
  implementation, not to the author.

## How to handle legacy JavaScript references

Some existing implementation code may still contain `.js` filters,
selectors, comments, menu labels, or old conversion paths. These are
**migration leftovers** when they are part of the WolfStorm/FoxHat DSL
entry workflow. JavaScript as input to the separate TigerGold translator
is an approved architectural path; do not confuse the two workflows.

When reviewing or changing such code:

1. Identify every remaining JavaScript-specific path.
2. Replace the Build input selection and dispatch with the required
   `.rs` DSL source workflow.
3. Keep the DSL source separate from ordinary Rust implementation
   modules, even though both use the `.rs` extension.
4. Remove obsolete JavaScript conversion logic from the WolfStorm/FoxHat DSL workflow. Keep JavaScript/C translation inside the separate TigerGold responsibility.
5. Update tests, examples, menus, and documentation to match the
   `.rs`-only entry rule.
6. Do not claim the migration is complete until the actual code and
   tests confirm it.

If a requested change appears to conflict with this rule, stop and ask
the project owner before changing the architecture.

## Priority

This document records an explicit project decision. Apply it together
with the current architecture and status documents. Historical files,
stale comments, old examples, or leftover code do not supersede this
rule.

## Language rule

> **LANGUAGE RULE — DO NOT OVERRIDE**
>
> All code is written in English. Commands are in English. Everything
> in the implementation is in English, except file headers and
> documentation.

This applies to, among other things:

- source code, including identifiers, types, functions, variables,
  modules, and DSL commands;
- command names, command-line options, and build/menu commands;
- file and folder names created for code or commands;
- code-facing labels and messages produced by commands.

The only exceptions are file headers and documentation, which may be
written in Portuguese. Those exceptions do not permit Portuguese code,
Portuguese commands, or Portuguese identifiers.

Existing Portuguese names in code or paths are legacy leftovers to be
migrated to English, not a precedent for new code. Before a rename
that could break imports, paths, or saved data, confirm the migration
plan with the project owner.
