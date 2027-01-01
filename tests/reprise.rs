use cadre_ui::{placement::Zone, reprise::*};
fn ecran(numero: u32, x: i32, y: i32, largeur: i32, hauteur: i32) -> Ecran {
    Ecran {
        numero,
        principal: numero == 1,
        zone: Zone {
            x,
            y,
            largeur,
            hauteur,
        },
    }
}
#[test]
fn reprise_agrandie_et_normale_sur_une_autre_echelle() {
    let a = ecran(2, -1920, -200, 1920, 1080);
    let b = ecran(2, 1920, 50, 1280, 720);
    let p = ecran(1, 0, 0, 1920, 1040);
    let f = Fenetre {
        ecran: a,
        normale: ecran(0, -960, -200, 960, 540).zone,
        agrandie: true,
    };
    assert_eq!(f.adapter(&[p, a], (280, 180)), Some(f));
    let g = f.adapter(&[p, b], (280, 180)).unwrap();
    assert!(g.agrandie);
    assert_eq!(g.normale, ecran(0, 2560, 50, 640, 360).zone);
    assert_eq!(
        f.adapter(&[p], (280, 180)).unwrap().normale,
        ecran(0, 960, 0, 960, 520).zone
    );
    assert_eq!(f.adapter(&[], (280, 180)), None);
}
#[test]
fn limites_et_bords_communs() {
    let zones = [
        ecran(1, 0, 0, 1537, 860),
        ecran(2, -1921, -40, 1921, 1040),
        ecran(3, 0, -960, 1440, 920),
    ];
    for a in zones {
        for b in zones {
            let mut f = Fenetre {
                ecran: a,
                normale: a.zone,
                agrandie: false,
            };
            f.normale.largeur /= 2;
            let g = f.adapter(&[b], (1, 1)).unwrap().normale;
            f.normale.x += f.normale.largeur;
            f.normale.largeur = a.zone.largeur - f.normale.largeur;
            let d = f.adapter(&[b], (1, 1)).unwrap().normale;
            assert_eq!(g.x + g.largeur, d.x);
            assert_eq!(d.x + d.largeur, b.zone.x + b.zone.largeur);
            assert_eq!(
                f.adapter(&[b], (i32::MAX, i32::MAX)).unwrap().normale,
                b.zone
            );
            f.normale.x = i32::MIN;
            assert_eq!(f.adapter(&[b], (0, 0)), None);
        }
    }
}
#[test]
fn aucun_contenu_libre_ni_section_hors_registre() {
    let e = ecran(1, 0, 0, 1920, 1040);
    let f = Fenetre {
        ecran: e,
        normale: e.zone,
        agrandie: false,
    };
    let cles = (1..=39).map(|i| format!("section{i}")).collect::<Vec<_>>();
    let b = Bureau {
        version: 1,
        principale: f,
        actif: cles[0].clone(),
        onglets: cles.iter().map(|k| (k.clone(), f)).collect(),
    };
    let s = b.enregistrer(&cles).unwrap();
    assert_eq!(Bureau::lire(&s, &cles), Some(b));
    assert!(Bureau::lire(&s, &cles[..38]).is_none());
    assert!(Bureau::lire(&s.replace("\"x\":0", "\"x\":0,\"secret\":1"), &cles).is_none());
    assert!(Bureau::lire(&s.replace("\"version\":1", "\"version\":42"), &cles).is_none());
    assert!(Bureau::lire(&" ".repeat(65537), &cles).is_none());
}

#[test]
fn revalide_chaque_ouverture_sans_doublon_ni_perte_apres_refus() {
    use cadre_ui::{Espace, Refus, Section};
    let mut espace = Espace::new(&[
        Section::new("liste", "Liste", "Parc"),
        Section::new("outil", "Outil", "Parc"),
        Section::new("prive", "Contrôle", "Parc").sensible(),
        Section::new("fiche", "Fiche", "Parc"),
    ])
    .unwrap();
    let e = ecran(1, 0, 0, 1280, 720);
    let f = Fenetre {
        ecran: e,
        normale: e.zone,
        agrandie: false,
    };
    let plan = Bureau {
        version: 1,
        principale: f,
        actif: "liste".into(),
        onglets: ["absent", "prive", "outil", "fiche"]
            .map(|s| (s.into(), f))
            .into_iter()
            .collect(),
    };
    espace.confirmation(true);
    assert_eq!(
        espace.reprendre_fenetres(&plan, &[e], (1, 1), |_, _| panic!()),
        Err(Refus::Confirmation)
    );
    espace.confirmation(false);
    let mut appels = vec![];
    for _ in 0..2 {
        espace
            .reprendre_fenetres(&plan, &[e], (280, 180), |id, _| {
                appels.push(id);
                id == "fiche"
            })
            .unwrap();
    }
    assert_eq!(appels, ["outil", "fiche", "outil"]);
    assert_eq!(espace.fenetres(), ["fiche"]);
    assert_eq!(espace.actif(), "liste");
}

#[test]
fn pas_de_fenetre_orpheline_si_le_repli_active_une_vue_protegee() {
    use cadre_ui::{Espace, Refus, Section};
    let mut espace = Espace::new(&[
        Section::new("liste", "Liste", "Parc"),
        Section::new("prive", "Profil", "Accès").sensible(),
    ])
    .unwrap();
    let e = ecran(1, 0, 0, 1280, 720);
    let cadre = Fenetre {
        ecran: e,
        normale: e.zone,
        agrandie: false,
    };
    let mut plan = Bureau {
        version: 1,
        principale: cadre,
        actif: "liste".into(),
        onglets: [("liste".to_string(), cadre)].into_iter().collect(),
    };
    let ouvertures = espace
        .reprendre_fenetres(&plan, &[e], (280, 180), |_, _| panic!())
        .unwrap();
    assert!(ouvertures.is_empty());
    assert!(espace.fenetres().is_empty());
    assert_eq!(espace.volets(), ["liste"]);
    plan.actif = "prive".into();
    assert_eq!(
        espace.reprendre_fenetres(&plan, &[e], (280, 180), |_, _| panic!()),
        Err(Refus::Protegee)
    );
}
