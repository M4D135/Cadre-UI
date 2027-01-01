//! Grille de données réutilisable, en mémoire.
//!
//! Les données et le modèle restent côté wasm. Le recalcul de la vue
//! n'a lieu qu'au filtrage, au tri ou à la mise à jour des lignes.
//! La sélection repose sur le `Tableau` existant. Un clic simple ne
//! change que le courant, Ctrl bascule une coche, Maj étend une plage
//! dans l'ordre visible. Les clés `u64` restent stables.

use crate::Tableau;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// Borne de la marge ajoutée aux deux bords d'une fenêtre virtuelle.
const MARGE_MAX: usize = 20;

/// Nature d'une colonne, utilisée pour le tri.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tri {
    #[default]
    Texte,
    Entier,
}

/// Colonne déclarative de la grille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Colonne {
    pub id: String,
    pub titre: String,
    pub tri: Tri,
}

/// Ligne de données, identifiée par une clé stable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ligne {
    pub id: u64,
    pub cellules: Vec<String>,
}

impl Colonne {
    pub fn texte(id: &str, titre: &str) -> Self {
        Self {
            id: id.into(),
            titre: titre.into(),
            tri: Tri::Texte,
        }
    }
    pub fn entier(id: &str, titre: &str) -> Self {
        Self {
            tri: Tri::Entier,
            ..Self::texte(id, titre)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Erreur {
    Colonnes,
    Doublon(u64),
    Largeur(u64),
}

pub(crate) fn valider(cols: &[Colonne], lignes: &[Ligne]) -> Result<BTreeMap<u64, usize>, Erreur> {
    let mut ids = BTreeSet::new();
    if cols.is_empty()
        || cols
            .iter()
            .any(|c| c.id.trim().is_empty() || !ids.insert(&c.id))
    {
        return Err(Erreur::Colonnes);
    }
    let mut index = BTreeMap::new();
    for (i, l) in lignes.iter().enumerate() {
        if l.cellules.len() != cols.len() {
            return Err(Erreur::Largeur(l.id));
        }
        if index.insert(l.id, i).is_some() {
            return Err(Erreur::Doublon(l.id));
        }
    }
    Ok(index)
}

pub struct Grille {
    colonnes: Vec<Colonne>,
    lignes: Vec<Ligne>,
    par_id: BTreeMap<u64, usize>,
    vue: Vec<u64>,
    presents: BTreeSet<u64>,
    filtre_libre: String,
    filtres: BTreeMap<String, String>,
    colonne_tri: Option<usize>,
    selection: Tableau,
}

impl Grille {
    pub fn new(colonnes: Vec<Colonne>, lignes: Vec<Ligne>) -> Result<Self, Erreur> {
        let mut g = Self {
            colonnes,
            lignes: vec![],
            par_id: BTreeMap::new(),
            vue: vec![],
            presents: BTreeSet::new(),
            filtre_libre: String::new(),
            filtres: BTreeMap::new(),
            colonne_tri: None,
            selection: Tableau::default(),
        };
        g.maj(lignes)?;
        Ok(g)
    }

    /// En cas de doublon ou de largeur invalide, le tableau précédent reste intact.
    pub fn maj(&mut self, lignes: Vec<Ligne>) -> Result<(), Erreur> {
        let index = valider(&self.colonnes, &lignes)?;
        self.selection.retenir(|id| index.contains_key(&id));
        self.lignes = lignes;
        self.par_id = index;
        self.recalculer();
        Ok(())
    }

    /// Applique le texte libre et les filtres de colonnes en une seule passe.
    pub fn filtrer(&mut self, global: &str, filtres: &[String]) {
        self.filtre_libre = global.trim().into();
        self.filtres = self
            .colonnes
            .iter()
            .zip(filtres)
            .filter(|(_, f)| !f.trim().is_empty())
            .map(|(c, f)| (c.id.clone(), f.trim().to_owned()))
            .collect();
        self.recalculer();
    }
    pub fn cocher_visibles(&mut self) {
        self.selection.coches.extend(self.vue.iter().copied());
    }
    pub fn vider_lot(&mut self) {
        self.selection.coches.clear();
    }
    pub fn hors_filtre(&self) -> usize {
        if self.vue.len() == self.lignes.len() {
            return 0;
        }
        self.selection.coches.difference(&self.presents).count()
    }

    pub fn colonnes(&self) -> &[Colonne] {
        &self.colonnes
    }

    pub fn lignes(&self) -> &[Ligne] {
        &self.lignes
    }

    /// Identifiants visibles, dans l'ordre filtré puis trié.
    pub fn vue(&self) -> &[u64] {
        &self.vue
    }

    pub fn total(&self) -> usize {
        self.lignes.len()
    }

    pub fn visibles(&self) -> usize {
        self.vue.len()
    }

    pub fn ligne(&self, id: u64) -> Option<&Ligne> {
        self.par_id.get(&id).map(|&i| &self.lignes[i])
    }

    pub fn est_visible(&self, id: u64) -> bool {
        self.presents.contains(&id)
    }

    /// Filtre libre, insensible à la casse, sur toutes les cellules.
    pub fn definir_filtre(&mut self, texte: impl Into<String>) {
        self.filtre_libre = texte.into().trim().to_owned();
        self.recalculer();
    }

    pub fn filtre(&self) -> &str {
        &self.filtre_libre
    }

    /// Filtre cumulable par colonne. Une valeur vide le retire.
    pub fn definir_filtre_colonne(&mut self, colonne: &str, valeur: impl Into<String>) {
        if !self.colonnes.iter().any(|c| c.id == colonne) {
            return;
        }
        let valeur = valeur.into().trim().to_owned();
        if valeur.is_empty() {
            self.filtres.remove(colonne);
        } else {
            self.filtres.insert(colonne.to_owned(), valeur);
        }
        self.recalculer();
    }

    pub fn filtre_colonne(&self, colonne: &str) -> Option<&str> {
        self.filtres.get(colonne).map(String::as_str)
    }

    pub fn filtres_colonnes(&self) -> &BTreeMap<String, String> {
        &self.filtres
    }

    pub fn retirer_filtre_colonne(&mut self, colonne: &str) {
        if self.filtres.remove(colonne).is_some() {
            self.recalculer();
        }
    }

    pub fn effacer_filtres(&mut self) {
        self.filtre_libre.clear();
        self.filtres.clear();
        self.recalculer();
    }

    /// Trie par colonne ; un second appel sur la même colonne inverse le sens.
    pub fn trier(&mut self, colonne: &str) {
        let Some(index) = self.colonnes.iter().position(|c| c.id == colonne) else {
            return;
        };
        let inverse = self.colonne_tri == Some(index) && !self.selection.inverse;
        self.trier_par(index, inverse);
    }

    pub fn trier_par(&mut self, index: usize, inverse: bool) {
        if index >= self.colonnes.len() {
            return;
        }
        self.colonne_tri = Some(index);
        self.selection.tri = index;
        self.selection.inverse = inverse;
        self.recalculer();
    }

    pub fn tri_colonne(&self) -> Option<&str> {
        self.colonne_tri
            .and_then(|i| self.colonnes.get(i))
            .map(|c| c.id.as_str())
    }

    pub fn tri_inverse(&self) -> bool {
        self.selection.inverse
    }

    /// Clic sur une ligne visible : simple, Ctrl ou Maj, comme le `Tableau`.
    pub fn choisir(&mut self, id: u64, ctrl: bool, maj: bool) {
        self.selection.choisir(&self.vue, id, ctrl, maj);
    }

    pub fn selection(&self) -> &Tableau {
        &self.selection
    }

    pub fn coches(&self) -> &BTreeSet<u64> {
        &self.selection.coches
    }

    pub fn courant(&self) -> Option<u64> {
        self.selection.courant
    }

    pub fn selection_visible(&self) -> Vec<u64> {
        self.selection
            .coches
            .iter()
            .copied()
            .filter(|id| self.presents.contains(id))
            .collect()
    }

    pub fn selection_hors_filtre(&self) -> Vec<u64> {
        self.selection
            .coches
            .iter()
            .copied()
            .filter(|id| !self.presents.contains(id))
            .collect()
    }

    pub fn courant_hors_filtre(&self) -> Option<u64> {
        self.selection
            .courant
            .filter(|id| !self.presents.contains(id))
    }

    /// Plage de la vue triée avec une marge de chaque côté, bornée à 20 lignes.
    pub fn fenetre(&self, debut: usize, nombre: usize, marge: usize) -> std::ops::Range<usize> {
        let total = self.vue.len();
        if debut >= total || nombre == 0 {
            let i = debut.min(total);
            return i..i;
        }
        let marge = marge.min(MARGE_MAX);
        debut.saturating_sub(marge)
            ..debut
                .saturating_add(nombre)
                .saturating_add(marge)
                .min(total)
    }

    fn recalculer(&mut self) {
        let filtre = self.filtre_libre.to_lowercase();
        let filtres: Vec<(usize, String)> = self
            .filtres
            .iter()
            .filter_map(|(id, valeur)| {
                let index = self.colonnes.iter().position(|c| &c.id == id)?;
                Some((index, valeur.to_lowercase()))
            })
            .collect();
        let mut vue: Vec<u64> = self
            .lignes
            .iter()
            .filter(|ligne| {
                if !filtre.is_empty()
                    && !ligne
                        .cellules
                        .iter()
                        .any(|cellule| cellule.to_lowercase().contains(&filtre))
                {
                    return false;
                }
                filtres
                    .iter()
                    .all(|(index, voulu)| ligne.cellules[*index].to_lowercase().contains(voulu))
            })
            .map(|ligne| ligne.id)
            .collect();
        if let Some(colonne) = self.colonne_tri {
            let lignes = &self.lignes;
            let par_id = &self.par_id;
            // Une seule conversion par cellule, même sur une colonne déjà triée.
            let valeur = |id: &u64| lignes[par_id[id]].cellules[colonne].trim();
            let nombre = |id: &u64| valeur(id).parse::<i64>().ok();
            match (self.colonnes[colonne].tri, self.selection.inverse) {
                (Tri::Texte, false) => {
                    vue.sort_by_cached_key(|id| (valeur(id).is_empty(), valeur(id).to_lowercase()))
                }
                (Tri::Texte, true) => vue.sort_by_cached_key(|id| {
                    (valeur(id).is_empty(), Reverse(valeur(id).to_lowercase()))
                }),
                (Tri::Entier, false) => vue.sort_by_cached_key(|id| {
                    let v = nombre(id);
                    (v.is_none(), v)
                }),
                (Tri::Entier, true) => vue.sort_by_cached_key(|id| Reverse(nombre(id))),
            }
        }
        self.presents = vue.iter().copied().collect();
        self.vue = vue;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colonnes() -> Vec<Colonne> {
        vec![
            Colonne {
                id: "nom".into(),
                titre: "Nom".into(),
                tri: Tri::Texte,
            },
            Colonne {
                id: "age".into(),
                titre: "Âge".into(),
                tri: Tri::Entier,
            },
            Colonne {
                id: "ville".into(),
                titre: "Ville".into(),
                tri: Tri::Texte,
            },
        ]
    }

    fn ligne(id: u64, nom: &str, age: &str, ville: &str) -> Ligne {
        Ligne {
            id,
            cellules: vec![nom.into(), age.into(), ville.into()],
        }
    }

    fn grille() -> Grille {
        Grille::new(
            colonnes(),
            vec![
                ligne(1, "zoé", "30", "Lille"),
                ligne(2, "Alice", "-5", "Paris"),
                ligne(3, "bob", "abc", "Lille"),
                ligne(4, "ALICE", "10", "Lyon"),
                ligne(5, "Chloé", "", "Paris"),
            ],
        )
        .unwrap()
    }

    fn coches(g: &Grille) -> Vec<u64> {
        g.coches().iter().copied().collect()
    }

    #[test]
    fn tri_texte_insensible_a_la_casse() {
        let mut g = grille();
        g.trier("nom");
        assert_eq!(g.vue(), [2, 4, 3, 5, 1]);
        g.trier("nom");
        assert!(g.tri_inverse());
        assert_eq!(g.vue(), [1, 5, 3, 2, 4]);
    }

    #[test]
    fn tri_entier_signe_valeurs_manquantes_en_dernier() {
        let mut g = grille();
        g.trier("age");
        assert_eq!(g.vue(), [2, 4, 1, 3, 5]);
        g.trier("age");
        assert_eq!(g.vue(), [1, 4, 2, 3, 5]);
    }

    #[test]
    fn tri_colonne_inconnue_ignore() {
        let mut g = grille();
        g.trier("inconnue");
        assert_eq!(g.tri_colonne(), None);
        assert_eq!(g.vue(), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn mise_a_jour_garde_le_tri_et_les_filtres() {
        let mut g = grille();
        g.definir_filtre_colonne("ville", "Paris");
        g.trier_par(1, true);
        g.maj(vec![
            ligne(5, "C", "", "Paris"),
            ligne(2, "A", "9", "Paris"),
            ligne(3, "B", "21", "Paris"),
            ligne(1, "D", "99", "Lyon"),
        ])
        .unwrap();
        assert_eq!(g.vue(), [3, 2, 5]);
        assert_eq!(g.selection().tri, 1);
        assert!(g.selection().inverse);
    }

    #[test]
    fn filtre_libre_insensible_a_la_casse() {
        let mut g = grille();
        g.definir_filtre("  LILLE  ");
        assert_eq!(g.vue(), [1, 3]);
        g.definir_filtre("paris");
        assert_eq!(g.vue(), [2, 5]);
        g.definir_filtre("");
        assert_eq!(g.vue(), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn filtres_colonnes_cumulables() {
        let mut g = grille();
        g.definir_filtre_colonne("ville", "lille");
        g.definir_filtre_colonne("nom", "bo");
        assert_eq!(g.vue(), [3]);
        g.retirer_filtre_colonne("nom");
        assert_eq!(g.vue(), [1, 3]);
        g.definir_filtre("lille");
        assert_eq!(g.vue(), [1, 3]);
        g.definir_filtre_colonne("ville", "");
        assert_eq!(g.vue(), [1, 3]);
        g.effacer_filtres();
        assert_eq!(g.vue(), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn clic_simple_courant_uniquement_ctrl_bascule_maj_plage() {
        let mut g = grille();
        g.choisir(2, false, false);
        assert_eq!(g.courant(), Some(2));
        assert!(g.coches().is_empty());
        g.choisir(2, true, false);
        assert_eq!(coches(&g), vec![2]);
        g.choisir(2, true, false);
        assert!(g.coches().is_empty());
        g.choisir(1, false, false);
        g.choisir(1, true, false);
        g.choisir(3, false, true);
        assert_eq!(coches(&g), vec![1, 2, 3]);
        assert_eq!(g.courant(), Some(3));
        // Une ligne hors vue ne modifie rien.
        g.definir_filtre("lille");
        g.choisir(2, false, false);
        assert_eq!(g.courant(), Some(3));
    }

    #[test]
    fn selection_conservee_hors_filtre() {
        let mut g = grille();
        g.choisir(2, true, false);
        g.choisir(4, true, false);
        g.definir_filtre("lille");
        assert_eq!(g.vue(), [1, 3]);
        assert!(g.selection_visible().is_empty());
        assert_eq!(g.selection_hors_filtre(), vec![2, 4]);
        assert_eq!(g.courant_hors_filtre(), Some(4));
    }

    #[test]
    fn maj_purge_les_cles_perimees_sans_reassociation_par_position() {
        let mut g = grille();
        g.choisir(2, true, false);
        g.choisir(4, true, false);
        g.maj(vec![
            ligne(6, "Nouveau", "1", "Lille"),
            ligne(1, "zoé", "30", "Lille"),
            ligne(2, "Alice", "-5", "Paris"),
            ligne(3, "bob", "abc", "Lille"),
        ])
        .unwrap();
        assert_eq!(coches(&g), vec![2]);
        assert_eq!(g.courant(), None);
        assert_eq!(g.ligne(6).unwrap().cellules[0], "Nouveau");
        assert!(!g.coches().contains(&6));
    }

    #[test]
    fn maj_invalide_conserve_la_selection_et_les_donnees() {
        let mut g = grille();
        g.choisir(1, true, false);
        assert_eq!(
            g.maj(vec![ligne(9, "X", "1", "A"), ligne(9, "Y", "2", "B")]),
            Err(Erreur::Doublon(9))
        );
        assert_eq!(
            g.maj(vec![Ligne {
                id: 9,
                cellules: vec!["X".into()]
            }]),
            Err(Erreur::Largeur(9))
        );
        assert_eq!(g.total(), 5);
        assert_eq!(coches(&g), vec![1]);
        g.maj(vec![ligne(2, "A", "2", "A"), ligne(1, "B", "3", "A")])
            .unwrap();
        g.choisir(2, false, true);
        assert_eq!(coches(&g), vec![1, 2]);
    }
    #[test]
    fn fenetre_avec_marge_bornee() {
        let g = Grille::new(
            colonnes(),
            (1..=10)
                .map(|id| ligne(id, &id.to_string(), "1", "Lille"))
                .collect(),
        )
        .unwrap();
        let f = g.fenetre(3, 2, 1);
        assert_eq!(f, 2..6);
        assert_eq!(g.vue()[f], [3, 4, 5, 6]);
        assert_eq!(g.fenetre(0, 1, 999), 0..10);
        assert_eq!(g.fenetre(9, 5, 2), 7..10);
        assert_eq!(g.fenetre(100, 5, 2), 10..10);
        assert_eq!(g.fenetre(4, usize::MAX, usize::MAX), 0..10);
        assert_eq!(g.fenetre(4, 0, 1), 4..4);
    }

    #[test]
    fn serialisation_des_donnees() {
        let ligne = ligne(7, "Test", "-12", "Lille");
        let texte = serde_json::to_string(&ligne).unwrap();
        assert_eq!(serde_json::from_str::<Ligne>(&texte).unwrap(), ligne);
        let colonne = Colonne {
            id: "age".into(),
            titre: "Âge".into(),
            tri: Tri::Entier,
        };
        assert_eq!(
            serde_json::from_str::<Colonne>(&serde_json::to_string(&colonne).unwrap()).unwrap(),
            colonne
        );
    }
}
