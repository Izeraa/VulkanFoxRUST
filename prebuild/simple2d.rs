// Simple 2D example for Build option 2.
// The author writes only WolfStorm: no flags, no imports, no Rust main.

Head title() {
    core.htmlatt { .text = "VulkanFox Simple 2D" }
    core.styleatt { .fontcolor = "#f9fafb", .fontsize = "4vh", .background = "#111827" }
    core.layoutatt { .x = "0vw", .y = "0vh", .width = "100vw", .height = "12vh" }
}

SidebarLeft menu() {
    core.htmlatt { .text = "Menu" }
    core.styleatt { .fontcolor = "#f9fafb", .background = "#1f2937" }
    core.layoutatt { .x = "0vw", .y = "12vh", .width = "18vw", .height = "80vh" }

    Button home_button() {
        core.htmlatt { .text = "Home" }
        core.scriptatt { .onclick = "screen:0" }
        core.layoutatt { .x = "2vw", .y = "20vh", .width = "14vw", .height = "8vh" }
    }

    Button close_button() {
        core.htmlatt { .text = "Close" }
        core.scriptatt { .onclick = "window:close" }
        core.layoutatt { .x = "2vw", .y = "32vh", .width = "14vw", .height = "8vh" }
    }
}

Main content() {
    core.layoutatt { .x = "22vw", .y = "18vh", .width = "70vw", .height = "66vh" }

    Heading hello() {
        core.htmlatt { .text = "Hello, WolfStorm" }
        core.styleatt { .fontcolor = "#111827", .fontsize = "5vh" }
        core.layoutatt { .x = "26vw", .y = "24vh", .width = "50vw", .height = "10vh" }
    }

    Paragraph description() {
        core.htmlatt { .text = "Simple 2D file. Build option 2 translates this into txt." }
        core.styleatt { .fontcolor = "#374151", .fontsize = "3vh" }
        core.layoutatt { .x = "26vw", .y = "38vh", .width = "56vw", .height = "12vh" }
    }

    Button start_button() {
        core.htmlatt { .text = "Start" }
        core.scriptatt { .onclick = "screen:1" }
        core.layoutatt { .x = "26vw", .y = "56vh", .width = "20vw", .height = "9vh" }
    }
}

Foot footer() {
    core.htmlatt { .text = "VulkanFox 2D" }
    core.styleatt { .fontcolor = "#f9fafb", .background = "#111827" }
    core.layoutatt { .x = "0vw", .y = "92vh", .width = "100vw", .height = "8vh" }
}
