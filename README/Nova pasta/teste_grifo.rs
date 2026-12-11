pub fn somar(a: i32, b: i32) -> i32 {
    a + b
}

pub fn multiplicar(a: i32, b: i32) -> i32 {
    a * b
}

pub fn dividir(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}
