//! Script3DAttributes3D: grupos de atributos dos elementos 3D.
//!
//! Cada grupo representa uma responsabilidade distinta:
//! - TransformAttributes: estado espacial (posição, rotação e escala).
//! - Movement: parâmetros usados pelos sistemas de movimento.
//! - AnimationAttributes: estado e configuração da animação.
//!
//! Os grupos ficam reunidos em Core3D. Os comandos da DSL, como
//! `alice.movement.movex(0.5)m`, continuam catalogados separadamente:
//! atributos descrevem o elemento; comandos descrevem o que fazer com ele.

/// Estado espacial do elemento: posição, rotação e escala.
///
/// Exemplo conceitual: `core.transformatt`.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformAttributes {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw_deg: f64,
    pub pitch_deg: f64,
    pub roll_deg: f64,
    pub scale: f64,
}

impl Default for TransformAttributes {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            roll_deg: 0.0,
            scale: 1.0,
        }
    }
}

/// Parâmetros do comportamento de movimento.
///
/// Este grupo não guarda a posição atual do elemento — isso pertence a
/// `TransformAttributes`. Ele reúne os parâmetros que um sistema de
/// movimento poderá consultar ao executar comandos como `movex` e
/// `moveTo`.
///
/// Os valores iniciais são neutros e podem ser refinados quando a
/// especificação física/mecânica do FoxHat for definida.
#[derive(Debug, Clone, PartialEq)]
pub struct Movement {
    /// Multiplicador de velocidade padrão.
    pub speed: f64,
    /// Aceleração padrão.
    pub acceleration: f64,
    /// Limite de velocidade.
    pub max_speed: f64,
}

impl Default for Movement {
    fn default() -> Self {
        Self {
            speed: 1.0,
            acceleration: 1.0,
            max_speed:  f64::MAX,
        }
    }
}

/// Estado e configuração da animação.
///
/// Exemplo conceitual: `core.animationatt`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationAttributes {
    pub clip: String,
    pub looping: bool,
    pub speed: f64,
}

/// Conjunto de grupos de atributos compartilhado pelos elementos 3D.
///
/// Cada grupo mantém sua responsabilidade própria; novos grupos podem
/// ser acrescentados aqui sem misturar movimento, geometria e animação.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Core3D {
    pub transform: TransformAttributes,
    pub movement: Movement,
    pub animation: AnimationAttributes,
}
