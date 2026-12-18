// Keyboard input example for Build option 2.
// The author writes only WolfStorm: no flags, no imports, no Rust main.
// core.inputatt declares an input capability, not a device rule:
// the search field needs keyboard input, wherever the keyboard comes from.

Head title() {
    core.htmlatt { .text = "VulkanFox - Keyboard" }
    core.styleatt { .fontcolor = "#f9fafb", .fontsize = "4vh", .background = "#111827" }
    core.layoutatt { .x = "0vw", .y = "0vh", .width = "100vw", .height = "12vh" }
}

Main content() {
    core.layoutatt { .x = "25vw", .y = "25vh", .width = "50vw", .height = "40vh" }

    Input search_field() {
        core.htmlatt { .text = "Search..." }
        core.inputatt { .requires_keyboard = true }
        core.layoutatt { .x = "30vw", .y = "32vh", .width = "40vw", .height = "9vh" }
    }

    Button close_button() {
        core.htmlatt { .text = "Close" }
        core.scriptatt { .onclick = "window:close" }
        core.layoutatt { .x = "40vw", .y = "48vh", .width = "20vw", .height = "8vh" }
    }
}
