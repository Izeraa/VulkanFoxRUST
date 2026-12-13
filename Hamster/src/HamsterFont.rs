//! Hamster — fonte TTF e atlas de glifos. Portado de Hamster_Font.h.
//!
//! O que este módulo faz (a parte que NÃO é Vulkan):
//! - rasteriza os glifos ASCII (32..=126) num atlas de 512x512, 1 byte por pixel (R8);
//! - guarda a tabela de glifos (UV, deslocamento, avanço) e as métricas da fonte;
//! - mede texto e entrega a altura de linha; salva o atlas em PGM para depuração.
//!
//! O que ficou de fora, de propósito: criar VkImage, VkImageView, VkSampler e o descriptor
//! (o módulo Vulkan copia `atlas_bitmap` para a GPU como R8_UNORM, `atlas_w` x `atlas_h`).
//!
//! Quem desenha o contorno do TTF é um `FontRasterizer`. No C era o stb_truetype; aqui ele
//! pode ser o stb_truetype via FFI (Libraries/EternalLibraries/stb_truetype.h) ou uma crate
//! de fontes (`fontdue`, `ab_glyph`). O resto do módulo não depende de qual for.
//!
//! Só ASCII por enquanto (como no C): outros caracteres não têm glifo e são ignorados
//! ao medir e ao desenhar.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use super::hamster_render::{FontMetrics, Glyph};

pub const ATLAS_W: usize = 512;
pub const ATLAS_H: usize = 512;
/// Primeiro e último caractere do atlas
pub const FIRST_CHAR: u32 = 32;
pub const LAST_CHAR: u32 = 126;
pub const GLYPH_COUNT: usize = (LAST_CHAR - FIRST_CHAR + 1) as usize; // 95

// ============================================================================
// < Rasterizador (stb_truetype ou uma crate) >
// ============================================================================

/// O que o atlas precisa de um rasterizador de TTF. Mesmas operações do stb_truetype.
pub trait FontRasterizer {
    /// stbtt_ScaleForPixelHeight
    fn scale_for_pixel_height(&self, size_px: f32) -> f32;
    /// stbtt_GetFontVMetrics: (ascent, descent, line_gap) em unidades da fonte
    fn v_metrics(&self) -> (i32, i32, i32);
    /// stbtt_GetCodepointBitmapBox: (x0, y0, x1, y1) em pixels, relativo à linha de base
    fn bitmap_box(&self, codepoint: u32, scale: f32) -> (i32, i32, i32, i32);
    /// stbtt_MakeCodepointBitmap: desenha o glifo em `dst` (w x h, com `stride` bytes por linha)
    fn render_bitmap(&self, codepoint: u32, scale: f32, w: usize, h: usize, dst: &mut [u8], stride: usize);
    /// stbtt_GetCodepointHMetrics: (avanço, lsb) em unidades da fonte
    fn h_metrics(&self, codepoint: u32) -> (i32, i32);
}

// ============================================================================
// < Erros >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    /// size_px <= 0
    InvalidSize,
    /// Não abriu/leu o arquivo
    Io(String),
    /// O rasterizador não conseguiu iniciar a fonte
    Init(String),
    /// O atlas encheu antes de acabar; guarda o caractere
    AtlasFull(u32),
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FontError::InvalidSize => write!(f, "tamanho de fonte inválido"),
            FontError::Io(m) => write!(f, "{}", m),
            FontError::Init(m) => write!(f, "InitFont falhou: {}", m),
            FontError::AtlasFull(c) => write!(f, "atlas cheio (c={})", c),
        }
    }
}

impl std::error::Error for FontError {}

// ============================================================================
// < Fonte >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    /// R8: 1 byte por pixel, atlas_w x atlas_h, linhas de cima para baixo
    pub atlas_bitmap: Vec<u8>,
    pub atlas_w: usize,
    pub atlas_h: usize,
    /// Glifos 32..=126 (o índice é o caractere - 32)
    pub glyphs: Vec<Glyph>,
    pub size_px: f32,
    pub ascent: f32,
    pub descent: f32,
    pub line_gap: f32,
}

impl Font {
    /// Lê o TTF do disco e monta a fonte. `criar` transforma os bytes num rasterizador
    /// (ex.: o stb_truetype); se devolver Err, o erro vira `FontError::Init`.
    pub fn from_file<F>(caminho: &Path, size_px: f32, criar: F) -> Result<Font, FontError>
    where
        F: FnOnce(Vec<u8>) -> Result<Box<dyn FontRasterizer>, String>,
    {
        if !(size_px > 0.0) {
            return Err(FontError::InvalidSize);
        }
        let bytes = fs::read(caminho)
            .map_err(|e| FontError::Io(format!("não consegui abrir '{}': {}", caminho.display(), e)))?;
        if bytes.is_empty() {
            return Err(FontError::Io(format!("'{}' está vazio", caminho.display())));
        }
        let rasterizador = criar(bytes).map_err(FontError::Init)?;
        Font::build(rasterizador.as_ref(), size_px)
    }

    /// Rasteriza os glifos ASCII no atlas (mesmo empacotamento do C: linhas, 1 px de folga)
    pub fn build(r: &dyn FontRasterizer, size_px: f32) -> Result<Font, FontError> {
        if !(size_px > 0.0) {
            return Err(FontError::InvalidSize);
        }
        let scale = r.scale_for_pixel_height(size_px);
        let (ascent, descent, line_gap) = r.v_metrics();

        let mut bitmap = vec![0u8; ATLAS_W * ATLAS_H];
        let mut glyphs = Vec::with_capacity(GLYPH_COUNT);
        let (mut pen_x, mut pen_y, mut row_h) = (1usize, 1usize, 0usize);
        let padding = 1usize;

        for c in FIRST_CHAR..=LAST_CHAR {
            let (gx0, gy0, gx1, gy1) = r.bitmap_box(c, scale);
            let gw = (gx1 - gx0).max(0) as usize;
            let gh = (gy1 - gy0).max(0) as usize;

            if pen_x + gw + padding >= ATLAS_W {
                pen_x = 1;
                pen_y += row_h + padding;
                row_h = 0;
            }
            if pen_y + gh + padding >= ATLAS_H {
                return Err(FontError::AtlasFull(c));
            }
            if gw > 0 && gh > 0 {
                let inicio = pen_y * ATLAS_W + pen_x;
                r.render_bitmap(c, scale, gw, gh, &mut bitmap[inicio..], ATLAS_W);
            }
            let (avanco, _lsb) = r.h_metrics(c);
            glyphs.push(Glyph {
                u0: pen_x as f32 / ATLAS_W as f32,
                v0: pen_y as f32 / ATLAS_H as f32,
                u1: (pen_x + gw) as f32 / ATLAS_W as f32,
                v1: (pen_y + gh) as f32 / ATLAS_H as f32,
                xoff: gx0 as f32,
                yoff: gy0 as f32,
                advance: avanco as f32 * scale,
                w: gw as f32,
                h: gh as f32,
            });
            pen_x += gw + padding;
            row_h = row_h.max(gh);
        }

        Ok(Font {
            atlas_bitmap: bitmap,
            atlas_w: ATLAS_W,
            atlas_h: ATLAS_H,
            glyphs,
            size_px,
            ascent: ascent as f32 * scale,
            descent: descent as f32 * scale,
            line_gap: line_gap as f32 * scale,
        })
    }

    /// Glifo de um caractere ASCII (32..=126); None para qualquer outro
    pub fn glyph_ref(&self, c: char) -> Option<&Glyph> {
        let codigo = c as u32;
        if !(FIRST_CHAR..=LAST_CHAR).contains(&codigo) {
            return None;
        }
        self.glyphs.get((codigo - FIRST_CHAR) as usize)
    }

    /// Altura de uma linha: ascent - descent + line_gap (descent é negativo)
    pub fn line_height(&self) -> f32 {
        self.ascent - self.descent + self.line_gap
    }

    /// Salva o atlas como PGM (P5) para depuração
    pub fn dump_atlas(&self, caminho: &Path) -> io::Result<()> {
        let mut saida = format!("P5\n{} {}\n255\n", self.atlas_w, self.atlas_h).into_bytes();
        saida.extend_from_slice(&self.atlas_bitmap);
        fs::write(caminho, saida)
    }
}

/// O render usa a fonte por este trait. `measure` soma o avanço dos caracteres com glifo.
impl FontMetrics for Font {
    fn glyph(&self, ch: char) -> Option<Glyph> {
        self.glyph_ref(ch).copied()
    }
    fn size_px(&self) -> f32 {
        self.size_px
    }
    fn ascent(&self) -> f32 {
        self.ascent
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Fonte falsa: unidades = 1/100 de em, letras com caixa 6x8, espaço sem caixa
    struct FonteFalsa {
        glifo_gigante: bool,
    }

    impl FontRasterizer for FonteFalsa {
        fn scale_for_pixel_height(&self, size_px: f32) -> f32 {
            size_px / 100.0
        }
        fn v_metrics(&self) -> (i32, i32, i32) {
            (80, -20, 10)
        }
        fn bitmap_box(&self, codepoint: u32, _scale: f32) -> (i32, i32, i32, i32) {
            if self.glifo_gigante {
                (0, -300, 300, 0)
            } else if codepoint == 32 {
                (0, 0, 0, 0)
            } else {
                (1, -8, 7, 0)
            }
        }
        fn render_bitmap(&self, codepoint: u32, _s: f32, w: usize, h: usize, dst: &mut [u8], stride: usize) {
            for y in 0..h {
                for x in 0..w {
                    dst[y * stride + x] = codepoint as u8;
                }
            }
        }
        fn h_metrics(&self, _codepoint: u32) -> (i32, i32) {
            (50, 5)
        }
    }

    fn fonte() -> Font {
        Font::build(&FonteFalsa { glifo_gigante: false }, 16.0).unwrap()
    }

    #[test]
    fn metricas_vem_da_escala() {
        let f = fonte();
        let quase = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(quase(f.ascent, 12.8) && quase(f.descent, -3.2) && quase(f.line_gap, 1.6));
        assert!(quase(f.line_height(), 17.6));
        assert_eq!(f.glyphs.len(), GLYPH_COUNT);
        assert_eq!((f.atlas_w, f.atlas_h, f.atlas_bitmap.len()), (512, 512, 512 * 512));
    }

    #[test]
    fn glifo_tem_uv_deslocamento_e_avanco() {
        let f = fonte();
        let g = f.glyph_ref('!').unwrap(); // o espaço (sem caixa) ocupa só a folga: pen_x = 2
        assert_eq!((g.xoff, g.yoff, g.w, g.h), (1.0, -8.0, 6.0, 8.0));
        assert!((g.advance - 8.0).abs() < 1e-4);
        assert_eq!((g.u0, g.v0), (2.0 / 512.0, 1.0 / 512.0));
        assert_eq!((g.u1, g.v1), (8.0 / 512.0, 9.0 / 512.0));
        // espaço: sem caixa, mas avança
        let espaco = f.glyph_ref(' ').unwrap();
        assert_eq!((espaco.w, espaco.h), (0.0, 0.0));
        assert!((espaco.advance - 8.0).abs() < 1e-4);
    }

    #[test]
    fn pixels_do_glifo_ficam_no_lugar_e_a_folga_fica_vazia() {
        let f = fonte();
        let px = |x: usize, y: usize| f.atlas_bitmap[y * 512 + x];
        assert_eq!(px(2, 1), 33); // '!' começa em (2, 1)
        assert_eq!(px(7, 8), 33); // último pixel do glifo 6x8
        assert_eq!(px(1, 1), 0); // folga
        assert_eq!(px(8, 1), 0); // folga depois do glifo
    }

    #[test]
    fn quebra_de_linha_do_atlas() {
        let f = fonte();
        // a 1ª linha comporta 72 glifos depois do espaço; o 'i' (33 + 72) abre a 2ª linha
        let antes = f.glyph_ref('h').unwrap();
        let primeiro = f.glyph_ref('i').unwrap();
        assert_eq!(antes.v0, 1.0 / 512.0);
        assert_eq!(primeiro.v0, 10.0 / 512.0); // 2ª linha: 1 + 8 + 1
        assert_eq!(primeiro.u0, 1.0 / 512.0);
        assert_eq!(f.glyph_ref('~').unwrap().v0, 10.0 / 512.0);
    }

    #[test]
    fn glifos_demais_enchem_o_atlas() {
        let erro = Font::build(&FonteFalsa { glifo_gigante: true }, 16.0).unwrap_err();
        assert_eq!(erro, FontError::AtlasFull(33));
    }

    #[test]
    fn so_ascii_tem_glifo_e_medir_ignora_o_resto() {
        let f = fonte();
        assert!(f.glyph_ref('\n').is_none() && f.glyph_ref('\u{7f}').is_none() && f.glyph_ref('é').is_none());
        assert!(f.glyph_ref('~').is_some());
        assert!((f.measure("AB") - 16.0).abs() < 1e-3);
        assert!((f.measure("AéB") - 16.0).abs() < 1e-3);
        assert_eq!(f.measure(""), 0.0);
        let m: &dyn FontMetrics = &f;
        assert!(m.glyph('A').is_some() && m.glyph('é').is_none());
        assert_eq!(m.size_px(), 16.0);
    }

    #[test]
    fn tamanho_invalido_e_arquivo_ruim() {
        let r = FonteFalsa { glifo_gigante: false };
        assert_eq!(Font::build(&r, 0.0).unwrap_err(), FontError::InvalidSize);
        assert_eq!(Font::build(&r, -3.0).unwrap_err(), FontError::InvalidSize);
        assert_eq!(Font::build(&r, f32::NAN).unwrap_err(), FontError::InvalidSize);

        let criar = |_b: Vec<u8>| -> Result<Box<dyn FontRasterizer>, String> { Ok(Box::new(FonteFalsa { glifo_gigante: false })) };
        let erro = Font::from_file(Path::new("/nao/existe.ttf"), 16.0, criar).unwrap_err();
        assert!(matches!(erro, FontError::Io(_)));

        let vazio = std::env::temp_dir().join(format!("hamster_font_vazio_{}.ttf", std::process::id()));
        fs::write(&vazio, b"").unwrap();
        assert!(matches!(Font::from_file(&vazio, 16.0, criar).unwrap_err(), FontError::Io(_)));
        fs::write(&vazio, b"ttf-qualquer").unwrap();
        assert!(Font::from_file(&vazio, 16.0, criar).is_ok());
        let falha = |_b: Vec<u8>| -> Result<Box<dyn FontRasterizer>, String> { Err("fonte inválida".to_string()) };
        assert_eq!(
            Font::from_file(&vazio, 16.0, falha).unwrap_err(),
            FontError::Init("fonte inválida".to_string())
        );
        let _ = fs::remove_file(&vazio);
    }

    #[test]
    fn atlas_em_pgm() {
        let f = fonte();
        let caminho = std::env::temp_dir().join(format!("hamster_font_atlas_{}.pgm", std::process::id()));
        assert!(f.dump_atlas(&caminho).is_ok());
        let bytes = fs::read(&caminho).unwrap();
        let cabecalho = b"P5\n512 512\n255\n";
        assert_eq!(&bytes[..cabecalho.len()], cabecalho);
        assert_eq!(bytes.len(), cabecalho.len() + 512 * 512);
        let _ = fs::remove_file(&caminho);
        assert!(f.dump_atlas(Path::new("/nao/existe/atlas.pgm")).is_err());
    }
}
