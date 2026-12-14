//! DogRock — o tradutor do WolfStorm.
//!
//! Recebe a árvore que o WolfStorm leu (WolfStormTree2D) e escreve os dois arquivos
//! que a Hamster consome:
//!   FrontEnd_Vulkan.txt   o que desenhar (elementos, medidas, cores)
//!   FrontEnd_Wayland.txt  o que fazer ([EVENTS], id.evento = ação)
//!
//! As ações (onclick...) que algum elemento declara são entregues também em
//! `Traducao::eventos`: é a tabela que o AnubisStage transforma em AnubisStage.rs.
//!
//! No 2D, número sem unidade: largura, esquerda e raio são vw; altura, topo e fonte são vh.
//! Se a pessoa escrever px, %, cm, vw ou vh, a unidade é mantida.

/// Elemento recebido do Build em forma neutra, só com tipos da std:
/// (tipo, id, índice do pai, [(grupo, [(campo, valor)])]). O DogRock não conhece o WolfStorm.
pub type No = (String, String, Option<usize>, Vec<(String, Vec<(String, String)>)>);

struct Elemento {
    tipo: String,
    id: String,
    grupos: Vec<(String, Vec<(String, String)>)>,
}

impl Elemento {
    fn grupo(&self, nome: &str) -> Option<&Vec<(String, String)>> {
        self.grupos.iter().find(|(n, _)| n.eq_ignore_ascii_case(nome)).map(|(_, c)| c)
    }
    fn campo(&self, grupo: &str, campo: &str) -> Option<&str> {
        self.grupo(grupo)?.iter().find(|(c, _)| c == campo).map(|(_, v)| v.as_str())
    }
}

/// (id do elemento, evento, ação)
pub type Evento = (String, String, String);

#[derive(Debug, Default)]
pub struct Traducao {
    pub vulkan: String,
    pub wayland: String,
    pub eventos: Vec<Evento>,
    pub avisos: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Un {
    Vw,
    Vh,
}

const AZUL: [f32; 4] = [0.2314, 0.5098, 0.9647, 1.0];
const BRANCO: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

const EVENTOS_ACEITOS: &[&str] = &[
    "onclick", "onmousemove", "onmouseenter", "onmouseleave", "onkeydown", "onchange", "onfocus",
    "onblur",
];

/// "12vw", "5vh", "10px", "50%", "2cm" ou só o número (usa a unidade padrão)
fn medida(texto: &str, padrao: Un) -> Option<String> {
    let t = texto.trim();
    let corte = t.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(t.len());
    let numero: f32 = t[..corte].trim().parse().ok()?;
    if !numero.is_finite() {
        return None;
    }
    let unidade = match t[corte..].trim().to_ascii_lowercase().as_str() {
        "" => match padrao {
            Un::Vw => "vw",
            Un::Vh => "vh",
        },
        "vw" => "vw",
        "vh" => "vh",
        "px" => "px",
        "%" => "%",
        "cm" => "cm",
        _ => return None,
    };
    Some(format!("{:.2}{}", numero, unidade))
}

/// "#rrggbb" ou "#rrggbbaa"
fn cor(texto: &str) -> Option<[f32; 4]> {
    let t = texto.trim().trim_start_matches('#');
    if !t.is_ascii() || (t.len() != 6 && t.len() != 8) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).ok();
    let a = if t.len() == 8 { byte(6)? } else { 255 };
    Some([
        byte(0)? as f32 / 255.0,
        byte(2)? as f32 / 255.0,
        byte(4)? as f32 / 255.0,
        a as f32 / 255.0,
    ])
}

fn cor_txt(c: [f32; 4]) -> String {
    format!("{:.4},{:.4},{:.4},{:.4}", c[0], c[1], c[2], c[3])
}

/// O .txt é por linhas: quebras dentro de um valor viram espaço
fn linha(t: &str) -> String {
    t.replace(['\n', '\r'], " ")
}

fn chave(campo: &str) -> String {
    campo.chars().filter(|c| *c != '_' && *c != '-').collect::<String>().to_ascii_lowercase()
}

fn formato_asset(caminho: &str) -> &'static str {
    match caminho.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "glb" => "glb",
        "gltf" => "gltf2",
        "fbx" => "fbx",
        "blend" => "blend",
        _ => "",
    }
}

fn gerar_elemento(
    e: &Elemento,
    indice: usize,
    pai: Option<usize>,
    t: &mut Traducao,
) {
    let tipo = e.tipo.to_ascii_lowercase();
    let tag = e
        .campo("htmlatt", "type")
        .map(|v| v.trim().to_ascii_lowercase())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| tipo.clone());

    let mut linhas: Vec<(String, String)> = Vec::new();
    let aviso = |t: &mut Traducao, m: String| t.avisos.push(format!("[{}] {}", e.id, m));

    // ---- htmlatt
    let mut label = String::new();
    if let Some(g) = e.grupo("htmlatt") {
        for (c, v) in g {
            match chave(c).as_str() {
                "text" | "label" => label = linha(v),
                "type" | "id" | "class" | "name" | "title" => {}
                "src" | "asset" | "file" => {
                    linhas.push(("asset_file".into(), linha(v)));
                    let f = formato_asset(v);
                    if !f.is_empty() {
                        linhas.push(("asset_format".into(), f.into()));
                    }
                }
                _ => aviso(t, format!("htmlatt.{} ignorado", c)),
            }
        }
    }

    // ---- styleatt (com os padrões do Button)
    let button = tag == "button";
    let mut m: std::collections::BTreeMap<&'static str, String> = Default::default();
    let mut fg: Option<[f32; 4]> = button.then_some(BRANCO);
    let mut bg: Option<[f32; 4]> = button.then_some(AZUL);
    let mut align: Option<String> = button.then(|| "center".to_string());
    if button {
        m.insert("width", "8.00vw".into());
        m.insert("height", "5.00vh".into());
        m.insert("border_radius", "0.50vw".into());
        m.insert("font_size", "2.00vh".into());
    }
    let mut extras: Vec<(String, String)> = Vec::new();
    // layoutatt (x, y, width, height) e styleatt usam os mesmos campos de medida
    for g in ["layoutatt", "styleatt"].iter().filter_map(|n| e.grupo(n)) {
        for (c, v) in g {
            let (nome, un): (&'static str, Un) = match chave(c).as_str() {
                "left" | "x" => ("left", Un::Vw),
                "top" | "y" => ("top", Un::Vh),
                "width" | "w" => ("width", Un::Vw),
                "height" | "h" => ("height", Un::Vh),
                "radius" | "borderradius" => ("border_radius", Un::Vw),
                "fontsize" => ("font_size", Un::Vh),
                "gap" => ("gap", Un::Vw),
                "padding" => ("padding", Un::Vw),
                "fontcolor" | "color" => {
                    match cor(v) {
                        Some(x) => fg = Some(x),
                        None => aviso(t, format!("cor inválida em {}='{}'", c, v)),
                    }
                    continue;
                }
                "background" | "backgroundcolor" | "bgcolor" | "bg" => {
                    match cor(v) {
                        Some(x) => bg = Some(x),
                        None => aviso(t, format!("cor inválida em {}='{}'", c, v)),
                    }
                    continue;
                }
                "textalign" | "align" => {
                    align = Some(linha(v));
                    continue;
                }
                "direction" | "flexdirection" => {
                    extras.push(("flex_direction".into(), linha(v)));
                    continue;
                }
                "layer" => {
                    extras.push(("layer".into(), linha(v)));
                    continue;
                }
                _ => {
                    aviso(t, format!("styleatt.{} ignorado", c));
                    continue;
                }
            };
            match medida(v, un) {
                Some(x) => {
                    m.insert(nome, x);
                }
                None => aviso(t, format!("medida inválida em {}='{}'", c, v)),
            }
        }
    }

    // ---- scriptatt: eventos
    let mut acoes: Vec<(String, String)> = Vec::new();
    if let Some(g) = e.grupo("scriptatt") {
        for (c, v) in g {
            let ev = chave(c);
            if EVENTOS_ACEITOS.contains(&ev.as_str()) {
                acoes.push((ev, linha(v)));
            } else {
                aviso(t, format!("scriptatt.{} ignorado", c));
            }
        }
    }

    // ---- dockatt
    if let Some(g) = e.grupo("dockatt") {
        for (c, v) in g {
            let k = chave(c);
            let k = if k.starts_with("dock") { k } else { format!("dock_{}", k) };
            linhas.push((k, linha(v)));
        }
    }

    // ---- escrita
    let out = &mut t.vulkan;
    out.push_str(&format!("[ELEMENT_{}]\n", indice));
    out.push_str(&format!("tag={}\nid={}\n", tag, linha(&e.id)));
    if !label.is_empty() {
        out.push_str(&format!("label={}\n", label));
    }
    if let Some(p) = pai {
        out.push_str(&format!("parent_index={}\n", p));
    }
    for k in ["left", "top", "width", "height", "border_radius", "font_size", "gap", "padding"] {
        if let Some(v) = m.get(k) {
            out.push_str(&format!("{}={}\n", k, v));
        }
    }
    if let Some(c) = fg {
        out.push_str(&format!("fg_rgba={}\n", cor_txt(c)));
    }
    if let Some(c) = bg {
        out.push_str(&format!("bg_rgba={}\n", cor_txt(c)));
    }
    if let Some(a) = align {
        out.push_str(&format!("text_align={}\n", a));
    }
    for (k, v) in extras.iter().chain(linhas.iter()) {
        out.push_str(&format!("{}={}\n", k, v));
    }
    let mut engine_escrito = false;
    for (ev, acao) in &acoes {
        out.push_str(&format!("{}={}\n", ev, acao));
        if !engine_escrito && (acao.starts_with("layer:") || acao.starts_with("timeline:")) {
            out.push_str(&format!("engine_action={}\n", acao));
            engine_escrito = true;
        }
        t.eventos.push((e.id.clone(), ev.clone(), acao.clone()));
    }
    out.push('\n');
}

/// Traduz os elementos do WolfStorm (lista neutra, pai antes dos filhos) nos dois arquivos
/// de frontend. `avisos_entrada` são os avisos que a leitura já tinha.
pub fn traduzir(nos: &[No], avisos_entrada: &[String]) -> Traducao {
    let mut t = Traducao::default();
    t.avisos.extend(avisos_entrada.iter().cloned());
    t.vulkan.push_str("# FrontEnd_Vulkan.txt — gerado pelo DogRock a partir do WolfStorm\n");

    let mut vistos: Vec<&str> = Vec::new();
    for (indice, (tipo, id, pai, grupos)) in nos.iter().enumerate() {
        if vistos.contains(&id.as_str()) {
            t.avisos.push(format!("id repetido: '{}'", id));
        }
        vistos.push(id);
        let e = Elemento { tipo: tipo.clone(), id: id.clone(), grupos: grupos.clone() };
        gerar_elemento(&e, indice, *pai, &mut t);
    }

    t.wayland.push_str("# FrontEnd_Wayland.txt — gerado pelo DogRock a partir do WolfStorm\n[EVENTS]\n");
    for (id, ev, acao) in &t.eventos {
        t.wayland.push_str(&format!("{}.{} = {}\n", id, ev, acao));
    }
    t
}
