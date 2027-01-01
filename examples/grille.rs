//! Jeu volumineux et déterministe sans donnée d'un parc réel.
mod commun;
use cadre_ui::{
    bureau,
    grille::{Colonne, Ligne},
    Section,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let vues = [
        Section::new("parc", "Inventaire", "Parc"),
        Section::new("poste", "Fiche du poste", "Parc"),
        Section::new("lot", "Lot de travail", "Opérations"),
    ];
    let colonnes = [
        Colonne::texte("poste", "Poste"),
        Colonne::texte("site", "Site"),
        Colonne::texte("etat", "État"),
        Colonne::entier("memoire", "RAM (Go)"),
        Colonne::texte("service", "Service"),
        Colonne::entier("numero", "N° inventaire"),
    ];
    let lignes: Vec<_> = (1u64..=10_000)
        .map(|id| {
            let i = (id - 1) as usize;
            Ligne {
                id,
                cellules: vec![
                    format!("PC-{id:05}"),
                    ["Lyon", "Nantes", "Lille", "Bordeaux", "Paris"][i % 5].into(),
                    ["À jour", "En attente", "À vérifier"][i % 3].into(),
                    [8, 16, 32, 64][i % 4].to_string(),
                    [
                        "Comptabilité",
                        "Accueil",
                        "Logistique",
                        "Études",
                        "Formation",
                        "Support",
                        "Atelier",
                    ][i % 7]
                        .into(),
                    id.to_string(),
                ],
            }
        })
        .collect();
    let tableau = bureau::grille("machines", "Postes du parc", &colonnes, &lignes)
        .map_err(|_| "Grille invalide")?;
    let mut panneaux = [
        tableau,
        bureau::fiche_grille("machines"),
        bureau::lot_grille("machines"),
    ]
    .into_iter();
    let page = bureau::document("parc-demo", "Parc informatique", &vues, |_| {
        panneaux.next().unwrap()
    })
    .map_err(|_| "Bureau invalide")?;
    commun::exporter(&page)
}
