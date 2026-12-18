//! DogRock — o tradutor do WolfStorm.
//!
//! Recebe a árvore que o WolfStorm leu (WolfStormTree2D) e escreve os dois arquivos
//! que a Hamster consome:
//!   FrontEnd_Vulkan.txt   o que desenhar (elementos, medidas, cores)
//!   FrontEnd_Wayland.txt  o que fazer ([EVENTS], id.evento = ação)
//!
//! As ações (onclick...) que algum elemento declara são entregues também em
//! `Translation::events`: é a tabela que o AnubisStage transforma em AnubisStage.rs.
//!
//! No 2D, número sem unidade: largura, esquerda e raio são vw; altura, topo e fonte são vh.
//! Se a pessoa escrever px, %, cm, vw ou vh, a unidade é mantida.

/// Element received from Build in neutral form, using only std types:
/// (kind, id, parent index, [(group, [(field, value)])]). DogRock does not know WolfStorm.
pub type Node = (String, String, Option<usize>, Vec<(String, Vec<(String, String)>)>);

struct Element {
    kind: String,
    id: String,
    groups: Vec<(String, Vec<(String, String)>)>,
}

impl Element {
    fn group(&self, name: &str) -> Option<&Vec<(String, String)>> {
        self.groups.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, c)| c)
    }
    fn field(&self, group: &str, field: &str) -> Option<&str> {
        self.group(group)?.iter().find(|(c, _)| c == field).map(|(_, v)| v.as_str())
    }
}

/// (element id, event, action)
pub type Event = (String, String, String);

#[derive(Debug, Default)]
pub struct Translation {
    pub vulkan: String,
    pub wayland: String,
    pub events: Vec<Event>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Vw,
    Vh,
}

const BLUE: [f32; 4] = [0.2314, 0.5098, 0.9647, 1.0];
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

const ACCEPTED_EVENTS: &[&str] = &[
    "onclick", "onmousemove", "onmouseenter", "onmouseleave", "onkeydown", "onchange", "onfocus",
    "onblur",
];

/// "12vw", "5vh", "10px", "50%", "2cm", or just the number (uses the default unit)
fn measure(text: &str, default_unit: Unit) -> Option<String> {
    let t = text.trim();
    let split = t.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(t.len());
    let number: f32 = t[..split].trim().parse().ok()?;
    if !number.is_finite() {
        return None;
    }
    let unit = match t[split..].trim().to_ascii_lowercase().as_str() {
        "" => match default_unit {
            Unit::Vw => "vw",
            Unit::Vh => "vh",
        },
        "vw" => "vw",
        "vh" => "vh",
        "px" => "px",
        "%" => "%",
        "cm" => "cm",
        _ => return None,
    };
    Some(format!("{:.2}{}", number, unit))
}

/// "#rrggbb" or "#rrggbbaa"
fn color(text: &str) -> Option<[f32; 4]> {
    let t = text.trim().trim_start_matches('#');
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

fn color_text(c: [f32; 4]) -> String {
    format!("{:.4},{:.4},{:.4},{:.4}", c[0], c[1], c[2], c[3])
}

/// The .txt is line-based: line breaks inside a value become spaces
fn line(t: &str) -> String {
    t.replace(['\n', '\r'], " ")
}

fn key(field: &str) -> String {
    field.chars().filter(|c| *c != '_' && *c != '-').collect::<String>().to_ascii_lowercase()
}

fn asset_format(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "glb" => "glb",
        "gltf" => "gltf2",
        "fbx" => "fbx",
        "blend" => "blend",
        _ => "",
    }
}


/// Adaptation preset for elements that need adaptation. Simple elements
/// not listed here receive no adaptation property by default.
fn default_adaptation(kind: &str) -> &'static [&'static str] {
    match kind {
        "window" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "head" => &["UpAdaptation", "SafeAreaAdaptation"],
        "foot" => &["FootAdaptation", "SafeAreaAdaptation"],
        "body" => &["MainAdaptation"],
        "main" => &["MainAdaptation"],
        "sidebar" => &["LeftAdaptation"],
        "divbox" => &["StackAdaptation"],
        "groupbox" => &["CollapseAdaptation"],
        "form" => &["StackAdaptation", "KeyboardAdaptation"],
        "scrollarea" => &["OverflowAdaptation"],
        "splitter" => &["StackAdaptation"],
        "splitview" => &["StackAdaptation", "OrientationAdaptation"],
        "tabs" => &["OverflowAdaptation"],
        "tabpage" => &["StackAdaptation"],
        "accordion" => &["CollapseAdaptation"],
        "accordionitem" => &["CollapseAdaptation"],
        "dropdown" => &["DropdownDownAdaptation"],
        "hamburger" => &["UpAdaptation"],
        "dialog" => &["BalloonAdaptation", "SafeAreaAdaptation"],
        "popup" => &["BalloonAdaptation"],
        "tooltip" => &["BalloonAdaptation", "HoverAdaptation"],
        "toast" => &["BalloonAdaptation", "SafeAreaAdaptation"],
        "input" => &["KeyboardAdaptation"],
        "searchbox" => &["KeyboardAdaptation"],
        "textarea" => &["KeyboardAdaptation"],
        "editor" => &["KeyboardAdaptation", "OverflowAdaptation"],
        "select" => &["DropdownDownAdaptation"],
        "datepicker" => &["BalloonAdaptation"],
        "colorpicker" => &["BalloonAdaptation"],
        "fileinput" => &["BalloonAdaptation"],
        "video" => &["OrientationAdaptation"],
        "chart" => &["StackAdaptation", "OrientationAdaptation"],
        "histogram" => &["StackAdaptation", "OrientationAdaptation"],
        "list" => &["OverflowAdaptation"],
        "treeview" => &["CollapseAdaptation", "OverflowAdaptation"],
        "table" => &["OverflowAdaptation", "PriorityAdaptation"],
        "menubar" => &["OverflowAdaptation", "PanelAdaptation"],
        "menu" => &["PanelAdaptation"],
        "contextmenu" => &["PanelAdaptation"],
        "toolbar" => &["OverflowAdaptation", "PriorityAdaptation"],
        "statusbar" => &["FootAdaptation", "OverflowAdaptation"],
        "workspace" => &["MainAdaptation", "OrientationAdaptation"],
        "dockarea" => &["StackAdaptation"],
        "dockpanel" => &["PanelAdaptation", "CollapseAdaptation"],
        "specialdock" => &["PanelAdaptation"],
        "canvas" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "viewport" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "navigator" => &["BalloonAdaptation"],
        "timeline" => &["OverflowAdaptation", "PriorityAdaptation"],
        "propertyinspector" => &["RightSideAdaptation", "CollapseAdaptation"],
        "propertygrid" => &["StackAdaptation"],
        "layerlist" => &["LeftSideAdaptation", "CollapseAdaptation"],
        "historylist" => &["RightSideAdaptation", "CollapseAdaptation"],
        "assetbrowser" => &["StackAdaptation", "OverflowAdaptation"],
        "console" => &["DownAdaptation", "KeyboardAdaptation"],
        "nodeeditor" => &["OrientationAdaptation", "OverflowAdaptation"],
        "colorswatches" => &["OverflowAdaptation"],
        "gradienteditor" => &["StackAdaptation"],
        "curveeditor" => &["OrientationAdaptation"],
        "appbar" => &["UpAdaptation", "SafeAreaAdaptation"],
        "bottomnavigation" => &["FootAdaptation", "SafeAreaAdaptation"],
        "navigationdrawer" => &["LeftAdaptation"],
        "bottomsheet" => &["DownAdaptation", "BalloonAdaptation"],
        "actionsheet" => &["BalloonAdaptation", "SafeAreaAdaptation"],
        "floatingactionbutton" => &["BalloonAdaptation", "SafeAreaAdaptation"],
        "card" => &["StackAdaptation"],
        "carousel" => &["StackAdaptation", "OrientationAdaptation"],
        "chip" => &["OverflowAdaptation"],
        "segmentedcontrol" => &["OverflowAdaptation"],
        "row" => &["StackAdaptation"],
        "column" => &["StackAdaptation"],
        "gridlayout" => &["StackAdaptation", "PriorityAdaptation"],
        "breadcrumb" => &["OverflowAdaptation"],
        "pagination" => &["OverflowAdaptation"],
        "datagrid" => &["OverflowAdaptation", "PriorityAdaptation"],
        "ribbon" => &["OverflowAdaptation", "PanelAdaptation"],
        "commandpalette" => &["BalloonAdaptation", "KeyboardAdaptation"],
        "taskbar" => &["FootAdaptation", "OverflowAdaptation"],
        "swipeableitem" => &["HoverAdaptation"],
        "pulltorefresh" => &["OverflowAdaptation"],
        "pininput" => &["KeyboardAdaptation"],
        "mapview" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "cameraview" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "qrscanner" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "calendar" => &["StackAdaptation"],
        "timepicker" => &["BalloonAdaptation"],
        "passwordinput" => &["KeyboardAdaptation"],
        "emptystate" => &["StackAdaptation"],
        "hamburgerleft" => &["LeftAdaptation"],
        "hamburgerright" => &["RightAdaptation"],
        "hamburgerup" => &["UpAdaptation"],
        "hamburgerdown" => &["DownAdaptation"],
        "dropdownleft" => &["DropdownLeftAdaptation"],
        "dropdownright" => &["DropdownRightAdaptation"],
        "dropdownup" => &["DropdownUpAdaptation"],
        "dropdowndown" => &["DropdownDownAdaptation"],
        "sidebarleft" => &["LeftSideAdaptation"],
        "sidebarright" => &["RightSideAdaptation"],
        "bodyapi" => &["MainAdaptation"],
        "fullscreen" => &["SafeAreaAdaptation", "OrientationAdaptation"],
        "fullscreenapi" => &["SafeAreaAdaptation"],
        "mouse" => &["BalloonAdaptation"],
        "keyboard" => &["BalloonAdaptation"],
        "joystick" => &["BalloonAdaptation"],
        _ => &[],
    }
}

const ADAPTATION_PROPERTIES: &[&str] = &["LeftAdaptation", "RightAdaptation", "LeftSideAdaptation", "RightSideAdaptation", "UpAdaptation", "DownAdaptation", "PanelAdaptation", "MainAdaptation", "FootAdaptation", "BalloonAdaptation", "DropdownDownAdaptation", "DropdownUpAdaptation", "DropdownLeftAdaptation", "DropdownRightAdaptation", "StackAdaptation", "OverflowAdaptation", "CollapseAdaptation", "PriorityAdaptation", "HoverAdaptation", "SafeAreaAdaptation", "KeyboardAdaptation", "OrientationAdaptation"];

fn generate_element(
    e: &Element,
    index: usize,
    parent: Option<usize>,
    t: &mut Translation,
) {
    let kind = e.kind.to_ascii_lowercase();
    let tag = e
        .field("htmlatt", "type")
        .map(|v| v.trim().to_ascii_lowercase())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| kind.clone());

    let mut lines: Vec<(String, String)> = Vec::new();
    let warn = |t: &mut Translation, message: String| t.warnings.push(format!("[{}] {}", e.id, message));

    // ---- htmlatt
    let mut label = String::new();
    if let Some(g) = e.group("htmlatt") {
        for (c, v) in g {
            match key(c).as_str() {
                "text" | "label" => label = line(v),
                "type" | "id" | "class" | "name" | "title" => {}
                "src" | "asset" | "file" => {
                    lines.push(("asset_file".into(), line(v)));
                    let f = asset_format(v);
                    if !f.is_empty() {
                        lines.push(("asset_format".into(), f.into()));
                    }
                }
                _ => warn(t, format!("htmlatt.{} ignored", c)),
            }
        }
    }

    // ---- styleatt (with Button defaults)
    let button = tag == "button";
    let mut measures: std::collections::BTreeMap<&'static str, String> = Default::default();
    let mut fg: Option<[f32; 4]> = button.then_some(WHITE);
    let mut bg: Option<[f32; 4]> = button.then_some(BLUE);
    let mut align: Option<String> = button.then(|| "center".to_string());
    if button {
        measures.insert("width", "8.00vw".into());
        measures.insert("height", "5.00vh".into());
        measures.insert("border_radius", "0.50vw".into());
        measures.insert("font_size", "2.00vh".into());
    }
    let mut extras: Vec<(String, String)> = Vec::new();
    // layoutatt (x, y, width, height) and styleatt use the same measure fields
    for g in ["layoutatt", "styleatt"].iter().filter_map(|n| e.group(n)) {
        for (c, v) in g {
            let (name, unit): (&'static str, Unit) = match key(c).as_str() {
                "left" | "x" => ("left", Unit::Vw),
                "top" | "y" => ("top", Unit::Vh),
                "width" | "w" => ("width", Unit::Vw),
                "height" | "h" => ("height", Unit::Vh),
                "radius" | "borderradius" => ("border_radius", Unit::Vw),
                "fontsize" => ("font_size", Unit::Vh),
                "gap" => ("gap", Unit::Vw),
                "padding" => ("padding", Unit::Vw),
                "fontcolor" | "color" => {
                    match color(v) {
                        Some(x) => fg = Some(x),
                        None => warn(t, format!("invalid color in {}='{}'", c, v)),
                    }
                    continue;
                }
                "background" | "backgroundcolor" | "bgcolor" | "bg" => {
                    match color(v) {
                        Some(x) => bg = Some(x),
                        None => warn(t, format!("invalid color in {}='{}'", c, v)),
                    }
                    continue;
                }
                "textalign" | "align" => {
                    align = Some(line(v));
                    continue;
                }
                "direction" | "flexdirection" => {
                    extras.push(("flex_direction".into(), line(v)));
                    continue;
                }
                "layer" => {
                    extras.push(("layer".into(), line(v)));
                    continue;
                }
                _ => {
                    warn(t, format!("styleatt.{} ignored", c));
                    continue;
                }
            };
            match measure(v, unit) {
                Some(x) => {
                    measures.insert(name, x);
                }
                None => warn(t, format!("invalid measure in {}='{}'", c, v)),
            }
        }
    }

    // ---- scriptatt: events
    let mut actions: Vec<(String, String)> = Vec::new();
    if let Some(g) = e.group("scriptatt") {
        for (c, v) in g {
            let event = key(c);
            if ACCEPTED_EVENTS.contains(&event.as_str()) {
                actions.push((event, line(v)));
            } else {
                warn(t, format!("scriptatt.{} ignored", c));
            }
        }
    }

    // ---- adaptatt: adaptation properties. The author may replace the
    // preset with core.adaptatt { .adaptation = "LeftAdaptation,StackAdaptation" }.
    let mut adaptation: Vec<String> = default_adaptation(&kind).iter().map(|v| v.to_string()).collect();
    if let Some(g) = e.group("adaptatt") {
        for (c, v) in g {
            match key(c).as_str() {
                "adaptation" | "properties" | "property" => {
                    adaptation.clear();
                    for name in v.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()) {
                        if ADAPTATION_PROPERTIES.contains(&name) {
                            adaptation.push(name.to_string());
                        } else {
                            warn(t, format!("unknown adaptation property '{}'", name));
                        }
                    }
                }
                "priority" => lines.push(("adaptation_priority".into(), line(v))),
                _ => warn(t, format!("adaptatt.{} ignored", c)),
            }
        }
    }
    if !adaptation.is_empty() {
        lines.push(("adaptation".into(), adaptation.join(",")));
    }

    // ---- inputatt: input capabilities. The author declares what the
    // element needs (core.inputatt { .requires_keyboard = true }); the
    // frontend key is requires_keyboard=true/false. This is a capability,
    // not a device rule, and stays separate from adaptation=KeyboardAdaptation.
    if let Some(g) = e.group("inputatt") {
        for (c, v) in g {
            match key(c).as_str() {
                "requireskeyboard" => {
                    match v.trim().to_ascii_lowercase().as_str() {
                        "true" | "1" | "yes" => {
                            lines.push(("requires_keyboard".into(), "true".into()))
                        }
                        "false" | "0" | "no" => {
                            lines.push(("requires_keyboard".into(), "false".into()))
                        }
                        _ => warn(
                            t,
                            format!("invalid boolean in inputatt.{}='{}'", c, v),
                        ),
                    }
                }
                _ => warn(t, format!("inputatt.{} ignored", c)),
            }
        }
    }

    // ---- dockatt
    if let Some(g) = e.group("dockatt") {
        for (c, v) in g {
            let k = key(c);
            let k = if k.starts_with("dock") { k } else { format!("dock_{}", k) };
            lines.push((k, line(v)));
        }
    }

    // ---- writing
    let out = &mut t.vulkan;
    out.push_str(&format!("[ELEMENT_{}]\n", index));
    out.push_str(&format!("tag={}\nid={}\n", tag, line(&e.id)));
    if !label.is_empty() {
        out.push_str(&format!("label={}\n", label));
    }
    if let Some(p) = parent {
        out.push_str(&format!("parent_index={}\n", p));
    }
    for k in ["left", "top", "width", "height", "border_radius", "font_size", "gap", "padding"] {
        if let Some(v) = measures.get(k) {
            out.push_str(&format!("{}={}\n", k, v));
        }
    }
    if let Some(c) = fg {
        out.push_str(&format!("fg_rgba={}\n", color_text(c)));
    }
    if let Some(c) = bg {
        out.push_str(&format!("bg_rgba={}\n", color_text(c)));
    }
    if let Some(a) = align {
        out.push_str(&format!("text_align={}\n", a));
    }
    for (k, v) in extras.iter().chain(lines.iter()) {
        out.push_str(&format!("{}={}\n", k, v));
    }
    let mut engine_written = false;
    for (event, action) in &actions {
        out.push_str(&format!("{}={}\n", event, action));
        if !engine_written && (action.starts_with("layer:") || action.starts_with("timeline:")) {
            out.push_str(&format!("engine_action={}\n", action));
            engine_written = true;
        }
        t.events.push((e.id.clone(), event.clone(), action.clone()));
    }
    out.push('\n');
}

/// Translates WolfStorm elements (neutral list, parent before children) into the two
/// frontend files. `input_warnings` are the warnings reading already produced.
pub fn translate(nodes: &[Node], input_warnings: &[String]) -> Translation {
    let mut t = Translation::default();
    t.warnings.extend(input_warnings.iter().cloned());
    t.vulkan.push_str("# FrontEnd_Vulkan.txt — generated by DogRock from WolfStorm\n");

    let mut seen: Vec<&str> = Vec::new();
    for (index, (kind, id, parent, groups)) in nodes.iter().enumerate() {
        if seen.contains(&id.as_str()) {
            t.warnings.push(format!("repeated id: '{}'", id));
        }
        seen.push(id);
        let e = Element { kind: kind.clone(), id: id.clone(), groups: groups.clone() };
        generate_element(&e, index, *parent, &mut t);
    }

    t.wayland.push_str("# FrontEnd_Wayland.txt — generated by DogRock from WolfStorm\n[EVENTS]\n");
    for (id, event, action) in &t.events {
        t.wayland.push_str(&format!("{}.{} = {}\n", id, event, action));
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(kind: &str, id: &str, groups: Vec<(String, Vec<(String, String)>)>) -> Node {
        (kind.to_string(), id.to_string(), None, groups)
    }

    #[test]
    fn inputatt_requires_keyboard_reaches_the_frontend() {
        let nodes = vec![node(
            "Input",
            "search_field",
            vec![(
                "inputatt".to_string(),
                vec![("requires_keyboard".to_string(), "true".to_string())],
            )],
        )];
        let t = translate(&nodes, &[]);
        assert!(t.vulkan.contains("requires_keyboard=true\n"), "{}", t.vulkan);
        assert!(t.warnings.is_empty(), "{:?}", t.warnings);
    }

    #[test]
    fn inputatt_explicit_false_and_invalid_value() {
        let nodes = vec![
            node(
                "Input",
                "optional_field",
                vec![(
                    "inputatt".to_string(),
                    vec![("requires-keyboard".to_string(), "false".to_string())],
                )],
            ),
            node(
                "Input",
                "broken_field",
                vec![(
                    "inputatt".to_string(),
                    vec![("requires_keyboard".to_string(), "maybe".to_string())],
                )],
            ),
        ];
        let t = translate(&nodes, &[]);
        assert!(t.vulkan.contains("requires_keyboard=false\n"), "{}", t.vulkan);
        assert_eq!(t.vulkan.matches("requires_keyboard=").count(), 1);
        assert_eq!(t.warnings.len(), 1, "{:?}", t.warnings);
    }
}
