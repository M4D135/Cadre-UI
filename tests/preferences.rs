use cadre_ui::preferences::*;
fn registre() -> Registre {
    let sections = vec!["liste".into(), "fiche".into(), "depot".into()];
    Registre {
        onglets: sections.clone(),
        volets: sections,
        groupes: vec!["parc".into(), "analyse".into()],
        colonnes: [(
            "inventaire".to_owned(),
            vec!["nom".into(), "etat".into(), "agent".into()],
        )]
        .into(),
    }
}
#[test]
fn conserver_les_reglages_seuls() {
    let r = registre();
    let mut p = Preferences::lire(
        r#"{"largeur":320,"sombre":true,"onglets":["depot","liste"],"separation":615}"#,
        &r,
    )
    .unwrap();
    p.epingles.insert("fiche".into());
    p.tableaux
        .get_mut("inventaire")
        .unwrap()
        .masquees
        .insert("etat".into());
    p.verifier(&r);
    let sauvegarde = p.enregistrer(&r).unwrap();
    assert_eq!(Preferences::lire(&sauvegarde, &r), Some(p.clone()));
    assert_eq!(p.onglets, ["fiche", "depot", "liste"]);
    assert!(p.sombre);
    assert_eq!(p.largeur, 320);
    assert_eq!(p.separation, 615);
}
#[test]
fn filtrer_les_cles_apres_un_changement_de_droits() {
    let mut p=Preferences::lire(r#"{"fermes":["liste","fiche","depot"],"onglets":["depot","depot","inconnu"],"tableaux":{"inventaire":{"masquees":["nom","agent","prive"],"largeurs":{"agent":5000,"autre":200}}}}"#,&registre()).unwrap();
    let mut r = registre();
    r.onglets.pop();
    r.volets.pop();
    p.verifier(&r);
    let s = p.enregistrer(&r).unwrap();
    for cle in ["depot", "inconnu", "prive", "autre"] {
        assert!(!s.contains(cle))
    }
    assert!(!p.fermes.contains("liste"));
    let c = &p.tableaux["inventaire"];
    assert_eq!(c.largeurs["agent"], 720);
    assert!(!c.masquees.contains("nom"));
    assert!(c.masquees.contains("agent"))
}
#[test]
fn refuser_les_donnees_etrangeres_et_borner_la_geometrie() {
    let r = registre();
    for texte in ["{", r#"{"contenu":"exemple"}"#, &" ".repeat(65537)] {
        assert!(Preferences::lire(texte, &r).is_none())
    }
    let p = Preferences::lire(
        r#"{"hauteur":0,"separation":990,"largeur":900,"arbre":10,"disposition":200}"#,
        &r,
    )
    .unwrap();
    assert_eq!(
        (p.hauteur, p.separation, p.largeur, p.arbre, p.disposition),
        (180, 820, 440, 84, 6)
    )
}
#[test]
fn les_permutations_preservent_les_onglets() {
    let mut r = registre();
    for _ in 0..30 {
        deplacer(&mut r.onglets, "liste", usize::MAX);
        deplacer(&mut r.onglets, "fiche", 1);
        deplacer(&mut r.onglets, "liste", 0);
        deplacer(&mut r.onglets, "fiche", 1)
    }
    assert_eq!(r.onglets, r.volets)
}
#[test]
fn deplacer_ne_change_pas_les_epingles() {
    let r = registre();
    let mut p = Preferences::lire(r#"{"epingles":["liste"],"ligne":900}"#, &r).unwrap();
    assert_eq!(p.ligne, 56);
    p.inserer("depot", 0);
    p.verifier(&r);
    assert_eq!(p.onglets, ["liste", "depot", "fiche"]);
    assert!(!p.epingles.contains("depot"));
    let mut actif = String::from("liste");
    p.geste(&mut actif, &[], cadre_ui::Geste::Epingler("depot"))
        .unwrap();
    p.inserer("depot", 0);
    assert_eq!(p.onglets, ["depot", "liste", "fiche"]);
    assert!(p.epingles.contains("depot"));
    p.geste(&mut actif, &[], cadre_ui::Geste::Epingler("depot"))
        .unwrap();
    p.inserer("depot", 2);
    p.verifier(&r);
    assert_eq!(p.onglets, r.onglets);
    assert_eq!(p.epingles.len(), 1);
    p.inserer("absent", 0);
    assert_eq!(p.epingles.len(), 1);
}
