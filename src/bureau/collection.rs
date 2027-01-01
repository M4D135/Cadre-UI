//! Trois vues reliées par une sélection en mémoire. Aucun script par produit.
use super::{document, grille, texte, Fragment, Refus, Section};
use crate::grille::{Colonne, Ligne};
use std::fmt::Write as _;

/// Exemple de consultation locale. Toutes les valeurs, clés comprises, sont du texte.
pub struct Dossier<'a> {
    pub cle: &'a str,
    pub titre: &'a str,
    pub etat: &'a str,
    pub resume: &'a str,
    pub champs: &'a [(&'a str, &'a str)],
    /// Noms de documents présentés en lecture seule, sans chemin ni lien.
    pub pieces: &'a [&'a str],
    pub historique: &'a [(&'a str, &'a str)],
}

/// Les sections sont, dans l'ordre, la liste, la fiche et l'historique.
pub fn collection(
    cle: &str,
    nom: &str,
    vues: &[Section; 3],
    dossiers: &[Dossier<'_>],
) -> Result<String, Refus> {
    let mut colonnes = vec![
        Colonne::texte("ref", "Référence"),
        Colonne::texte("titre", "Intitulé"),
        Colonne::texte("etat", "État"),
    ];
    let mut champs = Vec::new();
    for d in dossiers {
        for &(nom, _) in d.champs {
            if !champs.contains(&nom) {
                colonnes.push(Colonne::texte(&format!("champ-{}", champs.len()), nom));
                champs.push(nom);
            }
        }
    }
    let mut lignes = Vec::with_capacity(dossiers.len());
    let retour = format!(
        r#"<button class="retour" data-go="{}">← Retour à la liste</button>"#,
        texte(vues[0].id)
    );
    let mut fiche = retour.clone();
    let mut suivi = retour;
    let mut cles = std::collections::BTreeSet::new();
    for (i, d) in dossiers.iter().enumerate() {
        if d.cle.trim().is_empty() || !cles.insert(d.cle) {
            return Err(Refus::Inconnue);
        }
        let id = texte(d.cle);
        let titre = texte(d.titre);
        let etat = texte(d.etat);
        let selection = i == 0;
        let masque = if selection { "" } else { " hidden" };
        let mut cellules = vec![d.cle.into(), d.titre.into(), d.etat.into()];
        cellules.extend(champs.iter().map(|k| {
            d.champs
                .iter()
                .find(|(nom, _)| nom == k)
                .map_or("", |(_, v)| *v)
                .to_owned()
        }));
        // La collection embarquée est immuable. Le numéro identifie la fiche
        // dans cette session et ne dépend jamais du rang après tri ou filtrage.
        lignes.push(Ligne {
            id: i as u64,
            cellules,
        });
        write!(fiche,r#"<article data-fiche="{i}"{masque}><div class="meta"><span class="code">{id}</span><span class="etat">{etat}</span></div><h2>{titre}</h2><p>{}</p><dl>"#,texte(d.resume)).unwrap();
        for (k, v) in d.champs {
            write!(
                fiche,
                "<div><dt>{}</dt><dd>{}</dd></div>",
                texte(k),
                texte(v)
            )
            .unwrap()
        }
        fiche += "</dl></article>";
        write!(suivi,r#"<article data-fiche="{i}"{masque}><div class="meta"><span class="code">{id}</span><strong>{titre}</strong></div><ol>"#).unwrap();
        for (k, v) in d.historique {
            write!(suivi, "<li><b>{}</b><div>{}</div></li>", texte(k), texte(v)).unwrap()
        }
        if d.historique.is_empty() {
            suivi += "<li>Aucun événement.</li>"
        }
        suivi += "</ol>";
        for piece in d.pieces {
            write!(
                suivi,
                r#"<div class="piece">Pièce jointe · {}</div>"#,
                texte(piece)
            )
            .unwrap();
        }
        suivi += "</article>";
    }
    let liste = grille("collection", vues[0].titre, &colonnes, &lignes)?.0;
    if dossiers.is_empty() {
        fiche += "<p>Aucune sélection.</p>";
        suivi += "<p>Aucune sélection.</p>";
    }
    let mut panneaux = [liste, fiche, suivi].into_iter();
    document(cle, nom, vues, |_| Fragment(panneaux.next().unwrap()))
        .map(|s| s.replacen("<body ", "<body data-collection ", 1))
}
