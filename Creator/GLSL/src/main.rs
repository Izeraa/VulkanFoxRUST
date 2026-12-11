//! 🚀 Binário principal do WolfStormGLSL
//!
//! Dois modos:
//!   • sem argumentos : compila todos os pre-sets e salva em output/presets/
//!   • com argumentos : compila UM arquivo GLSL para SPIR-V
//!         wolfstorm_glsl <entrada.vert|entrada.frag|entrada.comp> <saida.spv>
//!     O estágio vem da extensão (também vale "nome.vert.glsl").
//!     Usado pelos shaders 3D do Hamster (mesh3d.vert, unlit.frag, ...).

use wolfstorm_glsl::{ShaderKind, WolfStormGLSL};
use std::path::{Path, PathBuf};

/// Deduz o estágio pelo nome do arquivo: .vert / .frag / .comp (com ou sem .glsl).
fn kind_from_name(path: &Path) -> Option<ShaderKind> {
    let name = path.file_name()?.to_str()?;
    let name = name.strip_suffix(".glsl").unwrap_or(name);
    if name.ends_with(".vert") {
        Some(ShaderKind::Vertex)
    } else if name.ends_with(".frag") {
        Some(ShaderKind::Fragment)
    } else if name.ends_with(".comp") {
        Some(ShaderKind::Compute)
    } else {
        None
    }
}

/// Compila um arquivo GLSL → SPIR-V (valida antes de gravar). Erros viram String.
fn compile_file(input: &Path, output: &Path) -> Result<usize, String> {
    let kind = kind_from_name(input).ok_or_else(|| {
        format!("não sei o estágio de '{}': use a extensão .vert, .frag ou .comp", input.display())
    })?;
    let source = std::fs::read_to_string(input)
        .map_err(|e| format!("não foi possível ler '{}': {}", input.display(), e))?;

    let mut glsl = WolfStormGLSL::new();
    let spirv = glsl.compile(&source, kind).map_err(|e| format!("{}: {}", input.display(), e))?;
    WolfStormGLSL::validate_spirv(&spirv).map_err(|e| format!("{}: {}", input.display(), e))?;
    glsl.save_spirv(&spirv, output)
        .map_err(|e| format!("não foi possível gravar '{}': {}", output.display(), e))?;
    Ok(spirv.len())
}

/// Modo arquivo. Retorna o código de saída do processo.
fn run_file_mode(args: &[String]) -> i32 {
    if args.len() != 2 || args[0] == "--help" || args[0] == "-h" {
        eprintln!("uso: wolfstorm_glsl <entrada.vert|.frag|.comp> <saida.spv>");
        eprintln!("     (sem argumentos: compila todos os pre-sets)");
        return if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") { 0 } else { 2 };
    }
    match compile_file(Path::new(&args[0]), Path::new(&args[1])) {
        Ok(words) => {
            println!("✅ {} → {} ({} palavras SPIR-V)", args[0], args[1], words);
            0
        }
        Err(e) => {
            eprintln!("❌ {}", e);
            1
        }
    }
}

fn main() {
    // Modo arquivo: um shader por vez, para os shaders 3D soltos.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        std::process::exit(run_file_mode(&args));
    }

    println!("\n🎨 ═══ WolfStormGLSL — Compilador de Shaders ═══\n");

    let mut glsl = WolfStormGLSL::new();

    // Diretório de saída (dentro do próprio crate)
    let output_dir = PathBuf::from("output/presets");
    glsl.set_output_dir(&output_dir);

    println!("📂 Diretório de saída: {}\n", output_dir.display());

    // Lista os pre-sets disponíveis
    let presets = glsl.list_presets();
    println!("🎯 Pre-sets disponíveis: {}", presets.len());
    for preset in &presets {
        println!("   • {}", preset.as_str());
    }
    println!();

    // Compila todos os pre-sets
    println!("⚙️  Compilando pre-sets GLSL → SPIR-V...\n");
    match glsl.compile_all_presets() {
        Ok(_) => {
            println!("\n✅ Todos os pre-sets compilados com sucesso!");
            println!("📁 Arquivos .spv em: {}\n", output_dir.display());
        }
        Err(e) => {
            eprintln!("\n❌ Erro ao compilar pre-sets: {}", e);
            std::process::exit(1);
        }
    }

    // Teste rápido: compila um shader simples para validar o pipeline
    println!("🧪 Teste rápido — compilando shader de exemplo...\n");
    let test_src = r#"
        #version 450
        layout(location = 0) in vec2 in_pos;
        void main() { gl_Position = vec4(in_pos, 0.0, 1.0); }
    "#;

    match glsl.compile(test_src, wolfstorm_glsl::ShaderKind::Vertex) {
        Ok(spirv) => {
            println!("✅ Shader de teste compilado: {} palavras SPIR-V", spirv.len());
            // [VALIDADOR] bloco opcional: apague-o para rodar sem validação
            if let Err(e) = WolfStormGLSL::validate_spirv(&spirv) {
                eprintln!("⚠️  Validação SPIR-V falhou: {}", e);
            } else {
                println!("✅ SPIR-V validado com sucesso!");
            }
        }
        Err(e) => {
            eprintln!("⚠️  Falha no teste (não crítico): {}", e);
        }
    }

    println!("\n🦊 WolfStormGLSL finalizado!\n");
}
