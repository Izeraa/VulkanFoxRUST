//! LeopardSkateTypes: tipos e unidades das três lógicas.
//!
//! A biblioteca de especificações guarda o vocabulário comum:
//! unidades escritas coladas no número, como `movex(0.5)m`.

pub const UNITS: &[&str] = &["m", "cm", "deg", "s", "ms", "m/s", "m/s2"];

pub fn is_unit(text: &str) -> bool {
    UNITS.contains(&text)
}
