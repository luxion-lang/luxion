//! SHA-256, PBKDF2 y llaves al azar, para guardar claves sin guardarlas.
pub fn sha256(m: &[u8]) -> [u8; 32] {
    let primos: Vec<u64> = (2..312).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).collect();
    // las constantes son la parte decimal de raíces de primos, sacadas con enteros
    let raiz = |p: u64, n: u32| -> u32 { let x = (p as u128) << (32 * n); let (mut a, mut b) = (0u128, 1u128 << 40); while b - a > 1 { let c = (a + b) / 2; if c.pow(n) <= x { a = c } else { b = c } } a as u32 };
    thread_local! { static K: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(vec![]) }; }
    K.with(|k| {
        let mut k = k.borrow_mut();
        if k.is_empty() { *k = primos.iter().take(64).map(|p| raiz(*p, 3)).chain(primos.iter().take(8).map(|p| raiz(*p, 2))).collect(); }
        let mut h: [u32; 8] = k[64..72].try_into().unwrap();
        let mut m2 = m.to_vec();
        m2.push(0x80);
        while m2.len() % 64 != 56 { m2.push(0); }
        m2.extend((m.len() as u64 * 8).to_be_bytes());
        for b in m2.chunks(64) {
            let mut w = [0u32; 64];
            for i in 0..16 { w[i] = u32::from_be_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()); }
            for i in 16..64 {
                let (a, c) = (w[i - 15], w[i - 2]);
                w[i] = w[i - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3)).wrapping_add(w[i - 7]).wrapping_add(c.rotate_right(17) ^ c.rotate_right(19) ^ (c >> 10));
            }
            let mut v = h;
            for i in 0..64 {
                let [a, b, c, _, e, f, g, x] = v;
                let t1 = x.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add((e & f) ^ (!e & g)).wrapping_add(k[i]).wrapping_add(w[i]);
                let t2 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add((a & b) ^ (a & c) ^ (b & c));
                v = [t1.wrapping_add(t2), a, b, c, v[3].wrapping_add(t1), e, f, g];
            }
            for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); }
        }
        let mut r = [0; 32];
        for i in 0..8 { r[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes()); }
        r
    })
}
fn hmac(k: &[u8], m: &[u8]) -> [u8; 32] {
    let mut b = [0u8; 64];
    if k.len() > 64 { b[..32].copy_from_slice(&sha256(k)) } else { b[..k.len()].copy_from_slice(k) }
    let de = |x: u8, m: &[u8]| { let mut v: Vec<u8> = b.iter().map(|c| c ^ x).collect(); v.extend(m); sha256(&v) };
    de(0x5c, &de(0x36, m))
}
pub fn pbkdf2(clave: &[u8], sal: &[u8], n: u32) -> [u8; 32] {
    let mut s = sal.to_vec(); s.extend([0, 0, 0, 1]);
    let mut u = hmac(clave, &s);
    let mut r = u;
    for _ in 1..n { u = hmac(clave, &u); for i in 0..32 { r[i] ^= u[i]; } }
    r
}
pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

/// 32 bytes impredecibles, de lo que ofrece el sistema.
pub fn azar() -> [u8; 32] {
    use std::hash::{BuildHasher, Hasher};
    let mut m = vec![];
    #[cfg(unix)] { use std::io::Read; if let Ok(mut f) = std::fs::File::open("/dev/urandom") { let mut b = [0; 32]; if f.read_exact(&mut b).is_ok() { m.extend(b); } } }
    // RandomState toma su semilla del sistema, una vez por hilo
    for _ in 0..4 { m.extend(std::thread::spawn(|| std::collections::hash_map::RandomState::new().build_hasher().finish()).join().unwrap_or(0).to_le_bytes()); }
    m.extend(format!("{:?}", std::time::SystemTime::now()).bytes());
    sha256(&m)
}
pub const VUELTAS: u32 = 60_000;
pub fn cifrar(clave: &str) -> String { let s = hex(&azar()[..16]); format!("{s}${}", hex(&pbkdf2(clave.as_bytes(), s.as_bytes(), VUELTAS))) }
pub fn coincide(clave: &str, cifrada: &str) -> bool {
    let Some((s, h)) = cifrada.split_once('$') else { return false };
    let x = hex(&pbkdf2(clave.as_bytes(), s.as_bytes(), VUELTAS));
    x.len() == h.len() && x.bytes().zip(h.bytes()).fold(0, |a, (b, c)| a | (b ^ c)) == 0
}
