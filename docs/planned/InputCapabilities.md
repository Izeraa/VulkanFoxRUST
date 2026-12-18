# Input Capability: `requires-keyboard`

**Status: [PARTIAL] — attribute, parser, translator and Hamster focus/key routing are implemented; opening a virtual keyboard still depends on platform integration, and device cases still need testing on real hardware.**

## Purpose

`requires-keyboard` declares that an element needs keyboard input to perform its intended interaction.

It describes an **input capability**, not an operating system or device category. The author does not need to write separate rules for Android, Linux, Windows, desktop, phone or tablet.

The runtime should inspect the input capabilities actually available in the current environment. It must not assume that every phone lacks a physical keyboard or that every computer has one.

## WolfStorm syntax

The attribute group is `core.inputatt`:

```text
Input search_field() {
    core.htmlatt { .placeholder = "Search..." }
    core.inputatt { .requires_keyboard = true }
}
```

The public property name is `requires-keyboard`. In WolfStorm's typed field syntax, the field spelling is `.requires_keyboard` (the hyphenated `.requires-keyboard` is also accepted by DogRock).

The typed attribute lives in `WolfStorm/WolfStormAttributes2D.rs` as `InputAttributes { requires_keyboard: bool }`, carried by every element's `core` (`core.input` in `WolfStormElements2D.rs`). The neutral parser preserves the `inputatt` group and field, DogRock emits the frontend key `requires_keyboard=true/false` in `FrontEnd_Vulkan.txt`, and Hamster parses it into `Element::requires_keyboard`. When such an element receives focus (click or Tab), HamsterInput calls the host hook `InputHost::request_keyboard(element_id)` and routes key events to the focused element. The default host hook does nothing: actually opening a virtual keyboard is platform integration that does not exist yet.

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

Current pipeline:

1. WolfStorm parser reads `core.inputatt` and preserves the `requires_keyboard` field; the typed form is `InputAttributes` in the element's `core`.
2. DogRock serializes it as `requires_keyboard=true/false` in `FrontEnd_Vulkan.txt` (invalid boolean values produce a warning and no key).
3. HamsterParse reads `requires_keyboard` without confusing it with `adaptation=...`.
4. HamsterInput requests keyboard input through `InputHost::request_keyboard` when the element receives focus, and routes key events to the focused element.
5. The platform integration still has to decide whether a virtual keyboard can be requested and report the effective input capability to the runtime. This step is not implemented yet.

Unknown frontend keys are ignored by older readers, so the serialized field preserves compatibility.

## Future extension

The same capability model may later cover other input methods, for example pointer, touch, gamepad or stylus. Those should be specified as separate capabilities only when their behavior and runtime contract are defined. Do not turn this property into an operating-system or device-name selector.

## Implementation checklist

- [x] Add a typed WolfStorm input-attributes structure and `core.inputatt` parsing.
- [x] Preserve `requires_keyboard` through the WolfStorm tree (`core.input`) and the neutral parser groups.
- [x] Define and document the generated frontend key (`requires_keyboard=true/false`).
- [x] Parse the key in Hamster (`Element::requires_keyboard`).
- [x] Connect the requirement to focus and keyboard events (`InputHost::request_keyboard` hook). Platform text-input/virtual-keyboard opening remains open.
- [ ] Test desktop keyboard, virtual keyboard, attached keyboard and unavailable-input cases.
- [ ] Keep `KeyboardAdaptation` behavior independent and test their combined use.
