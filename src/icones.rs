//! Tracés de la barre d’onglets publique de WAPTEXT, en unités du repère 24 × 24.
pub const DETACHER: &str = "M14 3H21V10M21 3L11 13M10 5H4V20H19V14";
pub const REUNIR: &str = "M9 9H21V21H9ZM15 5V3H3V15H5";
pub const REPARTIR: &str = "M3 4H21V20H3ZM9 4V20M16 9L13 12 16 15";
pub const EPINGLE: &str =
    "M12 3.5L14.6 8.9L20.5 9.7L16.2 13.8L17.3 19.7L12 16.8L6.7 19.7L7.8 13.8L3.5 9.7L9.4 8.9Z";
pub const FERMER: &str = "M5 5L19 19M5 19L19 5";
pub const ANNULER: &str = "M3 4V10H9M3 10A9 9 0 1 1 5 18M12 7V12L16 14";
pub const LISTE: &str = "M4 5H5M4 12H5M4 19H5M9 5H21M9 12H21M9 19H21";
pub(crate) fn svg(d: &str) -> String {
    format!(r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="{d}"></path></svg>"#)
}
pub fn bouton(action: &str) -> Option<String> {
    let d = match action {
        "detacher" | "activer" | "reprendre" => DETACHER,
        "rassembler" | "reunir" => REUNIR,
        "placer" | "affichage" => REPARTIR,
        "epingle" => EPINGLE,
        "fermer" | "oublier" => FERMER,
        "annuler" | "memoriser" => ANNULER,
        "onglets" | "groupes" | "inventaire" | "depot" => LISTE,
        _ => return None,
    };
    Some(svg(d))
}
#[test]
fn les_trois_commandes_restent_distinctes() {
    for (action, trace) in [
        ("detacher", DETACHER),
        ("reunir", REUNIR),
        ("placer", REPARTIR),
    ] {
        let s = bouton(action).unwrap();
        assert!(s.contains(trace) && s.contains("0 0 24 24") && s.contains("aria-hidden"));
        assert_eq!(
            [DETACHER, REUNIR, REPARTIR]
                .iter()
                .filter(|d| s.contains(**d))
                .count(),
            1
        );
    }
    assert!(bouton("inconnue").is_none())
}
