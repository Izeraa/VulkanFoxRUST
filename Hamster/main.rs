//! Entrada do executável Squirrel. A lógica da engine continua na biblioteca Hamster.

fn main() {
    if let Err(error) = hamster_engine::hamster_window::run(
        "Squirrel",
        "vulkanfox.squirrel",
        1280,
        720,
        [0.06, 0.08, 0.12, 1.0],
    ) {
        eprintln!("[squirrel] falha ao iniciar Hamster: {error}");
        std::process::exit(1);
    }
}
