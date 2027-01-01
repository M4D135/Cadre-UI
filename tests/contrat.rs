use cadre_ui::{emath as e, Disposition as D, Espace, Geste::*, Refus, Section, Tableau};
const P: &[Section] = &[
    Section::new("a", "Inventaire", "Parc"),
    Section::new("b", "Dépôt", "Paquets"),
    Section::new("c", "Fiche", "Parc"),
    Section::new("d", "Suivi", "Parc"),
    Section::new("x", "Accès", "Profil").sensible(),
];

#[test]
fn identifiants_uniques() {
    assert!(Espace::new(&[]).is_err());
    assert!(Espace::new(&[P[0], P[0]]).is_err());
    let mut w = Espace::new(P).unwrap();
    assert_eq!(w.appliquer(Ouvrir("inconnu")), Err(Refus::Inconnue));
    assert_eq!(w.appliquer(Detacher("inconnu")), Err(Refus::Inconnue));
    assert_eq!(w.appliquer(Detacher("x")), Err(Refus::Protegee));
    w.appliquer(Ouvrir("x")).unwrap();
    assert_eq!(w.appliquer(Repartir(D::Gauche)), Err(Refus::Protegee));
    assert_eq!(w.volets(), ["x"]);
}
#[test]
fn epingles_et_fermetures() {
    let mut w = Espace::new(P).unwrap();
    assert_eq!(w.appliquer(Fermer("a")), Err(Refus::Protegee));
    w.appliquer(Epingler("d")).unwrap();
    w.appliquer(Inserer("c", 0)).unwrap();
    assert_eq!(w.onglets(), ["a", "d", "c", "b", "x"]);
    w.appliquer(Fermer("b")).unwrap();
    w.appliquer(Ouvrir("b")).unwrap();
    assert_eq!(w.actif(), "b");
    let mut seul = Espace::new(&P[..1]).unwrap();
    seul.appliquer(Detacher("a")).unwrap();
    assert_eq!(seul.onglets(), ["a"]);
    assert!(seul.volets().is_empty());
    seul.appliquer(Reunir).unwrap();
    assert_eq!(seul.volets(), ["a"]);
}
#[test]
fn barre_complete_et_destination_meme_sans_volet() {
    use cadre_ui::Destination::*;
    let mut w = Espace::new(&P[..4]).unwrap();
    for id in ["c", "d", "a", "b"] {
        w.appliquer(Detacher(id)).unwrap();
        assert_eq!(w.onglets(), ["a", "b", "c", "d"]);
        assert!(w.volets().iter().all(|v| !w.fenetres().contains(v)));
    }
    for id in ["b", "c", "c", "d", "a"] {
        assert_eq!(w.activer(id), Ok(Fenetre(id)));
    }
    assert!(w.volets().is_empty());
    assert_eq!(w.appliquer(Repartir(D::Gauche)), Err(Refus::Indisponible));
    w.confirmation(true);
    assert_eq!(w.activer("d"), Err(Refus::Confirmation));
    w.confirmation(false);
    w.appliquer(Inserer("c", 1)).unwrap();
    w.appliquer(Rattacher("d", 3)).unwrap();
    assert_eq!(w.activer("d"), Ok(Bureau));
    assert_eq!(w.fenetres(), ["c", "a", "b"]);
    assert_eq!(w.volets(), ["d"]);
    w.appliquer(Reunir).unwrap();
    assert_eq!(w.onglets(), ["a", "c", "b", "d"]);
    assert!(w.fenetres().is_empty());
    w.appliquer(Annuler).unwrap();
    assert_eq!(w.volets(), ["d"]);
}
#[test]
fn toutes_les_dispositions_sur_ecrans_pairs_et_impairs() {
    for (d, _) in D::MENU {
        for (l, h) in [
            (1920., 1080.),
            (1366., 768.),
            (1280., 1024.),
            (900., 615.),
            (781., 511.),
        ] {
            let r = e::Rect::from_min_size(e::pos2(-140., 18.), e::vec2(l, h));
            let cases = d.cases(r);
            assert_eq!(cases.len(), d.nombre());
            let mut aire = 0.;
            for (i, c) in cases.iter().enumerate() {
                assert!(r.contains_rect(*c) && c.is_positive());
                for p in &cases[..i] {
                    assert!(!c.intersect(*p).is_positive())
                }
                aire += c.area();
            }
            assert!((aire - r.area()).abs() < 1.);
        }
    }
}
#[test]
fn trente_cycles_sans_perte_ou_duplication() {
    let mut w = Espace::new(P).unwrap();
    for _ in 0..30 {
        w.appliquer(Repartir(D::Quarts)).unwrap();
        assert_eq!(w.volets(), ["a", "b", "c", "d"]);
        w.appliquer(Ouvrir("b")).unwrap();
        w.appliquer(Repartir(D::DeuxTiers)).unwrap();
        w.appliquer(Annuler).unwrap();
        assert_eq!(w.volets(), ["a", "b", "c", "d"]);
        w.appliquer(Detacher("b")).unwrap();
        w.appliquer(Detacher("c")).unwrap();
        assert_eq!(w.fenetres(), ["b", "c"]);
        assert_eq!(w.appliquer(Detacher("b")), Err(Refus::Inconnue));
        w.appliquer(Rattacher("b", 1)).unwrap();
        w.appliquer(Rattacher("c", 2)).unwrap();
        w.appliquer(Ouvrir("a")).unwrap();
        w.appliquer(Reunir).unwrap();
        assert_eq!(w.onglets(), ["a", "b", "c", "d", "x"]);
        assert!(w.fenetres().is_empty())
    }
}
#[test]
fn confirmation_et_masquage() {
    let mut w = Espace::new(P).unwrap();
    w.appliquer(Detacher("b")).unwrap();
    w.confirmation(true);
    for geste in [
        Repartir(D::Gauche),
        Fermer("c"),
        Rattacher("b", 0),
        Ouvrir("d"),
        Reunir,
    ] {
        assert_eq!(w.appliquer(geste), Err(Refus::Confirmation));
    }
    w.masquer(true);
    assert!(w.fenetres().is_empty());
    w.confirmation(false);
    assert!(w.appliquer(Annuler).is_err());
    w.masquer(false);
    assert!(w.appliquer(Annuler).is_err());
}
#[test]
fn selection_stable_et_plage_sur_le_tri_visible() {
    let mut t = Tableau::default();
    t.choisir(&[8, 2, 7, 9], 2, true, false);
    t.choisir(&[8, 2, 7, 9], 9, false, true);
    assert_eq!(t.coches.iter().copied().collect::<Vec<_>>(), [2, 7, 9]);
    t.choisir(&[8, 1], 1, false, true);
    assert_eq!(t.courant, Some(9));
    t.choisir(&[7, 9], 2, true, false);
    assert_eq!(t.coches.len(), 3);
}
