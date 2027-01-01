//! Préférences locales bornées. Aucun libellé saisi ni donnée du parc.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Colonnes {
    pub ordre: Vec<String>,
    pub masquees: BTreeSet<String>,
    pub largeurs: BTreeMap<String, u16>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub onglets: Vec<String>,
    pub epingles: BTreeSet<String>,
    pub fermes: BTreeSet<String>,
    pub volets: Vec<String>,
    pub disposition: u8,
    pub largeur: u16,
    pub arbre: u16,
    pub separation: u16,
    pub hauteur: u16,
    pub sombre: bool,
    pub compact: bool,
    pub ligne: u16,
    pub navigation: bool,
    pub droite: bool,
    pub perimetre: bool,
    pub outils: bool,
    pub groupes: Vec<String>,
    pub reduits: BTreeSet<String>,
    pub tableaux: BTreeMap<String, Colonnes>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            onglets: vec![],
            epingles: BTreeSet::new(),
            fermes: BTreeSet::new(),
            volets: vec![],
            disposition: 6,
            largeur: 214,
            arbre: 0,
            separation: 500,
            hauteur: 500,
            sombre: false,
            compact: false,
            ligne: 0,
            navigation: true,
            droite: false,
            perimetre: true,
            outils: true,
            groupes: vec![],
            reduits: BTreeSet::new(),
            tableaux: BTreeMap::new(),
        }
    }
}
/// Les listes et clés admissibles viennent de l'application à chaque connexion.
#[derive(Default)]
pub struct Registre {
    pub onglets: Vec<String>,
    pub volets: Vec<String>,
    pub groupes: Vec<String>,
    pub colonnes: BTreeMap<String, Vec<String>>,
}
fn ordonner(liste: &mut Vec<String>, autorises: &[String]) {
    let mut vus = BTreeSet::new();
    liste.retain(|n| autorises.contains(n) && vus.insert(n.clone()));
    liste.extend(
        autorises
            .iter()
            .filter(|n| vus.insert((*n).clone()))
            .cloned(),
    );
}
pub fn deplacer(liste: &mut Vec<String>, id: &str, position: usize) {
    if let Some(i) = liste.iter().position(|k| k == id) {
        let item = liste.remove(i);
        liste.insert(position.min(liste.len()), item);
    }
}
impl Preferences {
    /// Le dépôt avant un onglet épinglé épingle la vue déplacée, et inversement.
    pub fn inserer(&mut self, id: &str, position: usize) {
        if !self.onglets.iter().any(|k| k == id) {
            return;
        }
        let epingle = self.epingles.contains(id);
        let bord = self.epingles.len() - usize::from(epingle);
        if position < bord {
            self.epingles.insert(id.into());
        }
        if position > bord {
            self.epingles.remove(id);
        }
        deplacer(&mut self.onglets, id, position);
    }
    pub fn verifier(&mut self, r: &Registre) {
        if self.ligne != 0 {
            self.ligne = self.ligne.clamp(24, 56)
        }
        self.largeur = self.largeur.clamp(160, 440);
        self.arbre = if self.arbre == 0 {
            0
        } else {
            self.arbre.clamp(84, 700)
        };
        self.separation = self.separation.clamp(180, 820);
        self.hauteur = self.hauteur.clamp(180, 820);
        if self.disposition >= 8 {
            self.disposition = 6
        }
        ordonner(&mut self.onglets, &r.onglets);
        ordonner(&mut self.volets, &r.volets);
        ordonner(&mut self.groupes, &r.groupes);
        self.epingles.retain(|n| r.onglets.contains(n));
        self.fermes
            .retain(|n| r.onglets.contains(n) && !self.epingles.contains(n));
        if !self.volets.is_empty() && self.volets.iter().all(|n| self.fermes.contains(n)) {
            self.fermes.remove(&self.volets[0]);
        }
        self.reduits.retain(|n| r.groupes.contains(n));
        self.onglets.sort_by_key(|n| !self.epingles.contains(n));
        self.tableaux.retain(|nom, _| r.colonnes.contains_key(nom));
        for (nom, cles) in &r.colonnes {
            let c = self.tableaux.entry(nom.clone()).or_default();
            ordonner(&mut c.ordre, cles);
            c.masquees.retain(|n| cles.contains(n));
            c.largeurs.retain(|n, v| {
                *v = (*v).clamp(64, 720);
                cles.contains(n)
            });
            if let Some(cle) = cles.first() {
                c.masquees.remove(cle);
                deplacer(&mut c.ordre, cle, 0);
            }
        }
    }
    pub fn lire(source: &str, r: &Registre) -> Option<Self> {
        if source.len() > 65536 {
            return None;
        }
        let mut p: Self = serde_json::from_str(source).ok()?;
        p.verifier(r);
        Some(p)
    }
    pub fn enregistrer(&self, r: &Registre) -> Option<String> {
        let mut propre = self.clone();
        propre.verifier(r);
        serde_json::to_string(&propre)
            .ok()
            .filter(|s| s.len() <= 65536)
    }
}
