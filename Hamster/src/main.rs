//! Squirrel UI — o executável da Hamster.
//! Abre a janela Wayland e mostra o que está em Libraries/FrontEnd, ao lado do executável.
//! Pode ser executado de qualquer pasta: os caminhos vêm da pasta do executável.

use hamster_engine::hamster_window;

fn main() {
    if let Err(erro) = hamster_window::run("Squirrel UI", "squirrel", 1280, 720, [0.02, 0.03, 0.05, 1.0]) {
        eprintln!("[Hamster] erro: {erro}");
        std::process::exit(1);
    }
}
