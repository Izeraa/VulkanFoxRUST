//! Exemplo 3D mínimo: um viewport que carrega um modelo glTF/GLB.
//!
//! O modelo é exportado do Blender em glTF 2.0 (.gltf ou .glb) e colocado em
//! Libraries/data/models/. O Build copia essa pasta para junto do executável.
//! Para FBX use `cena3d_fbx.rs`; para `.blend` o runtime chama o Blender
//! headless e converte em GLB antes de importar.
//! Compilado pelo Build.rs sem abrir janela; gera os dois FrontEnd.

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
use wolfstorm_elements_2d::{Body, Core, Element, Foot, Head, Text, Viewport, Window};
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

fn cena3d() -> Tree {
    let mut head = Head::default();
    head.core = core("cabecalho", "VulkanFox 3D — glTF", "100vw", "8vh", "#ffffff", "#202938");

    let mut viewport = Viewport::default();
    viewport.core = core("cena", "", "100vw", "84vh", "#ffffff", "#0b1220");
    // Caminho relativo à raiz do programa (Output/2D). O formato vazio é
    // deduzido pela extensão (.gltf → gltf2, .glb → glb).
    viewport.core.html.src = "Libraries/data/models/coluna_animada.gltf".to_owned();
    viewport.core.style.border_radius = "0.6vw".to_owned();

    let mut hint = Text::default();
    hint.core = core(
        "dica",
        "Blender > Export > glTF 2.0 (.glb) > Libraries/data/models/",
        "96vw",
        "4vh",
        "#94a3b8",
        "#0b1220",
    );

    let mut body = Body::default();
    body.core = core("corpo", "", "100vw", "84vh", "#ffffff", "#0b1220");
    body.children.push(Element::Viewport(viewport));
    body.children.push(Element::Text(hint));

    let mut foot = Foot::default();
    foot.core = core("rodape", "Textura + skinning + animação; arraste para orbitar, role para zoom", "100vw", "8vh", "#cbd5e1", "#202938");

    let mut window = Window::default();
    window.core = core("cena3d", "VulkanFox 3D", "100vw", "100vh", "#ffffff", "#0b1220");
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

    let tree = cena3d();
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
