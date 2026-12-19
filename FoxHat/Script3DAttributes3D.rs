//! Script3DAttributes3D: grupos de atributos dos elementos 3D.
//!
//! Cada grupo representa uma responsabilidade distinta:
//! - Vector e Angle: representação matemática de vetores 3D.
//! - TransformAttributes: estado espacial (posição, rotação e escala).
//! - Movement: parâmetros usados pelos sistemas de movimento.
//! - AnimationAttributes: estado e configuração da animação.
//!
//! Os grupos ficam reunidos em Core3D. Os comandos da DSL, como
//! `alice.movement.movex(0.5)m`, continuam catalogados separadamente:
//! atributos descrevem o elemento; comandos descrevem o que fazer com ele.

/// Orientação angular de um vetor no espaço 3D.
///
/// Convenção:
/// - `azimuth_deg`: ângulo no plano XY, medido a partir do eixo +X
///   em direção ao +Y.
/// - `elevation_deg`: inclinação a partir do plano XY em direção ao +Z.
///
/// Os ângulos usam graus. O sentido fica representado pela orientação
/// angular completa; por exemplo, 45° e 225° apontam para lados opostos
/// da mesma reta no plano XY.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Angle {
    pub azimuth_deg: f64,
    pub elevation_deg: f64,
}

impl Default for Angle {
    fn default() -> Self {
        Self {
            azimuth_deg: 0.0,
            elevation_deg: 0.0,
        }
    }
}

/// Vetor 3D representado por módulo e orientação angular.
///
/// As coordenadas cartesianas X, Y e Z são derivadas por `to_cartesian()`;
/// não são armazenadas como uma segunda representação independente.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector {
    /// Comprimento do vetor. Deve ser não negativo.
    pub magnitude: f64,
    pub angle: Angle,
}

impl Default for Vector {
    fn default() -> Self {
        Self {
            magnitude: 0.0,
            angle: Angle::default(),
        }
    }
}

impl Vector {
    /// Converte módulo e ângulos em coordenadas cartesianas (X, Y, Z).
    ///
    /// Azimute e elevação são armazenados em graus e convertidos para
    /// radianos apenas durante o cálculo.
    pub fn to_cartesian(self) -> (f64, f64, f64) {
        let azimuth = self.angle.azimuth_deg.to_radians();
        let elevation = self.angle.elevation_deg.to_radians();
        let horizontal = self.magnitude * elevation.cos();

        (
            horizontal * azimuth.cos(),
            horizontal * azimuth.sin(),
            self.magnitude * elevation.sin(),
        )
    }
}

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
            max_speed: f64::MAX,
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

#[cfg(test)]
mod tests {
    use super::{Angle, Vector};

    const EPSILON: f64 = 1e-10;

    #[test]
    fn vector_with_zero_angles_points_along_positive_x() {
        let vector = Vector {
            magnitude: 5.0,
            angle: Angle {
                azimuth_deg: 0.0,
                elevation_deg: 0.0,
            },
        };

        let (x, y, z) = vector.to_cartesian();
        assert!((x - 5.0).abs() < EPSILON);
        assert!(y.abs() < EPSILON);
        assert!(z.abs() < EPSILON);
    }

    #[test]
    fn vector_at_45_degrees_has_expected_xy_components() {
        let vector = Vector {
            magnitude: 1.0,
            angle: Angle {
                azimuth_deg: 45.0,
                elevation_deg: 0.0,
            },
        };

        let (x, y, z) = vector.to_cartesian();
        let expected = std::f64::consts::FRAC_1_SQRT_2;
        assert!((x - expected).abs() < EPSILON);
        assert!((y - expected).abs() < EPSILON);
        assert!(z.abs() < EPSILON);
    }

    #[test]
    fn opposite_azimuth_points_in_the_opposite_direction() {
        let vector = Vector {
            magnitude: 1.0,
            angle: Angle {
                azimuth_deg: 45.0,
                elevation_deg: 0.0,
            },
        };
        let opposite = Vector {
            angle: Angle {
                azimuth_deg: 225.0,
                elevation_deg: 0.0,
            },
            ..vector
        };

        let (x, y, _) = vector.to_cartesian();
        let (opposite_x, opposite_y, _) = opposite.to_cartesian();
        assert!((x + opposite_x).abs() < EPSILON);
        assert!((y + opposite_y).abs() < EPSILON);
    }

    #[test]
    fn elevation_points_toward_positive_z() {
        let vector = Vector {
            magnitude: 2.0,
            angle: Angle {
                azimuth_deg: 0.0,
                elevation_deg: 90.0,
            },
        };

        let (x, y, z) = vector.to_cartesian();
        assert!(x.abs() < EPSILON);
        assert!(y.abs() < EPSILON);
        assert!((z - 2.0).abs() < EPSILON);
    }
}
