// Exemplo WolfStorm: menu com dois botões.
// btn_jogar vai para a Screen 2 (a Hamster resolve); btn_fechar passa pelo AnubisStage.
Head titulo() {
    core.id = "titulo"
    core.htmlatt { .text = "VulkanFox - Menu do Jogo" }
    core.styleatt { .fontcolor = "#f9fafb", .fontsize = "4vh", .left = "10vw", .top = "5vh", .width = "80vw", .height = "8vh" }
}

Main menu() {
    core.styleatt { .left = "35vw", .top = "30vh", .width = "30vw", .height = "40vh" }

    Button btn_jogar() {
        core.htmlatt { .text = "Jogar" }
        core.styleatt { .left = "35vw", .top = "30vh", .width = "30vw", .height = "8vh" }
        core.scriptatt { .onclick = "screen:2" }
    }
    Button btn_fechar() {
        core.htmlatt { .text = "Fechar" }
        core.styleatt { .left = "35vw", .top = "42vh", .width = "30vw", .height = "8vh", .background = "#dc2626" }
        core.scriptatt { .onclick = "window:close" }
    }
}
