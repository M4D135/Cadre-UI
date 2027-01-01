//! Jeu de démonstration isolé. Le noyau ne charge aucune donnée de WAPTEXT.
use cadre_ui::{
    rendu::{Cadre, Fragment, Volet, ECRAN, PAQUET},
    Disposition, Espace, Geste, Refus, Section,
};
macro_rules! bloc {
    ($id:literal) => {
        Fragment::gabarit(include_str!(concat!("trio/", $id, ".html")))
    };
}
pub fn document() -> Result<String, Refus> {
    let sections = [
        Section::new("Postes", "Inventaire", "Parc"),
        Section::new("Accueil", "Fiche du poste", "Parc"),
        Section::new("Depot", "Dépôt privé", "Paquets"),
    ];
    let mut espace = Espace::new(&sections)?;
    espace.appliquer(Geste::Repartir(Disposition::Trio))?;
    let cadre = Cadre {
        marque: bloc!("marque"),
        arbre: bloc!("arbre"),
        navigation: bloc!("navigation"),
        bandeau: bloc!("bandeau"),
        menus: bloc!("menus"),
        onglets: bloc!("onglets"),
        commandes: bloc!("commandes"),
        etat: bloc!("etat"),
        complement: bloc!("complement"),
        sombre: false,
    };
    let document = cadre.rendre("WAPTEXT · Parc WAPT & AD", &espace, Some("Accueil"), |s| {
        let (icone, contenu) = match s.id {
            "Postes" => (ECRAN, bloc!("inventaire")),
            "Accueil" => (ECRAN, bloc!("fiche")),
            "Depot" => (PAQUET, bloc!("depot")),
            _ => return Err(Refus::Inconnue),
        };
        Ok(Volet { icone, contenu })
    })?;
    Ok(document)
}
#[allow(dead_code)]
fn main() -> Result<(), Refus> {
    print!("{}", document()?);
    Ok(())
}
