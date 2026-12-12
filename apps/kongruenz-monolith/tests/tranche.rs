//! Story 0.3 : le binaire de la tranche démarre et ne monte que le noyau, les bus et l'associé.
#![allow(
    clippy::unwrap_used,
    reason = "cible de test : un échec de lancement est l'échec voulu"
)]

use std::process::Command;

/// @happy : le binaire démarre, sort à 0 et annonce ce qu'il monte.
#[test]
fn demarre_et_annonce_les_modules_montes() {
    let sortie = Command::new(env!("CARGO_BIN_EXE_kongruenz-monolith"))
        .output()
        .unwrap();
    assert!(sortie.status.success(), "le binaire doit sortir à 0");
    let texte = String::from_utf8(sortie.stdout).unwrap();
    let ligne = texte
        .lines()
        .find(|l| l.starts_with("modules montés : "))
        .expect("une ligne « modules montés : » est attendue");
    assert_eq!(ligne, "modules montés : noyau, bus, associe");
}
