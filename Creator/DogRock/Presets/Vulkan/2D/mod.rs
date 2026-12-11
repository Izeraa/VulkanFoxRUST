//! Presets Vulkan 2D disponíveis do DogRock.
//!
//! O diretório ainda não contém um preset individual para cada tipo WolfStorm. Os tipos
//! implementados têm emissores próprios; os demais usam a serialização comum, preservando
//! o tipo HTML informado ou usando o nome-base do elemento quando conhecido.

use crate::elements::Element;

#[path = "Comum.rs"]
pub mod comum;
#[path = "BodyApi.rs"]
mod body_api;
#[path = "Button.rs"]
mod button;
#[path = "DockPanel.rs"]
mod dock_panel;
#[path = "Fullscreen.rs"]
mod fullscreen;
#[path = "FullscreenApi.rs"]
mod fullscreen_api;
#[path = "Slider.rs"]
mod slider;

fn tag_base(elemento: &Element) -> &'static str {
    match elemento {
        Element::Window(_) => "window",
        Element::Head(_) => "head",
        Element::Foot(_) => "foot",
        Element::Body(_) => "body",
        Element::BodyApi(_) => "bodyapi",
        Element::Fullscreen(_) => "fullscreen",
        Element::FullscreenApi(_) => "fullscreenapi",
        Element::Sidebar(_) => "sidebar",
        Element::DivBox(_) => "divbox",
        Element::GroupBox(_) => "groupbox",
        Element::Form(_) => "form",
        Element::ScrollArea(_) => "scrollarea",
        Element::Splitter(_) => "splitter",
        Element::SplitView(_) => "splitview",
        Element::Tabs(_) => "tabs",
        Element::TabPage(_) => "tabpage",
        Element::Accordion(_) => "accordion",
        Element::AccordionItem(_) => "accordionitem",
        Element::Dropdown(_) => "dropdown",
        Element::Hamburger(_) => "hamburger",
        Element::Dialog(_) => "dialog",
        Element::Popup(_) => "popup",
        Element::Text(_) => "text",
        Element::Message(_) => "message",
        Element::Label(_) => "label",
        Element::Link(_) => "link",
        Element::Icon(_) => "icon",
        Element::Separator(_) => "separator",
        Element::Spacer(_) => "spacer",
        Element::Tooltip(_) => "tooltip",
        Element::Toast(_) => "toast",
        Element::Button(_) => "button",
        Element::Input(_) => "input",
        Element::SearchBox(_) => "searchbox",
        Element::TextArea(_) => "textarea",
        Element::Editor(_) => "editor",
        Element::Checkbox(_) => "checkbox",
        Element::RadioButton(_) => "radiobutton",
        Element::Toggle(_) => "toggle",
        Element::Slider(_) => "slider",
        Element::Spinner(_) => "spinner",
        Element::Select(_) => "select",
        Element::SelectOption(_) => "option",
        Element::Progress(_) => "progress",
        Element::LoadingIndicator(_) => "loading",
        Element::Knob(_) => "knob",
        Element::ColorPicker(_) => "colorpicker",
        Element::DatePicker(_) => "datepicker",
        Element::FileInput(_) => "fileinput",
        Element::ScrollBar(_) => "scrollbar",
        Element::Image(_) => "image",
        Element::Video(_) => "video",
        Element::Audio(_) => "audio",
        Element::Waveform(_) => "waveform",
        Element::AudioMeter(_) => "audiometer",
        Element::Chart(_) => "chart",
        Element::Histogram(_) => "histogram",
        Element::List(_) => "list",
        Element::ListItem(_) => "listitem",
        Element::TreeView(_) => "treeview",
        Element::TreeItem(_) => "treeitem",
        Element::Table(_) => "table",
        Element::TableCaption(_) => "tablecaption",
        Element::TableColumnGroup(_) => "tablecolumngroup",
        Element::TableColumn(_) => "tablecolumn",
        Element::TableHead(_) => "tablehead",
        Element::TableBody(_) => "tablebody",
        Element::TableFoot(_) => "tablefoot",
        Element::TableRow(_) => "tablerow",
        Element::TableHeaderCell(_) => "tableheadercell",
        Element::TableCell(_) => "tablecell",
        Element::MenuBar(_) => "menubar",
        Element::Menu(_) => "menu",
        Element::MenuItem(_) => "menuitem",
        Element::MenuItemSeparator(_) => "menuseparator",
        Element::ContextMenu(_) => "contextmenu",
        Element::Toolbar(_) => "toolbar",
        Element::StatusBar(_) => "statusbar",
        Element::StatusBarSlot(_) => "statusbarslot",
        Element::Workspace(_) => "workspace",
        Element::DockArea(_) => "dockarea",
        Element::DockPanel(_) => "dockpanel",
        Element::SpecialDock(_) => "specialdock",
        Element::Canvas(_) => "canvas",
        Element::Viewport(_) => "viewport",
        Element::Ruler(_) => "ruler",
        Element::Guide(_) => "guide",
        Element::Navigator(_) => "navigator",
        Element::Timeline(_) => "timeline",
        Element::TimelineTrack(_) => "timelinetrack",
        Element::TimelineClip(_) => "timelineclip",
        Element::TimelineKeyframe(_) => "timelinekeyframe",
        Element::PropertyInspector(_) => "propertyinspector",
        Element::PropertyGrid(_) => "propertygrid",
        Element::PropertyRow(_) => "propertyrow",
        Element::LayerList(_) => "layerlist",
        Element::LayerItem(_) => "layeritem",
        Element::HistoryList(_) => "historylist",
        Element::AssetBrowser(_) => "assetbrowser",
        Element::Console(_) => "console",
        Element::NodeEditor(_) => "nodeeditor",
        Element::ColorSwatches(_) => "colorswatches",
        Element::GradientEditor(_) => "gradienteditor",
        Element::CurveEditor(_) => "curveeditor",
        Element::DropZone(_) => "dropzone",
    }
}

/// Gera o bloco Vulkan do elemento usando preset específico quando disponível.
pub fn gerar(elemento: &Element) -> String {
    match elemento {
        Element::BodyApi(e) => body_api::gerar(e),
        Element::Fullscreen(e) => fullscreen::gerar(e),
        Element::FullscreenApi(e) => fullscreen_api::gerar(e),
        Element::Button(e) => button::gerar(e),
        Element::Slider(e) => slider::gerar(e),
        Element::DockPanel(e) => dock_panel::gerar(e),
        _ => {
            let core = elemento.core();
            let custom = core.html.r#type.trim();
            let tag = if custom.is_empty() { tag_base(elemento) } else { custom };
            comum::escrever_base(tag, core, &comum::SEM_PADROES)
        }
    }
}
