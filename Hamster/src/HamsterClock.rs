//! Hamster — relógio de passo fixo (sem dependências). Portado de Hamster_Clock.h.
//!
//! Dois modos:
//! 1) TEMPO REAL (jogo/tela): `advance(dt_real_s)` devolve quantos passos fixos de 1/fps
//!    rodar neste quadro (acumulador). Limita a `CLOCK_MAX_STEPS` por chamada, para não
//!    travar depois de uma pausa longa.
//! 2) CAPTURA (foto/vídeo): `capture_step()` avança EXATAMENTE 1 quadro, sem olhar o
//!    relógio. O tempo da animação é frame/fps (sem acumular erro), então o resultado
//!    é o mesmo em qualquer máquina.

/// Máximo de passos por chamada de `advance`
pub const CLOCK_MAX_STEPS: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    /// Quadros por segundo (ex.: 24, 30, 60)
    pub fps: u32,
    /// 1.0 / fps
    pub step_s: f64,
    /// Quadros já avançados
    pub frame: u64,
    /// Acumulador (modo tempo real)
    pub acc_s: f64,
}

impl Clock {
    /// fps = 0 vira 30
    pub fn new(fps: u32) -> Self {
        let fps = if fps == 0 { 30 } else { fps };
        Clock {
            fps,
            step_s: 1.0 / fps as f64,
            frame: 0,
            acc_s: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.frame = 0;
        self.acc_s = 0.0;
    }

    /// Tempo da animação em segundos: frame / fps (exato, sem deriva)
    pub fn time(&self) -> f64 {
        self.frame as f64 / self.fps as f64
    }

    /// Modo captura: avança exatamente 1 quadro
    pub fn capture_step(&mut self) {
        self.frame += 1;
    }

    /// Modo tempo real: soma o tempo real e devolve quantos passos rodar (0..=MAX).
    /// Cada passo também avança `frame`. `dt_real_s` negativo é ignorado.
    pub fn advance(&mut self, dt_real_s: f64) -> u32 {
        if dt_real_s > 0.0 {
            self.acc_s += dt_real_s;
        }
        let mut steps = 0;
        while self.acc_s >= self.step_s && steps < CLOCK_MAX_STEPS {
            self.acc_s -= self.step_s;
            self.frame += 1;
            steps += 1;
        }
        if steps == CLOCK_MAX_STEPS && self.acc_s >= self.step_s {
            // descarta o atraso acumulado (pausa longa)
            self.acc_s = 0.0;
        }
        steps
    }
}

impl Default for Clock {
    fn default() -> Self {
        Clock::new(30)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fps_zero_vira_30() {
        assert_eq!(Clock::new(0).fps, 30);
    }

    #[test]
    fn captura_avanca_um_quadro_e_o_tempo_e_exato() {
        let mut c = Clock::new(30);
        for _ in 0..90 {
            c.capture_step();
        }
        assert_eq!(c.frame, 90);
        assert_eq!(c.time(), 3.0);
    }

    #[test]
    fn tempo_real_devolve_os_passos_fixos() {
        // fps 4 => passo de 0.25 s (valores exatos em ponto flutuante)
        let mut c = Clock::new(4);
        assert_eq!(c.advance(0.75), 3);
        assert_eq!(c.frame, 3);
        assert_eq!(c.advance(-1.0), 0);
    }

    #[test]
    fn pausa_longa_e_limitada_e_o_atraso_descartado() {
        let mut c = Clock::new(4);
        assert_eq!(c.advance(10.0), CLOCK_MAX_STEPS);
        assert_eq!(c.acc_s, 0.0);
    }
}
