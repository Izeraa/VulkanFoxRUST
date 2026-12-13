// VulkanFox example to compile — our struct-block syntax.
// WolfStorm declares the visual. DogRock translates it into
// FrontEnd_Vulkan.txt and FrontEnd_Wayland.txt.

Head titulo() {
    core.htmlatt { .text = "VulkanFox - Menu do Jogo" }
    core.styleatt { .fontcolor = "#f9fafb", .fontsize = "4vh" }
    core.layoutatt { .x = "0vw", .y = "0vh", .width = "100vw", .height = "12vh" }
}

Main menu() {
    core.layoutatt { .x = "35vw", .y = "25vh", .width = "30vw", .height = "50vh" }

    Button btn_jogar() {
        core.htmlatt { .text = "Jogar" }
        core.scriptatt { .onclick = "screen:2" }
        core.layoutatt { .x = "40vw", .y = "30vh", .width = "20vw", .height = "8vh" }
    }

    Button btn_config() {
        core.htmlatt { .text = "Configuracoes" }
        core.scriptatt { .onclick = "screen:1" }
        core.layoutatt { .x = "40vw", .y = "42vh", .width = "20vw", .height = "8vh" }
    }

    Button btn_fechar() {
        core.htmlatt { .text = "Fechar" }
        core.scriptatt { .onclick = "window:close" }
        core.layoutatt { .x = "40vw", .y = "54vh", .width = "20vw", .height = "8vh" }
    }
}

Foot rodape() {
    core.htmlatt { .text = "Feito com WolfStorm em vw/vh" }
    core.layoutatt { .x = "0vw", .y = "92vh", .width = "100vw", .height = "8vh" }
}
