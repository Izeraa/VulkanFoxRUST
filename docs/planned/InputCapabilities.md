# Input Capability: `requires-keyboard`

**Status: [PLAN] — specification documented; parser, translator and runtime support are not yet confirmed.**

## Purpose

`requires-keyboard` declares that an element needs keyboard input to perform its intended interaction.

It describes an **input capability**, not an operating system or device category. The author does not need to write separate rules for Android, Linux, Windows, desktop, phone or tablet.

The runtime should inspect the input capabilities actually available in the current environment. It must not assume that every phone lacks a physical keyboard or that every computer has one.

## Proposed WolfStorm syntax

The proposed attribute group is `core.inputatt`:

```text
Input search_field() {
    core.htmlatt { .placeholder = "Search..." }
    core.inputatt { .requires_keyboard = true }
}
```

The public property name is `requires-keyboard`. In WolfStorm's typed field syntax, its proposed Rust-style field spelling is `.requires_keyboard`.

**Important:** `core.inputatt` and `.requires_keyboard` are a proposed DSL contract. They must not be treated as already accepted by the current parser until implementation and tests confirm it.

## Meaning

When `requires-keyboard = true`:

1. The element declares that keyboard input is part of its intended interaction.
2. The translator preserves this requirement in the generated frontend representation.
3. Hamster/runtime checks the capabilities of the active environment and routes keyboard events to the focused element when a keyboard is available.
4. If no physical keyboard is available, the runtime may offer a suitable alternative, such as opening the virtual keyboard, when the platform provides one.
5. If no suitable input method exists, the element should remain in a defined unavailable or limited state rather than silently pretending that keyboard input is available.

The property does **not** mean:
- require a physical keyboard or refuse to run without one;
- identify the operating system;
- identify the device as a phone, tablet or PC;
- automatically open the virtual keyboard on every platform;
- replace focus, key-event or text-input behavior.

## Device-independent behavior

| Environment | Capability-based interpretation |
|---|---|
| Desktop with physical keyboard | Use the available keyboard input. |
| Phone with virtual keyboard | The runtime/platform may expose text input through the virtual keyboard. |
| Phone with an attached physical keyboard | Use the physical keyboard when available. |
| Tablet with or without keyboard | Inspect the actual available input methods; do not infer from the device label. |

The capability check is more reliable than rules such as `if Android` or `if desktop`.

## Relationship with existing adaptation properties

This property is separate from `KeyboardAdaptation`.

- `requires-keyboard`: declares an interaction requirement — the element needs keyboard input.
- `KeyboardAdaptation`: adapts layout when the **virtual keyboard** is visible, for example by moving a focused field above the keyboard area.

They may be used together, but neither implies the other. A field can accept keyboard input without requiring a layout change, and a layout may need to react to the virtual keyboard even when the element's input requirement is optional.

## Translation and runtime contract

Planned pipeline:

1. WolfStorm parser reads `core.inputatt` and stores a typed input requirement.
2. DogRock serializes the requirement into the generated frontend format.
3. HamsterParse reads the field without confusing it with `adaptation=...`.
4. HamsterInput checks available input methods, focus and keyboard events.
5. The platform integration decides whether a virtual keyboard can be requested and reports the effective input capability to the runtime.

The exact frontend key and Rust type should be fixed during implementation, alongside parser and runtime tests. Unknown frontend keys are currently designed to be ignored, so adding the serialized field should preserve compatibility with older readers.

## Future extension

The same capability model may later cover other input methods, for example pointer, touch, gamepad or stylus. Those should be specified as separate capabilities only when their behavior and runtime contract are defined. Do not turn this property into an operating-system or device-name selector.

## Implementation checklist

- [ ] Add a typed WolfStorm input-attributes structure and `core.inputatt` parsing.
- [ ] Preserve `requires_keyboard` through the WolfStorm tree.
- [ ] Define and document the generated frontend key.
- [ ] Parse the key in Hamster.
- [ ] Connect the requirement to focus, keyboard events and platform text-input requests.
- [ ] Test desktop keyboard, virtual keyboard, attached keyboard and unavailable-input cases.
- [ ] Keep `KeyboardAdaptation` behavior independent and test their combined use.
