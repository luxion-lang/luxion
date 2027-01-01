/// Rust normal: lo que sea `pub fn` con números se puede llamar desde Luxion.
pub fn sumar(a: f64, b: f64) -> f64 { a + b }

pub fn es_primo(n: u64) -> bool { n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0) }

pub fn cuantos_primos(hasta: u64) -> u64 { (0..=hasta).filter(|n| es_primo(*n)).count() as u64 }
