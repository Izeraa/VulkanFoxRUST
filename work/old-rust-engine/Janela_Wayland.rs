use std::env;
use std::path::Path;
use std::process::ExitCode;
use wayland_engine_violin::{default_spec, open_from_vulkan_txt, open_spec, preflight};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    // 1) Existe um compositor Wayland?
    match preflight() {
        Ok(socket) => println!("compositor Wayland encontrado: {}", socket.display()),
        Err(erro) => {
            eprintln!("Erro: {erro}");
            return ExitCode::FAILURE;
        }
    }

    // 2) Abre a janela
    let resultado = match args.first() {
        // `./janela vulkan.txt`: o primeiro argumento é um arquivo existente
        Some(primeiro) if Path::new(primeiro).is_file() => {
            println!("abrindo a janela descrita em {primeiro}...");
            open_from_vulkan_txt(primeiro)
        }
        // `./janela [título] [largura] [altura]`
        _ => {
            let mut spec = default_spec();
            if let Some(titulo) = args.first() {
                spec.title = titulo.clone();
            }
            if let Some(largura) = args.get(1).and_then(|texto| texto.parse::<u32>().ok()) {
                spec.width = largura;
            }
            if let Some(altura) = args.get(2).and_then(|texto| texto.parse::<u32>().ok()) {
                spec.height = altura;
            }

            println!("abrindo a janela \"{}\" ({}x{})...", spec.title, spec.width, spec.height);
            open_spec(&spec)
        }
    };

    match resultado {
        Ok(()) => {
            println!("janela fechada.");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            eprintln!("Erro: {erro}");
            ExitCode::FAILURE
        }
    }
}
