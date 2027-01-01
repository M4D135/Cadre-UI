use cadre_ui::{rendu::*, Disposition, Espace, Geste, Refus, Section};
const SECTIONS: &[Section] = &[
    Section::new("liste", "Inventaire", "Parc"),
    Section::new("fiche", "Fiche", "Parc"),
    Section::new("depot", "Dépôt", "Paquets"),
    Section::new("suivi", "Suivi", "Tâches"),
];

#[test]
fn trois_volets_aux_dimensions_de_reference() {
    use cadre_ui::emath::{pos2, vec2, Rect};
    let scene = Rect::from_min_size(pos2(219., 166.), vec2(1696., 837.));
    let cellules = Disposition::Trio.cases(scene);
    for (r, attendu) in cellules.iter().zip([
        [219., 166., 848., 837.],
        [1067., 166., 848., 418.5],
        [1067., 584.5, 848., 418.5],
    ]) {
        assert_eq!([r.left(), r.top(), r.width(), r.height()], attendu);
    }
}
#[test]
fn une_visite_par_volet_et_aucune_donnee_masquee() {
    let mut e = Espace::new(SECTIONS).unwrap();
    let c = Cadre::default();
    let mut visites = Vec::new();
    e.appliquer(Geste::Repartir(Disposition::Trio)).unwrap();
    let html = c
        .rendre("Interface", &e, Some("fiche"), |s| {
            visites.push(s.id);
            Ok(Volet {
                icone: ECRAN,
                contenu: Fragment::texte(s.titre),
            })
        })
        .unwrap();
    assert_eq!(visites, ["liste", "fiche", "depot"]);
    assert_eq!(html.matches("class=\"page dk-pane\"").count(), 3);
    assert_eq!(html.matches(" inert data-dk-inert").count(), 2);
    assert_eq!(html.matches(" data-survol ").count(), 1);
    assert!(html.contains("class=\"dk-cell dk-current\" data-pane=\"liste\""));
    assert!(!html.contains("<script") && !html.contains("<img") && !html.contains("PC-LAB"));
    e.masquer(true);
    assert_eq!(
        c.rendre("Masqué", &e, None, |_| panic!("donnée masquée demandée")),
        Err(Refus::Confirmation)
    );
}
#[test]
fn les_saisies_restent_du_texte() {
    let attaque = r#""<script>1</script>&'"#;
    let e = Espace::new(&[Section::new(attaque, attaque, "")]).unwrap();
    let mut nom = Fragment::gabarit("<strong>");
    nom.ajouter(Fragment::texte(attaque));
    nom.ajouter(Fragment::gabarit("</strong>"));
    let c = Cadre {
        marque: nom,
        ..Default::default()
    };
    let html = c
        .rendre(attaque, &e, None, |s| {
            Ok(Volet {
                icone: ECRAN,
                contenu: Fragment::texte(s.titre),
            })
        })
        .unwrap();
    assert!(!html.contains("<script"));
    assert!(html.contains("<strong>&quot;&lt;script&gt;1&lt;/script&gt;&amp;&#39;</strong>"));
}
#[test]
fn ligne_active_distincte_du_lot() {
    let mut t = cadre_ui::Tableau::default();
    t.choisir(&(1..=2844).collect::<Vec<_>>(), 7, false, false);
    assert_eq!(t.courant, Some(7));
    assert!(t.coches.is_empty());
}
#[test]
fn donnees_de_demonstration_et_structure_conservees() {
    let inventaire = include_str!("../examples/trio/inventaire.html");
    assert!(inventaire.contains("PC-LAB-0007") && inventaire.contains("tw-active"));
    assert_eq!(
        include_str!("../examples/trio/navigation.html")
            .matches("data-go=")
            .count(),
        26
    );
    assert!(include_str!("../examples/trio/depot.html").contains("14 paquets"));
    assert!(include_str!("../examples/trio/fiche.html").contains("Identité"));
    assert!(include_str!("../examples/trio/etat.html").contains("Cochés"));
    assert!(include_str!("../examples/trio/menus.html").contains("Répartir"));
    assert!(include_str!("../examples/trio/onglets.html").contains("Inventaire"));
}

#[test]
fn references_du_trio_fournies_et_verifiables() {
    use sha2::{Digest, Sha256};
    let liste = include_str!("../reference/SHA256.txt");
    for fichier in [REFERENCE, FINITIONS, SOMBRE] {
        let image = std::fs::read(fichier).unwrap();
        let nom = fichier.strip_prefix("reference/").unwrap();
        let attendu = format!("{:x}  {}", Sha256::digest(&image), nom);
        assert!(liste.lines().any(|ligne| ligne == attendu), "{nom}");
        let png = png::Decoder::new(std::io::Cursor::new(image))
            .read_info()
            .unwrap();
        assert_eq!(png.info().size(), (1920, 1080), "{nom}");
    }
}
