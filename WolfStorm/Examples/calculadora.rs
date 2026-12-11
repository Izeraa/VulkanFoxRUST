//! Exemplo executável da DSL WolfStorm atual: uma calculadora 2D simples.
//! Compilado pelo Build.rs sem abrir janela; gera FrontEnd_Vulkan.txt e FrontEnd_Wayland.txt.

#[path = "../WolfStormAttributes2D.rs"]
pub mod wolfstorm_attributes_2d;
#[path = "../WolfStormElements2D.rs"]
pub mod wolfstorm_elements_2d;
#[path = "../WolfStormTree2D.rs"]
pub mod wolfstorm_tree_2d;
#[path = "../WolfStormTranslate2D.rs"]
pub mod wolfstorm_translate_2d;

pub mod elements {
    pub use crate::wolfstorm_elements_2d::*;
}
pub mod wolfstorm {
    pub use crate::wolfstorm_attributes_2d::*;
}

#[path = "../../Creator/DogRock/Presets/Vulkan/2D/mod.rs"]
pub mod dogrock_vulkan_2d;

use std::{env, fs, path::PathBuf, process::ExitCode};
use wolfstorm_elements_2d::{Body, Button, Core, DivBox, Element, Foot, Head, Text, Window};
use wolfstorm_tree_2d::Tree;

fn core(id: &str, text: &str, width: &str, height: &str, color: &str, background: &str) -> Core {
    let mut core = Core::default();
    core.id = id.to_owned();
    core.html.text = text.to_owned();
    core.style.width = width.to_owned();
    core.style.height = height.to_owned();
    core.style.color = color.to_owned();
    core.style.background_color = background.to_owned();
    core
}

fn calculadora() -> Tree {
    let mut head = Head::default();
    head.core = core("cabecalho", "Calculadora WolfStorm", "100vw", "8vh", "#ffffff", "#202938");

    let mut display = Text::default();
    display.core = core("visor", "0", "90vw", "12vh", "#f8fafc", "#334155");

    let mut body = Body::default();
    body.core = core("corpo", "", "100vw", "84vh", "#f8fafc", "#0f172a");
    body.children.push(Element::Text(display));
    for (linha, teclas) in [
        [("btn_7", "7"), ("btn_8", "8"), ("btn_9", "9"), ("btn_mais", "+")],
        [("btn_4", "4"), ("btn_5", "5"), ("btn_6", "6"), ("btn_menos", "-")],
        [("btn_1", "1"), ("btn_2", "2"), ("btn_3", "3"), ("btn_igual", "=")],
    ].into_iter().enumerate() {
        let mut row = DivBox::default();
        row.core = core(&format!("linha_{}", linha + 1), "", "80vw", "9vh", "#ffffff", "#0f172a");
        row.core.style.flex_direction = "row".to_owned();
        row.core.style.gap = "1vw".to_owned();
        for (id, text) in teclas {
            let mut button = Button::default();
            button.core = core(id, text, "18vw", "8vh", "#ffffff", "#3b82f6");
            button.core.style.border_radius = "0.7vw".to_owned();
            button.core.script.onclick = format!("calculadora.clique('{}')", text);
            row.children.push(Element::Button(button));
        }
        body.children.push(Element::DivBox(row));
    }

    let mut foot = Foot::default();
    foot.core = core("rodape", "Exemplo 2D - medidas em vw e vh", "100vw", "8vh", "#cbd5e1", "#202938");

    let mut window = Window::default();
    window.core = core("calculadora", "Calculadora", "100vw", "100vh", "#ffffff", "#0f172a");
    window.children = vec![Element::Head(head), Element::Body(body), Element::Foot(foot)];
    Tree::montar(Element::Window(window))
}

fn frontend_wayland(tree: &Tree) -> String {
    let mut txt = String::from("# FrontEnd_Wayland.txt — Gerado pelo exemplo WolfStorm\n\n[EVENTS]\n");
    for id in &tree.order {
        let node = &tree.nodes[id.0];
        let script = &node.element.core().script;
        for (event, action) in [
            ("onclick", &script.onclick),
            ("ondblclick", &script.ondblclick),
            ("onpointerdown", &script.onpointerdown),
            ("onpointerup", &script.onpointerup),
            ("onpointermove", &script.onpointermove),
            ("onkeydown", &script.onkeydown),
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

    let tree = calculadora();
    let vulkan = wolfstorm_translate_2d::traduzir(&tree, "FrontEnd_Vulkan.txt", dogrock_vulkan_2d::gerar);
    let wayland = frontend_wayland(&tree);
    for (name, content) in [("FrontEnd_Vulkan.txt", vulkan), ("FrontEnd_Wayland.txt", wayland)] {
        if let Err(error) = fs::write(output.join(name), content) {
            eprintln!("[WolfStorm] não consegui gravar {}: {}", name, error);
            return ExitCode::FAILURE;
        }
    }
    println!("[WolfStorm] gerados FrontEnd_Vulkan.txt e FrontEnd_Wayland.txt em {}", output.display());
    ExitCode::SUCCESS
}
