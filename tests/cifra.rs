use luxion::cifra::*;
#[test] fn conocidos() {
    assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(hex(&sha256(&[b'a'; 200])), hex(&sha256(&[b'a'; 200])));
    assert_eq!(hex(&pbkdf2(b"password", b"salt", 4096)), "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a");
    let c = cifrar("ñandú"); assert!(coincide("ñandú", &c) && !coincide("nandu", &c) && !coincide("", "") && cifrar("a") != cifrar("a"));
}
#[test] fn calendario() {
    let f = |ms, z| luxion::afuera::armada(ms, z, true);
    assert!(f(0, 0).contains("\"1/1/1970\"") && f(0, 0).contains("jueves"));
    assert!(f(951782400000, 0).contains("\"29/2/2000\"") && f(951782400000, 0).contains("martes"));
    assert!(f(0, -300).contains("\"31/12/1969\"") && f(0, -300).contains("\"19:00\""));
}
