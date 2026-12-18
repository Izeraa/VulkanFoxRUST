//! EagleHeartSettings: as configurações do EagleHeart.
//!
//! O jogo vai transformando peças 3D em PNG ou SVG em camadas
//! enquanto roda, e fica progressivamente mais leve. Este módulo é
//! o backend que decide isso: se transforma, o que transforma,
//! em que formato, a partir de qual fonte (OwnProgram, API do
//! Blender ou o MCP do Blender do projeto) e onde guarda o
//! resultado (na pasta do sujeito no Filebox).
//!
//! Não é do Hamster: o Hamster só compõe as camadas prontas. Quem
//! decide e registra é o EagleHeart. Nas configurações do jogo
//! (Screen 1) a pessoa pode desligar tudo e renderizar 3D sempre.

// ═══════════════════════════════════════════════════════════════════
// Formato da camada registrada
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerFormat {
    /// Vetor em camadas nomeadas: troca sorriso/iluminação por layer.
    Svg,
    /// Imagem pronta: compõe mais rápido, não separa camadas.
    Png,
    /// SVG quando o modelo tem grupos nomeados, PNG quando não tem.
    Auto,
}

// ═══════════════════════════════════════════════════════════════════
// Fonte da transformação
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BakeSource {
    /// O visualizador próprio (OwnProgram) registra os SVG.
    OwnProgram,
    /// A API do Blender (Python) renderiza e exporta.
    BlenderApi,
    /// O MCP do Blender do projeto (Creator/RustBlenderMcp).
    BlenderMcp,
    /// O próprio jogo, enquanto roda, peça por peça.
    InGame,
}

// ═══════════════════════════════════════════════════════════════════
// Quando transformar
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BakeMoment {
    /// Antes do jogo abrir, tudo de uma vez.
    BeforePlay,
    /// Durante o jogo, um pouco por quadro: fica leve aos poucos.
    Progressive,
    /// Só quando a peça aparece na tela pela primeira vez.
    OnFirstSight,
    /// Nunca: renderiza 3D sempre (a opção de desligar).
    Never,
}

// ═══════════════════════════════════════════════════════════════════
// As configurações
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct EagleHeartSettings {
    // ── Ligar e desligar ──────────────────────────────────────────
    /// A opção das configurações (Screen 1): desligado, nada é
    /// transformado e o jogo renderiza 3D sempre.
    pub enabled: bool,
    pub moment: BakeMoment,
    pub format: LayerFormat,
    pub source: BakeSource,

    // ── Ritmo da transformação progressiva ────────────────────────
    /// Peças transformadas por quadro, para não travar o jogo.
    pub pieces_per_frame: usize,
    /// Orçamento de tempo por quadro, em milissegundos.
    pub budget_ms_per_frame: u64,
    /// Espera antes de começar, para o jogo abrir leve primeiro.
    pub start_delay_seconds: u64,
    /// Só transforma com o jogo parado ou em menu.
    pub only_when_idle: bool,

    // ── O que transformar ─────────────────────────────────────────
    pub bake_characters: bool,
    pub bake_scenario: bool,
    pub bake_animations: bool,
    pub bake_expressions: bool,
    pub bake_lighting: bool,
    pub bake_shadows: bool,
    /// Peças menores que isto (em metros) nem valem a transformação.
    pub min_piece_size_m: f64,

    // ── Ângulos dos presets ───────────────────────────────────────
    /// Ângulos horizontais registrados (frente, lado, costas...).
    pub yaw_angles: Vec<f64>,
    /// Ângulos verticais registrados (de cima, de frente, de baixo).
    pub pitch_angles: Vec<f64>,
    /// Novo ângulo só registra se passar disto do ângulo guardado.
    pub angle_step_degrees: f64,

    // ── Animação ──────────────────────────────────────────────────
    /// Quadros por segundo registrados da animação.
    pub animation_fps: u32,
    /// Registra todos os quadros ou só os quadros-chave.
    pub keyframes_only: bool,

    // ── Qualidade da camada ───────────────────────────────────────
    pub png_width: u32,
    pub png_height: u32,
    /// Suaviza as bordas do PNG.
    pub antialias: bool,

    // ── Onde guardar ──────────────────────────────────────────────
    /// Guarda na pasta do sujeito no Filebox, ao lado do modelo.
    pub store_in_filebox: bool,
    /// Nome da subpasta das camadas dentro da pasta do sujeito.
    pub layers_folder: String,
    /// Reaproveita camada já registrada em vez de transformar de novo.
    pub reuse_registered: bool,
    /// Teto de espaço das camadas, em megabytes (0 = sem teto).
    pub cache_limit_mb: u64,

    // ── Blender ───────────────────────────────────────────────────
    /// Caminho do Blender para a API/MCP, quando a fonte pede.
    pub blender_path: String,
    /// Arquivo .blend de origem, quando a animação vem dele.
    pub blend_file: String,
}

impl Default for EagleHeartSettings {
    fn default() -> Self {
        EagleHeartSettings {
            enabled: true,
            moment: BakeMoment::Progressive,
            format: LayerFormat::Auto,
            source: BakeSource::OwnProgram,
            pieces_per_frame: 1,
            budget_ms_per_frame: 4,
            start_delay_seconds: 5,
            only_when_idle: false,
            bake_characters: true,
            bake_scenario: true,
            bake_animations: true,
            bake_expressions: true,
            bake_lighting: true,
            bake_shadows: true,
            min_piece_size_m: 0.05,
            yaw_angles: vec![0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0],
            pitch_angles: vec![0.0, 20.0],
            angle_step_degrees: 15.0,
            animation_fps: 24,
            keyframes_only: false,
            png_width: 512,
            png_height: 512,
            antialias: true,
            store_in_filebox: true,
            layers_folder: "Layers".to_string(),
            reuse_registered: true,
            cache_limit_mb: 0,
            blender_path: String::new(),
            blend_file: String::new(),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════
// A decisão do backend
// ═══════════════════════════════════════════════════════════════════

/// Uma peça do jogo candidata a virar camada.
#[derive(Debug, Clone)]
pub struct Piece {
    pub subject: String,
    pub layer: String,
    pub size_m: f64,
    pub has_named_groups: bool,
    pub already_registered: bool,
}

impl EagleHeartSettings {
    /// Esta peça deve ser transformada agora?
    pub fn should_bake(&self, piece: &Piece) -> bool {
        if !self.enabled || self.moment == BakeMoment::Never {
            return false;
        }
        if piece.size_m < self.min_piece_size_m {
            return false;
        }
        if self.reuse_registered && piece.already_registered {
            return false;
        }
        true
    }

    /// Em que formato esta peça é registrada?
    pub fn format_for(&self, piece: &Piece) -> LayerFormat {
        match self.format {
            LayerFormat::Auto if piece.has_named_groups => LayerFormat::Svg,
            LayerFormat::Auto => LayerFormat::Png,
            other => other,
        }
    }

    /// Onde a camada desta peça fica guardada no Filebox.
    pub fn layer_path(&self, piece: &Piece, yaw: f64, pitch: f64) -> String {
        let extension = match self.format_for(piece) {
            LayerFormat::Svg => "svg",
            _ => "png",
        };
        format!(
            "{}/{}/{}_yaw{}_pitch{}.{}",
            piece.subject, self.layers_folder, piece.layer, yaw as i64, pitch as i64, extension
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alice() -> Piece {
        Piece {
            subject: "alice".to_string(),
            layer: "body".to_string(),
            size_m: 1.6,
            has_named_groups: true,
            already_registered: false,
        }
    }

    #[test]
    fn desligado_nunca_transforma() {
        let settings = EagleHeartSettings { enabled: false, ..Default::default() };
        assert!(!settings.should_bake(&alice()));
    }

    #[test]
    fn auto_com_grupos_nomeados_vira_svg() {
        let settings = EagleHeartSettings::default();
        assert_eq!(settings.format_for(&alice()), LayerFormat::Svg);
        assert_eq!(settings.layer_path(&alice(), 30.0, 20.0), "alice/Layers/body_yaw30_pitch20.svg");
    }

    #[test]
    fn camada_registrada_e_reaproveitada() {
        let settings = EagleHeartSettings::default();
        let mut piece = alice();
        piece.already_registered = true;
        assert!(!settings.should_bake(&piece));
    }
}
