//! Génération en deux temps. Les données restent du texte, les lignes visibles
//! sont montées au démarrage puis à chaque déplacement de la fenêtre de lecture.
use super::{texte, valide, Fragment, Refus};
use crate::grille::{Colonne, Ligne};
use std::fmt::Write as _;

/// Une clé de grille par document. La première colonne porte l'identifiant affiché.
pub fn grille(
    cle: &str,
    titre: &str,
    colonnes: &[Colonne],
    lignes: &[Ligne],
) -> Result<Fragment, Refus> {
    if !valide(cle) || colonnes.is_empty() || colonnes.iter().any(|c| !valide(&c.id)) {
        return Err(Refus::Inconnue);
    }
    crate::grille::valider(colonnes, lignes).map_err(|_| Refus::Inconnue)?;
    let modele = serde_json::to_string(&(colonnes, lignes)).map_err(|_| Refus::Inconnue)?;
    let nom = texte(titre);
    let mut cols = String::new();
    let mut entete = String::new();
    for (i, col) in colonnes.iter().enumerate() {
        let longueur = lignes
            .iter()
            .take(100)
            .map(|l| l.cellules[i].chars().count())
            .max()
            .unwrap_or_default()
            .max(col.titre.chars().count());
        let largeur = if i == 0 {
            (longueur * 7 + 48).clamp(110, 200)
        } else if col.id == "etat" {
            (longueur * 7 + 36).clamp(108, 150)
        } else {
            (longueur * 7 + 32).clamp(88, 245)
        };
        let k = &col.id;
        let label = texte(&col.titre);
        write!(
            cols,
            r#"<col data-column="{k}" style="width: {largeur}px;">"#
        )
        .unwrap();
        write!(entete,r#"<th scope="col" data-column="{k}"><button type="button" data-tri="{i}" title="Trier par {label}">{label}</button><input type="search" data-filtre-col="{i}" aria-label="Filtrer par {label}" placeholder="Filtrer"><span class="tw-grip" aria-hidden="true"></span></th>"#).unwrap();
    }
    let vide = if lignes.is_empty() {
        "La liste est vide."
    } else {
        "Aucun résultat pour ces filtres."
    };
    let texte = texte(&modele);
    Ok(Fragment(format!(
        r#"<div class="cg" data-cg="{cle}">
<div hidden data-modele>{texte}</div>
<div class="cg-barre"><input type="search" data-filtre aria-label="Rechercher dans {nom}" placeholder="Rechercher dans la liste…">
<button type="button" data-filtres-col aria-pressed="false">Filtres</button>
<button type="button" data-effacer title="Retirer tous les filtres">Effacer</button>
<button type="button" data-colonnes="grille-{cle}">Colonnes</button></div>
<div class="cg-bilan"><strong data-courant role="status"></strong><span data-lot-compte></span></div>
<div class="cg-zone" role="region" aria-label="{nom}" tabindex="0">
<table id="grille-{cle}" data-virtuel data-grille="{nom}" aria-label="{nom}"><colgroup>{cols}</colgroup><thead><tr>{entete}</tr></thead><tbody></tbody></table>
<p data-vide hidden>{vide}</p></div>
<div class="cg-outils"><output aria-live="polite"></output><button type="button" data-tout>Cocher les résultats</button><button type="button" data-aucun>Vider le lot</button></div></div>"#
    )))
}
/// Fiche automatiquement liée à l'identifiant courant de la grille.
pub fn fiche_grille(cle: &str) -> Fragment {
    Fragment(format!(
        r#"<article class="cg-detail" data-fiche-grille="{}"></article>"#,
        texte(cle)
    ))
}
/// Résumé du lot, distinct du choix de ligne et des filtres.
pub fn lot_grille(cle: &str) -> Fragment {
    Fragment(format!(
        r#"<div class="cg-lot" data-lot-grille="{}"></div>"#,
        texte(cle)
    ))
}
