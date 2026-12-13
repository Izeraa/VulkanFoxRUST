// VulkanFox example — our struct-block syntax.
// WolfStorm declares the visual; FoxHat declares the scene.

Head titulo() {
    core.htmlatt { .text = "VulkanFox - Menu do Jogo" }
    core.styleatt { .fontcolor = "#f9fafb", .fontsize = "4vh" }
}

Main menu() {
    Button btn_jogar() {
        core.htmlatt { .text = "Jogar" }
        core.scriptatt { .onclick = "screen:2" }
    }
    Button btn_config() {
        core.htmlatt { .text = "Configuracoes" }
        core.scriptatt { .onclick = "screen:1" }
    }
    Button btn_fechar() {
        core.htmlatt { .text = "Fechar" }
        core.scriptatt { .onclick = "window:close" }
    }
}

// FoxHat scene: layer organizes, Time says when.
layer 5 {
  Time (00:00) { alice.animation("idle") }
  Time (00:05) { alice.animation("walk"); alice.movex(0.5)m }
  Time (00:08) { alice.animation("jump") }
}
