//! Exemplo WolfStorm 2D: sidebar esquerda aberta pelo hamburger no modo celular.
//! Selecione este arquivo na opção 1 do Build.

#[path = "../WolfStormAttributes2D.rs"]
pub mod wolfstorm_attributes_2d;
#[path = "../WolfStormElements2D.rs"]
pub mod wolfstorm_elements_2d;
#[path = "../WolfStormTree2D.rs"]
pub mod wolfstorm_tree_2d;
#[path = "../WolfStormTranslate2D.rs"]
pub mod wolfstorm_translate_2d;
#[path = "../../Creator/DogRock/Presets/Vulkan/2D/mod.rs"]
pub mod dogrock_vulkan_2d;

pub mod elements {
    pub use crate::wolfstorm_elements_2d::*;
}
pub mod wolfstorm {
    pub use crate::wolfstorm_attributes_2d::*;
}

use std::{env, fs, path::PathBuf, process::ExitCode};
use wolfstorm_elements_2d::{Body, Button, Core, Element, Foot, Hamburger, Head, Sidebar, Text, Window};
use wolfstorm_tree_2d::Tree;

fn core(id: &str, text: &str, width: &str, height: &str, foreground: &str, background: &str) -> Core {
    let mut core = Core::default();
    core.id = id.to_owned();
    core.html.text = text.to_owned();
    core.style.width = width.to_owned();
    core.style.height = height.to_owned();
    core.style.color = foreground.to_owned();
    core.style.background_color = background.to_owned();
    core
}

fn exemplo() -> Tree {
    let mut head = Head::default();
    head.core = core("cabecalho", "MENU HAMBURGER WOLFSTORM", "100vw", "8vh", "#ffffff", "#202938");

    let mut hamburger = Hamburger::default();
    hamburger.core = core("hamburger_esquerdo", "", "7vw", "7vh", "#ffffff", "#3b82f6");
    hamburger.core.style.layout_block = "bloco_esquerdo".to_owned();
    hamburger.core.style.border_radius = "0.7vw".to_owned();

    let mut sidebar = Sidebar::default();
    sidebar.core = core("sidebar_esquerda", "", "24vw", "84vh", "#ffffff", "#202938");
    sidebar.core.style.layout_block = "bloco_esquerdo".to_owned();
    sidebar.core.style.padding = "1vw".to_owned();
    let mut menu_title = Text::default();
    menu_title.core = core("titulo_menu", "MENU", "20vw", "7vh", "#ffffff", "#334155");
    sidebar.children.push(Element::Text(menu_title));
    for (id, label) in [("menu_inicio", "INICIO"), ("menu_arquivos", "ARQUIVOS"), ("menu_ajuda", "AJUDA")] {
        let mut item = Button::default();
        item.core = core(id, label, "20vw", "7vh", "#ffffff", "#3b82f6");
        item.core.style.border_radius = "0.5vw".to_owned();
        sidebar.children.push(Element::Button(item));
    }

    let mut body = Body::default();
    body.core = core("corpo", "", "100vw", "84vh", "#f8fafc", "#0f172a");
    body.children.push(Element::Hamburger(hamburger));
    body.children.push(Element::Sidebar(sidebar));
    let mut instructions = Text::default();
    instructions.core = core(
        "instrucoes",
        "Use o botao celular na barra superior. Depois toque no hamburger para abrir ou fechar o painel esquerdo.",
        "68vw", "16vh", "#f8fafc", "#0f172a",
    );
    instructions.core.style.left = "28vw".to_owned();
    instructions.core.style.top = "24vh".to_owned();
    instructions.core.style.text_align = "left".to_owned();
    body.children.push(Element::Text(instructions));

    let mut foot = Foot::default();
    foot.core = core("rodape", "SIDEBAR ESQUERDA - MEDIDAS EM VW E VH", "100vw", "8vh", "#cbd5e1", "#202938");
    let mut window = Window::default();
    window.core = core("exemplo_hamburger", "Menu hamburger", "100vw", "100vh", "#ffffff", "#0f172a");
    window.children = vec![Element::Head(head), Element::Body(body), Element::Foot(foot)];
    Tree::montar(Element::Window(window))
}

fn frontend_wayland(tree: &Tree) -> String {
    let mut txt = String::from("# FrontEnd_Wayland.txt — Gerado pelo exemplo WolfStorm\n\n[EVENTS]\n");
    for id in &tree.order {
        let node = &tree.nodes[id.0];
        let script = &node.element.core().script;
        for (event, action) in [
            ("onclick", &script.onclick), ("ondblclick", &script.ondblclick),
            ("onpointerdown", &script.onpointerdown), ("onpointerup", &script.onpointerup),
            ("onpointermove", &script.onpointermove), ("onkeydown", &script.onkeydown),
            ("onkeyup", &script.onkeyup),
        ] {
            if !action.trim().is_empty() {
                txt.push_str(&format!("{}.{}={}\n", node.element.core().id, event, action.trim().replace(['\n', '\r'], " ")));
            }
        }
    }
    txt.push_str("\n[HANDLERS]\nwindow.onresize=resize_window()\nwindow.onclose=exit_app()\n");
    txt
}

fn main() -> ExitCode {
    let output = env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("WolfStorm/Output"));
    if let Err(error) = fs::create_dir_all(&output) {
        eprintln!("[WolfStorm] não consegui criar {}: {}", output.display(), error);
        return ExitCode::FAILURE;
    }
    let tree = exemplo();
    let vulkan = wolfstorm_translate_2d::traduzir(&tree, "FrontEnd_Vulkan.txt", dogrock_vulkan_2d::gerar);
    let wayland = frontend_wayland(&tree);
    for (name, content) in [("FrontEnd_Vulkan.txt", vulkan), ("FrontEnd_Wayland.txt", wayland)] {
        if let Err(error) = fs::write(output.join(name), content) {
            eprintln!("[WolfStorm] não consegui gravar {}: {}", name, error);
            return ExitCode::FAILURE;
        }
    }
    println!("[WolfStorm] exemplo hamburger gerou os frontends em {}", output.display());
    ExitCode::SUCCESS
}
