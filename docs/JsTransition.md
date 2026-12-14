# Pseudo-JavaScript Input Format

## The `.js` files are not JavaScript

In VulkanFox, the `.js` extension is used for an **input/intermediate source format that only looks like JavaScript by convention**. These files are "fake JavaScript" (pseudo-JavaScript): they are not ordinary JavaScript programs and must not be treated as executable JavaScript.

The extension does not define the language grammar. The VulkanFox/WolfStorm project defines that grammar and its translation rules.

## Structural rules

- Preserve Rust-like declarations such as `struct`, `enum`, typed fields, function signatures and their relationships.
- Do not replace structs or enums with JavaScript object literals, classes, maps or other JavaScript constructs.
- Do not rewrite typed fields as untyped properties.
- Do not assume that `module.exports`, imports, Node.js, a JavaScript runtime or JavaScript semantics are part of this format.
- Do not "correct" the files to make them valid JavaScript. Their purpose is to be read by the project's own translation pipeline.
- Names, field types, nesting and relationships are part of the source model and must survive translation into Rust.

A file ending in `.js` is therefore **not evidence that its contents are JavaScript**. It is an input file in VulkanFox's custom pseudo-JavaScript notation.

## WolfStorm reference files and current copies

The original Rust files stored in `WolfStorm/referencia/` are the structural reference for the corresponding WolfStorm files.

The six files currently placed directly in `WolfStorm/` were initially copied from those `.rs` references without changing their contents. This was deliberate: it preserves the original declarations as a safe baseline. These copies have not, merely by receiving a `.js` extension, become JavaScript or undergone a syntax conversion.

When the custom input notation is refined, changes must follow the project's actual grammar and translation design while preserving the original structures and semantics.

## Translation principle

The intended direction is:

1. Read the project's custom `.js` input format using its own parser/translator.
2. Preserve declarations, types, names and relationships.
3. Generate the corresponding Rust representation.
4. Keep the Rust output faithful to the input model.

**The `.js` files are source notation for VulkanFox, not JavaScript applications. Rust structures must remain structures throughout the translation.**
