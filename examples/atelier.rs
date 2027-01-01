//! Adaptation du relevé WAPTEXT aux rôles du bureau commun.
mod trio;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut vues = String::new();
    for (id, source) in [
        ("Applications", include_str!("vues/Applications.html")),
        ("Requetes", include_str!("vues/Requetes.html")),
        ("Lots", include_str!("vues/Lots.html")),
        ("Annuaire", include_str!("vues/Annuaire.html")),
        ("wads", include_str!("vues/wads.html")),
        ("Operations", include_str!("vues/suivi.html")),
    ] {
        vues += &format!(r#"<section id="{id}" class="page dk-pane" hidden>{source}</section>"#);
    }
    let mut page=trio::document().map_err(|_|"Jeu de démonstration incomplet")?
        .replace("</main>", &format!("{vues}</main>"))
        .replace("</style>",".dk-pane#Accueil #fcResume{display:block!important}.dk-pane#Accueil #fcFile{display:none!important}</style>")
        .replace("<body ",r#"<body data-produit="trio" data-survol-initial="Accueil" "#)
        .replace("id=\"headExtra\"", r#"id="headExtra" data-complement"#)
        .replace("id=\"headMore\"", r#"id="headMore" data-plus"#)
        .replace("id=\"wideView\"", r#"id="wideView" data-elargir"#)
        .replace("id=\"machineTable\"",r#"id="machineTable" data-grille="Inventaire""#)
        .replace("id=\"depotTable\"",r#"id="depotTable" data-grille="Dépôt""#)
        .replace("id=\"machineLayout\"",r#"id="machineLayout" data-colonnes="machineTable""#)
        .replace("id=\"depotSetup\"",r#"id="depotSetup" data-colonnes="depotTable""#)
        .replace("id=\"machineViewsMore\"",r#"id="machineViewsMore" data-deplier"#)
        .replace("id=\"machineChips\"",r#"id="machineChips" data-raccourcis"#)
        .replace("class=\"pc-chip\"",r#"class="pc-chip" data-raccourci"#)
        .replace("data-family=\"Affichage\"",r#"data-family="Affichage" data-options"#);
    for (nom, ids) in [
        ("Parc", "Postes Accueil"),
        ("Paquets", "Depot Applications"),
        ("Déploiement", "Lots wads"),
        ("Annuaire", "Annuaire"),
        ("Suivi", "Operations"),
        ("Serveur WAPT", "Requetes"),
    ] {
        for id in ids.split_whitespace() {
            let cle = format!(r#"data-tab-id="{id}""#);
            page = page.replace(&cle, &format!(r#"{cle} data-menu="{nom}""#));
        }
    }
    for (nom, ids) in [
        ("Serveur", "Postes Requetes Annuaire"),
        ("Agent", "Accueil Operations wads"),
        ("Paquets", "Depot Applications Lots"),
        ("Outils", "Requetes Annuaire Operations"),
        ("WAPTEXT", "Postes Accueil Depot"),
    ] {
        let cle = format!(r#"data-family="{nom}""#);
        page = page.replace(&cle, &format!(r#"{cle} data-vues="{ids}""#));
    }
    page = page.replace(
        "data-tab-id=\"Postes\"",
        r#"data-tab-id="Postes" data-titre="Postes""#,
    );
    print!(
        "{}",
        cadre_ui::bureau::interactif(&page, "target/wasm32-unknown-unknown/debug/cadre_ui.wasm")?
    );
    Ok(())
}
