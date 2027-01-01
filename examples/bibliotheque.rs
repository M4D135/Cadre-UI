//! Second produit utilisant le même bureau et le même composant de consultation.
use cadre_ui::{
    bureau::{collection, interactif, Dossier},
    Section,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sections = [
        Section::new("catalogue", "Catalogue", "Fonds"),
        Section::new("ouvrage", "Fiche de l’ouvrage", "Fonds"),
        Section::new("prets", "Prêts", "Circulation"),
    ];
    let livres = [
        (
            "L-018",
            "Cartes et chemins",
            "Disponible",
            "Géographie",
            "A12",
            "Un atlas illustré des sentiers du littoral.",
            "Retour enregistré au comptoir.",
        ),
        (
            "L-023",
            "Les maisons du fleuve",
            "En prêt",
            "Architecture",
            "B04",
            "Relevés de façades et dessins d’ateliers le long des quais.",
            "Prêt enregistré pour trois semaines.",
        ),
        (
            "L-035",
            "Le jardin des dunes",
            "Réservé",
            "Botanique",
            "C08",
            "Un herbier commenté des espèces du bord de mer.",
            "Réservation en attente de retrait.",
        ),
        (
            "L-047",
            "La lumière des ports",
            "Disponible",
            "Photographie",
            "D02",
            "Série de photographies à l’aube.",
            "Retour enregistré en boîte de dépôt.",
        ),
    ];
    let champs = livres.map(|(_, _, _, theme, rayon, _, _)| [("Thème", theme), ("Rayon", rayon)]);
    let historique = livres.map(|(_, _, _, _, _, _, action)| {
        [
            ("18 décembre", action),
            ("3 novembre", "Exemplaire ajouté au catalogue."),
        ]
    });
    let lignes: Vec<_> = livres
        .iter()
        .enumerate()
        .map(|(i, &(cle, titre, etat, _, _, resume, _))| Dossier {
            cle,
            titre,
            etat,
            resume,
            pieces: &[],
            champs: &champs[i],
            historique: &historique[i],
        })
        .collect();
    let page = collection("bibliotheque", "Bibliothèque", &sections, &lignes)
        .map_err(|_| "Configuration du catalogue incorrecte")?;
    print!(
        "{}",
        interactif(&page, "target/wasm32-unknown-unknown/debug/cadre_ui.wasm")?
    );
    Ok(())
}
