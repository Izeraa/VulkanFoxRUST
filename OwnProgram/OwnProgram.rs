//! OwnProgram: visualizador 3D separado do VulkanFox.
//!
//! Ele cria os presets do EagleHeart a partir de um ângulo: lê um
//! modelo (OBJ, que o Blender exporta), gira a câmera para o ângulo
//! do preset e registra o resultado em SVG em camadas nomeadas —
//! cada grupo do modelo vira uma layer `<g id="...">` no SVG.
//!
//! A animação não nasce aqui: ela pode vir do Blender, quadro a
//! quadro, e passar por este programa para registrar os SVG de cada
//! quadro. No futuro o OwnProgram entra no editor (3DMAX); por
//! enquanto é uma peça separada que funciona sozinha.
//!
//! Uso:
//!   rustc --edition=2021 OwnProgram/OwnProgram.rs -o ownprogram
//!   ./ownprogram modelo.obj saida.svg [yaw pitch]
//!   ./ownprogram --frames quadro1.obj quadro2.obj ... --out pasta [yaw pitch]

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// ═══════════════════════════════════════════════════════════════════
// Modelo: vértices e faces agrupadas por layer (grupo do OBJ)
// ═══════════════════════════════════════════════════════════════════

#[derive(Default)]
struct Model {
    vertices: Vec<[f64; 3]>,
    /// layer -> faces (índices de vértices, base 0)
    layers: BTreeMap<String, Vec<Vec<usize>>>,
}

fn parse_obj(text: &str) -> Model {
    let mut model = Model::default();
    let mut current_layer = "body".to_string();
    for line in text.lines() {
        let line = line.trim();
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let coords: Vec<f64> = parts.filter_map(|p| p.parse().ok()).collect();
                if coords.len() >= 3 {
                    model.vertices.push([coords[0], coords[1], coords[2]]);
                }
            }
            Some("g") | Some("o") => {
                if let Some(name) = parts.next() {
                    current_layer = name.to_string();
                }
            }
            Some("f") => {
                let face: Vec<usize> = parts
                    .filter_map(|p| p.split('/').next()?.parse::<usize>().ok())
                    .map(|i| i - 1)
                    .collect();
                if face.len() >= 3 {
                    model.layers.entry(current_layer.clone()).or_default().push(face);
                }
            }
            _ => {}
        }
    }
    model
}

// ═══════════════════════════════════════════════════════════════════
// Câmera do preset: gira o modelo pelo ângulo e projeta na tela 2D
// ═══════════════════════════════════════════════════════════════════

fn rotate(vertex: [f64; 3], yaw_deg: f64, pitch_deg: f64) -> [f64; 3] {
    let (yaw, pitch) = (yaw_deg.to_radians(), pitch_deg.to_radians());
    let (x, y, z) = (vertex[0], vertex[1], vertex[2]);
    // yaw: gira em volta do eixo Y (olhar de frente, de lado, de costas)
    let (x, z) = (x * yaw.cos() + z * yaw.sin(), -x * yaw.sin() + z * yaw.cos());
    // pitch: gira em volta do eixo X (olhar de cima, de baixo)
    let (y, z) = (y * pitch.cos() - z * pitch.sin(), y * pitch.sin() + z * pitch.cos());
    [x, y, z]
}

/// Cor da face pela luz: normal virada para a luz = clara, de costas = escura.
fn shade(points: &[[f64; 3]]) -> String {
    if points.len() < 3 {
        return "#888888".to_string();
    }
    let (a, b, c) = (points[0], points[1], points[2]);
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let normal = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = (normal[0].powi(2) + normal[1].powi(2) + normal[2].powi(2)).sqrt();
    if length == 0.0 {
        return "#888888".to_string();
    }
    // Luz vindo de cima e da frente, como uma layer de iluminação.
    let light = [0.4, 0.7, 0.6];
    let light_length = (light[0] * light[0] + light[1] * light[1] + light[2] * light[2]).sqrt();
    let dot = (normal[0] * light[0] + normal[1] * light[1] + normal[2] * light[2])
        / (length * light_length);
    let level = ((dot * 0.5 + 0.5) * 200.0 + 40.0).clamp(40.0, 240.0) as u8;
    format!("#{level:02x}{level:02x}{level:02x}")
}

/// Registra o modelo como SVG em camadas, no ângulo do preset.
fn render_svg(model: &Model, yaw: f64, pitch: f64) -> String {
    let rotated: Vec<[f64; 3]> = model.vertices.iter().map(|v| rotate(*v, yaw, pitch)).collect();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for vertex in &rotated {
        min_x = min_x.min(vertex[0]);
        max_x = max_x.max(vertex[0]);
        min_y = min_y.min(vertex[1]);
        max_y = max_y.max(vertex[1]);
    }
    let size = 512.0;
    let scale = size / (max_x - min_x).max(max_y - min_y).max(0.001);
    let project = |vertex: [f64; 3]| {
        (
            (vertex[0] - min_x) * scale,
            size - (vertex[1] - min_y) * scale,
        )
    };

    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {size} {size}\">\n"
    );
    svg.push_str(&format!(
        "  <!-- OwnProgram preset: yaw={yaw} pitch={pitch} -->\n"
    ));
    for (layer, faces) in &model.layers {
        // Pintor: face de trás primeiro, face da frente por cima.
        let mut ordered: Vec<&Vec<usize>> = faces.iter().collect();
        ordered.sort_by(|a, b| {
            let depth = |face: &Vec<usize>| {
                face.iter().map(|i| rotated[*i][2]).sum::<f64>() / face.len() as f64
            };
            depth(a).partial_cmp(&depth(b)).unwrap_or(std::cmp::Ordering::Equal)
        });
        svg.push_str(&format!("  <g id=\"{layer}\">\n"));
        for face in ordered {
            let points_3d: Vec<[f64; 3]> = face.iter().map(|i| rotated[*i]).collect();
            let points: Vec<String> = points_3d
                .iter()
                .map(|v| {
                    let (x, y) = project(*v);
                    format!("{x:.1},{y:.1}")
                })
                .collect();
            svg.push_str(&format!(
                "    <polygon points=\"{}\" fill=\"{}\" stroke=\"#222\" stroke-width=\"1\"/>\n",
                points.join(" "),
                shade(&points_3d)
            ));
        }
        svg.push_str("  </g>\n");
    }
    svg.push_str("</svg>\n");
    svg
}

// ═══════════════════════════════════════════════════════════════════
// Programa: um modelo vira um preset; vários quadros viram animação
// ═══════════════════════════════════════════════════════════════════

fn load_model(path: &Path) -> Result<Model, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let model = parse_obj(&text);
    if model.vertices.is_empty() || model.layers.is_empty() {
        return Err(format!("{}: modelo sem vértices ou faces", path.display()));
    }
    Ok(model)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut yaw = 30.0;
    let mut pitch = 20.0;
    let mut numbers: Vec<f64> = Vec::new();
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut out_dir: Option<PathBuf> = None;
    let mut frames_mode = false;

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--frames" => frames_mode = true,
            "--out" => {
                index += 1;
                out_dir = args.get(index).map(PathBuf::from);
            }
            "--help" | "-h" => {
                println!("OwnProgram: visualizador 3D que registra presets SVG em camadas");
                println!("  ownprogram modelo.obj saida.svg [yaw pitch]");
                println!("  ownprogram --frames q1.obj q2.obj ... --out pasta [yaw pitch]");
                return ExitCode::SUCCESS;
            }
            other => {
                if let Ok(number) = other.parse::<f64>() {
                    numbers.push(number);
                } else {
                    paths.push(PathBuf::from(other));
                }
            }
        }
        index += 1;
    }
    if numbers.len() >= 2 {
        yaw = numbers[numbers.len() - 2];
        pitch = numbers[numbers.len() - 1];
    }

    if frames_mode {
        // Animação: cada quadro do Blender vira um SVG em camadas.
        let Some(dir) = out_dir else {
            eprintln!("--frames precisa de --out pasta");
            return ExitCode::FAILURE;
        };
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        for (frame, path) in paths.iter().enumerate() {
            match load_model(path) {
                Ok(model) => {
                    let target = dir.join(format!("frame_{frame:04}.svg"));
                    if let Err(e) = fs::write(&target, render_svg(&model, yaw, pitch)) {
                        eprintln!("{}: {e}", target.display());
                        return ExitCode::FAILURE;
                    }
                    println!("quadro {frame}: {} ({} layers)", target.display(), model.layers.len());
                }
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        return ExitCode::SUCCESS;
    }

    if paths.len() < 2 {
        eprintln!("uso: ownprogram modelo.obj saida.svg [yaw pitch]");
        return ExitCode::FAILURE;
    }
    match load_model(&paths[0]) {
        Ok(model) => {
            let svg = render_svg(&model, yaw, pitch);
            match fs::write(&paths[1], svg) {
                Ok(()) => {
                    println!(
                        "preset registrado: {} (yaw={yaw} pitch={pitch}, layers: {})",
                        paths[1].display(),
                        model.layers.keys().cloned().collect::<Vec<_>>().join(", ")
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{}: {e}", paths[1].display());
                    ExitCode::FAILURE
                }
            }
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
