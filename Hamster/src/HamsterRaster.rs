//! Rasterização 2D de fallback para a swapchain Vulkan.
//!
//! Converte os vértices de `HamsterRender` e os rótulos ASCII para RGBA em CPU. O upload e a
//! apresentação continuam sendo feitos pela GPU/Vulkan. Este caminho deixa a interface visível
//! enquanto o pipeline gráfico com buffers e atlas de fonte é conectado.

use super::hamster_layers::LayerState;
use super::hamster_render::SceneView;
use super::hamster_types::{Element, GeneratedRole, Tag, UiState};

/// Imagem RGBA já renderizada (pela GPU, no caso do 3D) para compor na UI.
#[derive(Debug, Clone, Default)]
pub struct ImagemRgba {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub pixels: Vec<u8>,
}

pub fn render_rgba(
    elements: &[Element],
    ui: &UiState,
    layers: &LayerState,
    width: u32,
    height: u32,
    clear: [f32; 4],
) -> Vec<u8> {
    render_rgba_com_imagens(elements, ui, layers, width, height, clear, &[])
}

/// Igual a `render_rgba`, mas compõe imagens externas (3D na GPU) no lugar
/// dos elementos indicados. O índice é a posição em `elements`.
pub fn render_rgba_com_imagens(
    elements: &[Element],
    ui: &UiState,
    layers: &LayerState,
    width: u32,
    height: u32,
    clear: [f32; 4],
    imagens: &[(usize, ImagemRgba)],
) -> Vec<u8> {
    let Some(len) = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
    else {
        return Vec::new();
    };
    let mut pixels = vec![0u8; len];
    let clear = color_bytes(clear);
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.copy_from_slice(&clear);
    }

    let mut pular = vec![false; elements.len()];
    for (i, _) in imagens {
        if *i < pular.len() {
            pular[*i] = true;
        }
    }
    let scene = SceneView { elements, ui: Some(ui), layers: Some(layers), active_3d: false };
    let batch = scene.rect_vertices_exceto(200_000, &pular);
    for tri in batch.data.chunks_exact(24) {
        draw_triangle(&mut pixels, width, height, tri);
    }

    // Imagens 3D entram depois do fundo do viewport e antes do texto, para
    // que HUDs desenhados por cima continuem legíveis.
    let mut ordem_img: Vec<usize> = (0..imagens.len()).collect();
    ordem_img.sort_by_key(|&k| {
        let i = imagens[k].0;
        elements.get(i).map(|e| e.sort_key).unwrap_or(0)
    });
    for k in ordem_img {
        blit_imagem(&mut pixels, width, height, &imagens[k].1);
    }

    let mut ordem: Vec<usize> = (0..elements.len()).collect();
    ordem.sort_by_key(|&i| elements[i].sort_key);
    for i in ordem {
        if !scene.element_visible(i) {
            continue;
        }
        let element = &elements[i];
        let panel_toggle = element.tag == Tag::WindowControl && matches!(element.generated_role, GeneratedRole::ToggleBlockLeft | GeneratedRole::ToggleBlockRight | GeneratedRole::ToggleBlockTop | GeneratedRole::WindowMobileMode | GeneratedRole::WindowDesktopMode);
        if !panel_toggle && !matches!(element.tag, Tag::Button | Tag::DropdownButton | Tag::Text | Tag::Head | Tag::Foot | Tag::Message) {
            continue;
        }
        if !element.label.is_empty() {
            draw_label(&mut pixels, width, height, element);
        }
    }
    pixels
}

/// Copia uma imagem RGBA para o buffer da UI, recortando nas bordas da tela.
fn blit_imagem(dst: &mut [u8], dw: u32, dh: u32, img: &ImagemRgba) {
    if img.w == 0 || img.h == 0 || img.pixels.len() < img.w as usize * img.h as usize * 4 {
        return;
    }
    for row in 0..img.h {
        let dy = img.y + row as i32;
        if dy < 0 || dy >= dh as i32 {
            continue;
        }
        for col in 0..img.w {
            let dx = img.x + col as i32;
            if dx < 0 || dx >= dw as i32 {
                continue;
            }
            let src = ((row as usize * img.w as usize) + col as usize) * 4;
            let out = ((dy as usize * dw as usize) + dx as usize) * 4;
            dst[out..out + 4].copy_from_slice(&img.pixels[src..src + 4]);
        }
    }
}

fn color_bytes(color: [f32; 4]) -> [u8; 4] {
    color.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn draw_triangle(pixels: &mut [u8], width: u32, height: u32, v: &[f32]) {
    let (x0, y0) = (v[0], v[1]);
    let (x1, y1) = (v[8], v[9]);
    let (x2, y2) = (v[16], v[17]);
    let edge = |ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32| {
        (x - ax) * (by - ay) - (y - ay) * (bx - ax)
    };
    let area = edge(x0, y0, x1, y1, x2, y2);
    if area.abs() < f32::EPSILON { return; }
    let min_x = x0.min(x1).min(x2).floor().max(0.0) as u32;
    let max_x = x0.max(x1).max(x2).ceil().min(width as f32) as u32;
    let min_y = y0.min(y1).min(y2).floor().max(0.0) as u32;
    let max_y = y0.max(y1).max(y2).ceil().min(height as f32) as u32;
    for y in min_y..max_y {
        for x in min_x..max_x {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let a = edge(x1, y1, x2, y2, px, py) / area;
            let b = edge(x2, y2, x0, y0, px, py) / area;
            let c = 1.0 - a - b;
            if a < -0.0001 || b < -0.0001 || c < -0.0001 { continue; }
            let color = [
                a * v[4] + b * v[12] + c * v[20],
                a * v[5] + b * v[13] + c * v[21],
                a * v[6] + b * v[14] + c * v[22],
                a * v[7] + b * v[15] + c * v[23],
            ];
            blend_pixel(pixels, width, x, y, color_bytes(color));
        }
    }
}

fn blend_pixel(pixels: &mut [u8], width: u32, x: u32, y: u32, src: [u8; 4]) {
    let offset = ((y as usize * width as usize) + x as usize) * 4;
    let alpha = src[3] as f32 / 255.0;
    let inv = 1.0 - alpha;
    for channel in 0..3 {
        pixels[offset + channel] = (src[channel] as f32 * alpha
            + pixels[offset + channel] as f32 * inv).round() as u8;
    }
    pixels[offset + 3] = 255;
}

fn glyph(ch: char) -> Option<[u8; 7]> {
    Some(match ch.to_ascii_uppercase() {
        'A' => [14,17,17,31,17,17,17], 'B' => [30,17,17,30,17,17,30],
        'C' => [14,17,16,16,16,17,14], 'D' => [30,17,17,17,17,17,30],
        'E' => [31,16,16,30,16,16,31], 'F' => [31,16,16,30,16,16,16],
        'G' => [14,17,16,23,17,17,15], 'H' => [17,17,17,31,17,17,17],
        'I' => [14,4,4,4,4,4,14], 'J' => [7,2,2,2,18,18,12],
        'K' => [17,18,20,24,20,18,17], 'L' => [16,16,16,16,16,16,31],
        'M' => [17,27,21,21,17,17,17], 'N' => [17,25,21,19,17,17,17],
        'O' => [14,17,17,17,17,17,14], 'P' => [30,17,17,30,16,16,16],
        'Q' => [14,17,17,17,21,18,13], 'R' => [30,17,17,30,20,18,17],
        'S' => [15,16,16,14,1,1,30], 'T' => [31,4,4,4,4,4,4],
        'U' => [17,17,17,17,17,17,14], 'V' => [17,17,17,17,17,10,4],
        'W' => [17,17,17,21,21,21,10], 'X' => [17,17,10,4,10,17,17],
        'Y' => [17,17,10,4,4,4,4], 'Z' => [31,1,2,4,8,16,31],
        '0' => [14,17,19,21,25,17,14], '1' => [4,12,4,4,4,4,14],
        '2' => [14,17,1,2,4,8,31], '3' => [30,1,1,14,1,1,30],
        '4' => [2,6,10,18,31,2,2], '5' => [31,16,16,30,1,1,30],
        '6' => [14,16,16,30,17,17,14], '7' => [31,1,2,4,8,8,8],
        '8' => [14,17,17,14,17,17,14], '9' => [14,17,17,15,1,1,14],
        '+' => [0,4,4,31,4,4,0], '-' | '−' => [0,0,0,31,0,0,0],
        '=' => [0,31,0,31,0,0,0], '.' => [0,0,0,0,0,12,12],
        ':' => [0,12,12,0,12,12,0], '/' => [1,2,2,4,8,8,16],
        '📱' => [14,17,17,17,17,17,14], '💻' => [31,17,17,17,31,0,31],
        '📥' => [4,4,14,4,4,21,31],
        '📤' => [31,21,31,4,4,14,4],
        '↕' => [4,14,21,4,21,14,4],
        ' ' => [0; 7], _ => return None,
    })
}

fn draw_label(pixels: &mut [u8], width: u32, height: u32, e: &Element) {
    let scale = ((e.font_size / 7.0).round() as i32).clamp(1, 6);
    let chars: Vec<_> = e.label.chars().filter(|c| glyph(*c).is_some()).collect();
    if chars.is_empty() { return; }
    let advance = 6 * scale;
    let text_w = (chars.len() as i32 * advance - scale).max(0);
    let start_x = if e.text_align == "left" { e.x as i32 + 4 * scale } else { e.x as i32 + ((e.w as i32 - text_w) / 2) };
    let start_y = e.y as i32 + ((e.h as i32 - 7 * scale) / 2);
    let color = color_bytes(e.fg);
    for (index, ch) in chars.into_iter().enumerate() {
        let Some(rows) = glyph(ch) else { continue; };
        let gx = start_x + index as i32 * advance;
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) == 0 { continue; }
                for sy in 0..scale {
                    for sx in 0..scale {
                        let x = gx + col * scale + sx;
                        let y = start_y + row as i32 * scale + sy;
                        if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 {
                            blend_pixel(pixels, width, x as u32, y as u32, color);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::hamster_layers::{LayerMode, LayerState};
    use crate::hamster_types::{Tag, UiState};

    fn ui() -> UiState {
        UiState {
            active_layer_min: 151,
            active_layer_max: 200,
            layout_width: 100,
            layout_height: 100,
            ..UiState::default()
        }
    }

    #[test]
    fn imagem_externa_substitui_o_viewport() {
        let mut e = Element::default();
        e.tag = Tag::Body3d;
        e.layer = 153;
        e.x = 10.0;
        e.y = 10.0;
        e.w = 20.0;
        e.h = 20.0;
        e.bg = [1.0, 0.0, 0.0, 1.0];
        let elementos = [e];
        let camadas = LayerState::new(LayerMode::TwoD);
        let imagem = ImagemRgba {
            x: 10,
            y: 10,
            w: 20,
            h: 20,
            pixels: [0u8, 255, 0, 255].repeat(20 * 20),
        };
        let px = render_rgba_com_imagens(
            &elementos,
            &ui(),
            &camadas,
            100,
            100,
            [0.0, 0.0, 0.0, 1.0],
            &[(0, imagem)],
        );
        let dentro = (10 * 100 + 10) * 4;
        assert_eq!(&px[dentro..dentro + 4], &[0, 255, 0, 255]);
        let fora = 0;
        assert_eq!(&px[fora..fora + 4], &[0, 0, 0, 255]);
    }

    #[test]
    fn imagem_fora_da_tela_e_recortada_sem_panico() {
        let elementos: [Element; 0] = [];
        let camadas = LayerState::new(LayerMode::TwoD);
        let imagem = ImagemRgba {
            x: -5,
            y: -5,
            w: 10,
            h: 10,
            pixels: [255u8, 255, 255, 255].repeat(100),
        };
        let px = render_rgba_com_imagens(
            &elementos,
            &ui(),
            &camadas,
            100,
            100,
            [0.0, 0.0, 0.0, 1.0],
            &[(0, imagem)],
        );
        assert_eq!(&px[0..4], &[255, 255, 255, 255]);
    }
}
