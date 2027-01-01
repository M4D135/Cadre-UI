use cadre_ui::{
    bureau::{collection, document, Dossier},
    preferences::{Preferences, Registre},
    rendu::Fragment,
    Disposition as D, Espace,
    Geste::*,
    Refus, Section,
};

const VUES: [Section; 3] = [
    Section::new("liste", "Liste & outils", "Gestion"),
    Section::new("fiche", "Une <fiche>", "Gestion"),
    Section::new("suite", "Journal", "Actions"),
];

#[test]
fn les_vues_sont_declarees_par_le_produit() {
    for nombre in 1..=3 {
        let mut appels = 0;
        let page = document("produit-1", "A & B", &VUES[..nombre], |s| {
            appels += 1;
            Fragment::texte(s.titre)
        })
        .unwrap();
        assert_eq!(appels, nombre);
        for marque in ["data-vue=", "data-tab-id=", "data-go="] {
            assert_eq!(page.matches(marque).count(), nombre);
        }
        assert_eq!(
            page.matches("data-family=").count(),
            if nombre == 3 { 2 } else { 1 }
        );
        assert!(page.contains("<title>A &amp; B</title>"));
        assert!(!page.contains("<fiche>"));
        for absent in [
            "WAPTEXT",
            "machineTable",
            "Depot",
            "Postes",
            "GLPI",
            "<script>",
        ] {
            assert!(!page.contains(absent))
        }
    }
}

#[test]
fn validation_avant_les_rappels_de_contenu() {
    for (cle, vues, erreur) in [
        ("ok", vec![], Refus::Inconnue),
        ("ok", vec![VUES[0], VUES[0]], Refus::Inconnue),
        ("ok", vec![VUES[0], VUES[1].sensible()], Refus::Protegee),
        ("app.1", VUES.to_vec(), Refus::Inconnue),
        (
            "ok",
            vec![Section::new("a']", "Titre", "Groupe")],
            Refus::Inconnue,
        ),
    ] {
        assert_eq!(
            document(cle, "test", &vues, |_| panic!("vue non autorisée")),
            Err(erreur)
        );
    }
}

#[test]
fn aucune_valeur_metier_ne_devient_du_balisage() {
    let ligne = || Dossier {
        cle: "<clé>",
        titre: "</article>",
        etat: "<script>",
        resume: "<iframe>",
        champs: &[("<img>", "<input>")],
        historique: &[("<b>", "<canvas>")],
        pieces: &["<object>"],
    };
    let page = collection("demo", "Test", &VUES, &[ligne()]).unwrap();
    for x in [
        "&lt;clé&gt;",
        "&lt;/article&gt;",
        "&lt;script&gt;",
        "&lt;iframe&gt;",
        "&lt;img&gt;",
        "&lt;input&gt;",
        "&lt;b&gt;",
        "&lt;canvas&gt;",
        "&lt;object&gt;",
    ] {
        assert!(page.contains(x))
    }
    assert!(!page.contains("<script>"));
    assert_eq!(
        collection("demo", "Test", &VUES, &[ligne(), ligne()]),
        Err(Refus::Inconnue)
    );
    assert!(collection("demo", "Test", &VUES, &[])
        .unwrap()
        .contains("La liste est vide."));
}

#[test]
fn profil_et_moteur_suivent_les_memes_gestes() {
    let ids: Vec<_> = (0..6).map(|i| format!("section-{i}")).collect();
    let sections: Vec<_> = ids
        .iter()
        .map(|k| Section::new(k.as_str(), "Titre", "Menu"))
        .collect();
    let mut e = Espace::new(&sections).unwrap();
    let r = Registre {
        onglets: ids.clone(),
        volets: ids.clone(),
        ..Default::default()
    };
    let mut p = Preferences {
        disposition: 4,
        ..Default::default()
    };
    p.epingles.insert(ids[0].clone());
    p.verifier(&r);
    let mut actif = ids[0].clone();
    for g in [
        Repartir(D::Trio),
        Ouvrir(ids[2].as_str()),
        Fermer(ids[5].as_str()),
        Detacher(ids[3].as_str()),
        Inserer(ids[1].as_str(), 0),
        Epingler(ids[1].as_str()),
        Inserer(ids[0].as_str(), usize::MAX),
        Fermer(ids[0].as_str()),
        Detacher(ids[2].as_str()),
        Inserer(ids[4].as_str(), 1),
        Rattacher(ids[3].as_str(), 1),
        Ouvrir(ids[5].as_str()),
        Reunir,
        Repartir(D::Quarts),
        Fermer(ids[4].as_str()),
        Ouvrir("inconnue"),
    ] {
        let avant = (actif.clone(), p.clone());
        let res = p.geste(&mut actif, e.fenetres(), g);
        let priorite: Vec<_> = avant.1.volets.iter().map(String::as_str).collect();
        assert_eq!(res, e.appliquer_avec_ordre(g, &priorite), "{g:?}");
        if res.is_err() {
            assert_eq!((actif.clone(), p.clone()), avant);
        }
        assert_eq!(actif, e.actif(), "{g:?}");
        assert_eq!(D::MENU[p.disposition as usize].0, e.disposition());
        let barre: Vec<_> = p
            .onglets
            .iter()
            .map(String::as_str)
            .filter(|k| !p.fermes.contains(*k) && !e.fenetres().contains(k))
            .collect();
        assert_eq!(barre, e.onglets_attaches(), "{g:?}");
        let ouverts: Vec<_> = p
            .onglets
            .iter()
            .filter(|k| !p.fermes.contains(*k))
            .collect();
        assert_eq!(ouverts, e.onglets(), "{g:?}");
        let visibles: Vec<_> = p
            .volets
            .iter()
            .map(String::as_str)
            .filter(|k| barre.contains(k))
            .take(e.disposition().nombre())
            .collect();
        assert_eq!(visibles, e.volets(), "{g:?}");
        assert_eq!(
            Preferences::lire(&p.enregistrer(&r).unwrap(), &r),
            Some(p.clone())
        );
    }
}

#[test]
fn fenetres_inconnues_dupliquees_ou_sans_onglet_ouvert_refusees() {
    let mut p = Preferences {
        onglets: vec!["a".into(), "b".into()],
        ..Default::default()
    };
    let origine = p.clone();
    for sorties in [vec!["inconnue"], vec!["a", "a"]] {
        assert!(p.geste(&mut "a".to_string(), &sorties, Reunir).is_err());
        assert_eq!(p, origine)
    }
    p.fermes.extend(p.onglets.clone());
    assert!(p.geste(&mut "a".to_string(), &[], Reunir).is_err());
}

#[test]
fn detacher_jusqu_au_dernier_puis_rattacher_depuis_le_bureau_vide() {
    let ids = vec!["a".to_string(), "b".to_string()];
    let mut p = Preferences {
        onglets: ids.clone(),
        volets: ids.clone(),
        disposition: 4,
        ..Default::default()
    };
    let mut actif = ids[0].clone();
    p.geste(&mut actif, &[], Detacher("a")).unwrap();
    p.geste(&mut actif, &["a"], Detacher("b")).unwrap();
    let vide = p.clone();
    assert_eq!(
        p.geste(&mut actif, &["a", "b"], Repartir(D::Seule)),
        Err(cadre_ui::Refus::Indisponible)
    );
    assert_eq!(p, vide);
    p.geste(&mut actif, &["a", "b"], Rattacher("b", 1)).unwrap();
    assert_eq!(actif, "b");
    assert_eq!(p.onglets, ids);
    p.geste(&mut actif, &["a"], Detacher("b")).unwrap();
    p.geste(&mut actif, &["a", "b"], Reunir).unwrap();
    assert_eq!(p.onglets, ids);
    assert_eq!(p.volets[0], actif);
    assert!(p.fermes.is_empty());
}

#[test]
fn ordre_du_trio_independant_de_la_barre_et_filtre_par_les_droits() {
    let mut sections = VUES.to_vec();
    sections.push(Section::new("extras", "Plus", "Actions"));
    sections.push(Section::new("confidentiel", "Session", "Actions").sensible());
    let mut e = Espace::new(&sections).unwrap();
    e.appliquer(Inserer("suite", 1)).unwrap();
    let priorite = [
        "inconnue",
        "confidentiel",
        "extras",
        "fiche",
        "fiche",
        "suite",
    ];
    e.appliquer_avec_ordre(Repartir(D::Trio), &priorite)
        .unwrap();
    assert_eq!(e.volets(), ["liste", "extras", "fiche"]);
    e.appliquer(Detacher("extras")).unwrap();
    e.appliquer_avec_ordre(Repartir(D::Trio), &priorite)
        .unwrap();
    assert_eq!(e.volets(), ["liste", "fiche", "suite"]);
    assert_eq!(
        e.onglets_attaches(),
        ["liste", "suite", "fiche", "confidentiel"]
    );
    assert_eq!(
        e.onglets(),
        ["liste", "suite", "fiche", "extras", "confidentiel"]
    );
}
