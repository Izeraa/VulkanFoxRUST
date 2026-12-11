//! Hamster — gravador de PNG RGBA (sem dependências). Portado de Hamster_Png.h.
//!
//! Roadmap 3D, itens 5 e 9 (foto). Só escreve o arquivo: quem lê os pixels da GPU é o módulo
//! Vulkan (vkCmdCopyImageToBuffer, ainda a fazer).
//!
//! - Entrada: pixels RGBA de 8 bits por canal, linhas de cima para baixo.
//! - Compressão: NENHUMA (blocos "stored" do zlib). O PNG é válido em qualquer leitor, mas
//!   grande (1920x1080 ≈ 8 MB). Para arquivos menores, troque pela crate `png`: a API aqui
//!   pode continuar a mesma.
//! - Se a GPU devolver BGRA (comum em swapchain), use `bgra_to_rgba` antes.
//!
//! Uso:
//!     write_rgba(Path::new("foto.png"), 1920, 1080, &pixels, 0)?;   // 0 = linhas coladas

use std::fs;
use std::io;
use std::path::Path;

// ============================================================================
// < CRC-32 e Adler-32 >
// ============================================================================

const fn tabela_crc() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[n] = c;
        n += 1;
    }
    t
}

static CRC_TABLE: [u32; 256] = tabela_crc();

fn crc_update(crc: u32, buf: &[u8]) -> u32 {
    let mut c = crc;
    for &b in buf {
        c = CRC_TABLE[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c
}

fn adler32(dados: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in dados {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

// ============================================================================
// < Chunks e zlib >
// ============================================================================

/// Escreve um chunk: tamanho, tipo, dados, CRC(tipo + dados)
fn chunk(saida: &mut Vec<u8>, tipo: &[u8; 4], dados: &[u8]) {
    saida.extend_from_slice(&(dados.len() as u32).to_be_bytes());
    saida.extend_from_slice(tipo);
    saida.extend_from_slice(dados);
    let mut crc = 0xFFFF_FFFFu32;
    crc = crc_update(crc, tipo);
    crc = crc_update(crc, dados);
    crc ^= 0xFFFF_FFFF;
    saida.extend_from_slice(&crc.to_be_bytes());
}

/// Fluxo zlib: cabeçalho + blocos "stored" (até 65535 bytes cada) + Adler-32
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let blocos = (raw.len() + 65534) / 65535;
    let mut z = Vec::with_capacity(2 + raw.len() + blocos * 5 + 4);
    z.push(0x78);
    z.push(0x01);
    let mut pos = 0;
    while pos < raw.len() {
        let n = (raw.len() - pos).min(65535);
        let ultimo = pos + n == raw.len();
        z.push(if ultimo { 1 } else { 0 });
        z.extend_from_slice(&(n as u16).to_le_bytes());
        z.extend_from_slice(&(!(n as u16)).to_le_bytes());
        z.extend_from_slice(&raw[pos..pos + n]);
        pos += n;
    }
    z.extend_from_slice(&adler32(raw).to_be_bytes());
    z
}

// ============================================================================
// < API >
// ============================================================================

fn invalido(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg.to_string())
}

/// Troca B e R no lugar (BGRA ↔ RGBA). Bytes que sobrarem (menos de 4) são ignorados.
pub fn bgra_to_rgba(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

/// Monta os bytes de um PNG RGBA de 8 bits. `stride_bytes` = bytes entre o início de duas
/// linhas (0 = largura * 4).
pub fn encode_rgba(
    width: u32,
    height: u32,
    rgba: &[u8],
    stride_bytes: usize,
) -> io::Result<Vec<u8>> {
    if width == 0 || height == 0 {
        return Err(invalido("largura e altura devem ser maiores que 0"));
    }
    if width > 0x7FFF_FFFF || height > 0x7FFF_FFFF {
        return Err(invalido("largura/altura grandes demais"));
    }
    let row_bytes = (width as usize)
        .checked_mul(4)
        .ok_or_else(|| invalido("largura grande demais"))?;
    let stride = if stride_bytes == 0 { row_bytes } else { stride_bytes };
    if stride < row_bytes {
        return Err(invalido("stride menor que uma linha"));
    }
    let h = height as usize;
    let necessario = (h - 1)
        .checked_mul(stride)
        .and_then(|v| v.checked_add(row_bytes))
        .ok_or_else(|| invalido("imagem grande demais"))?;
    if rgba.len() < necessario {
        return Err(invalido("faltam pixels no buffer"));
    }
    let raw_size = h
        .checked_mul(row_bytes + 1)
        .ok_or_else(|| invalido("imagem grande demais"))?;

    // Dados "crus": para cada linha, 1 byte de filtro (0 = nenhum) + pixels
    let mut raw = Vec::with_capacity(raw_size);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..y * stride + row_bytes]);
    }

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bits por canal, RGBA, sem filtro/entrelaçamento

    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    chunk(&mut png, b"IHDR", &ihdr);
    chunk(&mut png, b"IDAT", &zlib_stored(&raw));
    chunk(&mut png, b"IEND", &[]);
    Ok(png)
}

/// Escreve um PNG RGBA de 8 bits no disco
pub fn write_rgba(
    caminho: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
    stride_bytes: usize,
) -> io::Result<()> {
    let png = encode_rgba(width, height, rgba, stride_bytes)?;
    fs::write(caminho, png)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn crc32_conhecido() {
        // CRC-32 padrão de "123456789"
        let c = crc_update(0xFFFF_FFFF, b"123456789") ^ 0xFFFF_FFFF;
        assert_eq!(c, 0xCBF4_3926);
    }

    #[test]
    fn adler32_conhecido() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn bgra_vira_rgba() {
        let mut p = [1u8, 2, 3, 4, 10, 20, 30, 40, 99];
        bgra_to_rgba(&mut p);
        assert_eq!(p, [3, 2, 1, 4, 30, 20, 10, 40, 99]);
    }

    fn be32(b: &[u8]) -> u32 {
        u32::from_be_bytes([b[0], b[1], b[2], b[3]])
    }

    /// Lê os chunks conferindo o CRC de cada um. Devolve (tipo, dados).
    fn ler_chunks(png: &[u8]) -> Vec<(String, Vec<u8>)> {
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        let mut pos = 8;
        let mut saida = Vec::new();
        while pos < png.len() {
            let len = be32(&png[pos..pos + 4]) as usize;
            let tipo = &png[pos + 4..pos + 8];
            let dados = &png[pos + 8..pos + 8 + len];
            let crc = be32(&png[pos + 8 + len..pos + 12 + len]);
            let esperado = crc_update(crc_update(0xFFFF_FFFF, tipo), dados) ^ 0xFFFF_FFFF;
            assert_eq!(crc, esperado, "CRC do chunk");
            saida.push((String::from_utf8(tipo.to_vec()).unwrap(), dados.to_vec()));
            pos += 12 + len;
        }
        saida
    }

    /// Abre o fluxo zlib de blocos "stored" e confere o Adler-32
    fn abrir_zlib(z: &[u8]) -> Vec<u8> {
        assert_eq!(&z[..2], &[0x78, 0x01]);
        let mut pos = 2;
        let mut raw = Vec::new();
        loop {
            let ultimo = z[pos] & 1 == 1;
            let len = u16::from_le_bytes([z[pos + 1], z[pos + 2]]);
            let nlen = u16::from_le_bytes([z[pos + 3], z[pos + 4]]);
            assert_eq!(nlen, !len);
            raw.extend_from_slice(&z[pos + 5..pos + 5 + len as usize]);
            pos += 5 + len as usize;
            if ultimo {
                break;
            }
        }
        let adler = be32(&z[pos..pos + 4]);
        assert_eq!(adler, adler32(&raw));
        assert_eq!(pos + 4, z.len());
        raw
    }

    #[test]
    fn png_pequeno_e_valido() {
        let pixels = [255u8, 0, 0, 255, 0, 255, 0, 128]; // 2x1: vermelho e verde translúcido
        let png = encode_rgba(2, 1, &pixels, 0).unwrap();
        let chunks = ler_chunks(&png);
        let tipos: Vec<&str> = chunks.iter().map(|c| c.0.as_str()).collect();
        assert_eq!(tipos, ["IHDR", "IDAT", "IEND"]);
        let ihdr = &chunks[0].1;
        assert_eq!(&ihdr[..4], &2u32.to_be_bytes());
        assert_eq!(&ihdr[4..8], &1u32.to_be_bytes());
        assert_eq!(&ihdr[8..], &[8, 6, 0, 0, 0]);
        let raw = abrir_zlib(&chunks[1].1);
        assert_eq!(raw, [0, 255, 0, 0, 255, 0, 255, 0, 128]);
    }

    #[test]
    fn imagem_grande_usa_varios_blocos_e_volta_igual() {
        let (w, h) = (200u32, 200u32);
        let pixels: Vec<u8> = (0..(w * h * 4) as usize).map(|i| (i % 251) as u8).collect();
        let png = encode_rgba(w, h, &pixels, 0).unwrap();
        let chunks = ler_chunks(&png);
        let raw = abrir_zlib(&chunks[1].1);
        assert!(raw.len() > 65535);
        assert_eq!(raw.len(), 200 * (800 + 1));
        for y in 0..200usize {
            assert_eq!(raw[y * 801], 0);
            assert_eq!(&raw[y * 801 + 1..(y + 1) * 801], &pixels[y * 800..(y + 1) * 800]);
        }
    }

    #[test]
    fn stride_maior_pula_o_enchimento() {
        // 1x2 com stride de 8 bytes (4 de pixel + 4 de enchimento)
        let buf = [1u8, 2, 3, 4, 9, 9, 9, 9, 5, 6, 7, 8];
        let png = encode_rgba(1, 2, &buf, 8).unwrap();
        let raw = abrir_zlib(&ler_chunks(&png)[1].1);
        assert_eq!(raw, [0, 1, 2, 3, 4, 0, 5, 6, 7, 8]);
    }

    #[test]
    fn entradas_invalidas_sao_rejeitadas() {
        assert!(encode_rgba(0, 1, &[], 0).is_err());
        assert!(encode_rgba(1, 0, &[], 0).is_err());
        assert!(encode_rgba(2, 1, &[0; 8], 4).is_err()); // stride menor que a linha
        assert!(encode_rgba(2, 2, &[0; 8], 0).is_err()); // faltam pixels
    }

    #[test]
    fn escreve_no_disco() {
        let caminho = std::env::temp_dir().join(format!("hamster_png_{}.png", std::process::id()));
        assert!(write_rgba(&caminho, 1, 1, &[1, 2, 3, 4], 0).is_ok());
        let bytes = fs::read(&caminho).unwrap();
        assert_eq!(&bytes[1..4], b"PNG");
        let _ = fs::remove_file(&caminho);
        assert!(write_rgba(Path::new("/nao/existe/x.png"), 1, 1, &[1, 2, 3, 4], 0).is_err());
    }
}
