use cadre_ui::{
    bureau,
    grille::{Colonne, Grille, Ligne},
};

fn colonnes() -> Vec<Colonne> {
    vec![
        Colonne::texte("nom", "Nom"),
        Colonne::entier("nombre", "Quantité"),
    ]
}
fn enregistrement(id: u64, nom: &str, n: &str) -> Ligne {
    Ligne {
        id,
        cellules: vec![nom.to_owned(), n.to_owned()],
    }
}

#[test]
fn donnees_de_grille_verifiees_avant_generation() {
    let c = colonnes();
    let ligne = || enregistrement(1, "a", "2");
    assert!(bureau::grille("bad'][", "T", &c, &[ligne()]).is_err());
    assert!(bureau::grille("stock", "T", &[], &[]).is_err());
    assert!(bureau::grille("stock", "T", &c, &[ligne(), ligne()]).is_err());
    assert!(bureau::grille(
        "stock",
        "T",
        &c,
        &[Ligne {
            id: 2,
            cellules: vec!["a".into()]
        }]
    )
    .is_err());
    let mut cols = colonnes();
    cols[1].id = cols[0].id.clone();
    assert!(bureau::grille("stock", "T", &cols, &[ligne()]).is_err());
    cols[1].id = "champ'".into();
    assert!(bureau::grille("stock", "T", &cols, &[ligne()]).is_err());
}

#[test]
fn les_cellules_et_les_titres_ne_creent_pas_de_html() {
    let mut c = colonnes();
    c[0].titre = "<titre>".into();
    let ligne = enregistrement(u64::MAX, "</div><script>alert()</script>", "1");
    let g = bureau::grille("stock", "<b>", &c, &[ligne]).unwrap();
    let html = g.html();
    for x in ["<titre>", "<b>", "<script>"] {
        assert!(!html.contains(x))
    }
    for x in [
        "&lt;titre&gt;",
        "&lt;b&gt;",
        "&lt;script&gt;",
        "18446744073709551615",
    ] {
        assert!(html.contains(x))
    }
}

#[test]
fn une_grille_ne_produit_pas_un_noeud_par_enregistrement() {
    for nombre in [0u64, 1, 100, 2844, 10000] {
        let lignes: Vec<_> = (0..nombre)
            .map(|id| enregistrement(id, &format!("P-{id}"), &id.to_string()))
            .collect();
        let fragment = bureau::grille("stock", "Test", &colonnes(), &lignes).unwrap();
        assert_eq!(fragment.html().matches("<tr>").count(), 1);
        let grille = Grille::new(colonnes(), lignes).unwrap();
        let debut = grille.fenetre(0, 20, 5);
        assert!(debut.len() <= 25);
        let fin = grille.fenetre((nombre as usize).saturating_sub(1), 20, 5);
        assert_eq!(fin.end, nombre as usize);
        assert!(fin.len() <= 6);
    }
}

#[test]
fn cocher_le_filtre_et_changer_le_tri_ne_reaffecte_pas_les_cles() {
    let mut g = Grille::new(
        colonnes(),
        vec![
            enregistrement(9, "Paris", "8"),
            enregistrement(3, "Lille", "16"),
            enregistrement(5, "PARIS", "100"),
        ],
    )
    .unwrap();
    g.choisir(3, true, false);
    g.filtrer("paris", &[String::new(), String::new()]);
    assert_eq!(g.hors_filtre(), 1);
    assert_eq!(g.selection().courant, Some(3));
    g.cocher_visibles();
    g.trier("nombre");
    assert_eq!(g.vue(), [9, 5]);
    g.trier("nombre");
    assert_eq!(g.vue(), [5, 9]);
    assert_eq!(
        g.selection().coches.iter().copied().collect::<Vec<_>>(),
        [3, 5, 9]
    );
    g.filtrer("", &[String::new(), String::new()]);
    assert_eq!(g.hors_filtre(), 0);
}
