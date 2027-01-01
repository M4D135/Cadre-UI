//! Géométrie locale et réutilisable des fenêtres. L'hôte fournit des zones utiles
//! dans le même système de coordonnées, et les seuls onglets autorisés à sortir.
//! Aucun titre, contenu, identifiant de session ou nom de moniteur n'est requis.
use crate::placement::Zone;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ecran {
    /// Numéro logique stable de l'hôte, ou zéro si le navigateur n'en fournit pas.
    pub numero: u32,
    pub principal: bool,
    pub zone: Zone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fenetre {
    pub ecran: Ecran,
    /// Dernier cadre normal connu, pour pouvoir quitter l'état agrandi.
    pub normale: Zone,
    pub agrandie: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bureau {
    pub version: u8,
    pub principale: Fenetre,
    pub onglets: BTreeMap<String, Fenetre>,
    pub actif: String,
}

fn valide(z: Zone) -> bool {
    z.x.unsigned_abs() <= 1_000_000
        && z.y.unsigned_abs() <= 1_000_000
        && (1..=1_000_000).contains(&z.largeur)
        && (1..=1_000_000).contains(&z.hauteur)
}
impl Bureau {
    fn verifier(&self, autorises: &[String]) -> bool {
        self.version == 1
            && autorises.contains(&self.actif)
            && self.principale.valide()
            && self
                .onglets
                .iter()
                .all(|(id, f)| autorises.contains(id) && f.valide())
    }
    pub fn lire(s: &str, autorises: &[String]) -> Option<Self> {
        if s.len() > 65536 {
            return None;
        }
        serde_json::from_str::<Self>(s)
            .ok()
            .filter(|b| b.verifier(autorises))
    }
    pub fn enregistrer(&self, autorises: &[String]) -> Option<String> {
        if !self.verifier(autorises) {
            return None;
        }
        serde_json::to_string(self)
            .ok()
            .filter(|s| s.len() <= 65536)
    }
}

// Projeter les deux bords indépendamment pour ne pas créer d'interstices.
// Une fenêtre normale débordant sur un autre moniteur garde une barre accessible.
fn axe(x: i32, taille: i32, a: i32, avant: i32, b: i32, apres: i32, min: i32) -> (i32, i32) {
    let projeter = |u: i32| {
        let n = i64::from(u - a) * i64::from(apres);
        ((n + i64::from(avant) / 2).div_euclid(i64::from(avant))).clamp(-1_000_000, 2_000_000)
            as i32
    };
    let debut = projeter(x);
    let largeur = (projeter(x + taille) - debut).clamp(min.clamp(1, apres), apres);
    (b + debut.clamp(0, apres - largeur), largeur)
}

impl Fenetre {
    fn valide(&self) -> bool {
        valide(self.ecran.zone) && valide(self.normale)
    }
    /// Renvoie un cadre normal entièrement accessible et l'état agrandi séparé.
    /// En cas de retrait de l'écran, l'ordre de préférence est l'emplacement
    /// antérieur, puis l'écran principal, puis un écran exploitable.
    pub fn adapter(&self, ecrans: &[Ecran], minimum: (i32, i32)) -> Option<Self> {
        if !self.valide() {
            return None;
        }
        let a = self.ecran.zone;
        let ecran = *ecrans.iter().filter(|e| valide(e.zone)).max_by_key(|e| {
            if self.ecran.numero != 0 && e.numero == self.ecran.numero {
                5
            } else if e.zone == a {
                4
            } else if e.zone.x == a.x && e.zone.y == a.y {
                3
            } else if e.principal {
                2
            } else {
                1
            }
        })?;
        let b = ecran.zone;
        let f = self.normale;
        let (x, largeur) = axe(f.x, f.largeur, a.x, a.largeur, b.x, b.largeur, minimum.0);
        let (y, hauteur) = axe(f.y, f.hauteur, a.y, a.hauteur, b.y, b.hauteur, minimum.1);
        Some(Self {
            ecran,
            normale: Zone {
                x,
                y,
                largeur,
                hauteur,
            },
            agrandie: self.agrandie,
        })
    }
}

impl<'a> crate::Espace<&'a str> {
    /// Adapter une sauvegarde au registre actuel. Appeler au démarrage sur
    /// l'espace déjà autorisé, avant de créer les cadres. Un refus de l'hôte
    /// laisse la section dans le bureau, à son rang. Ne pas rejouer d'action.
    pub fn reprendre_fenetres(
        &mut self,
        plan: &Bureau,
        ecrans: &[Ecran],
        minimum: (i32, i32),
        mut ouvrir: impl FnMut(&'a str, Fenetre) -> bool,
    ) -> Result<Vec<&'a str>, crate::Refus> {
        if self.masque || self.verrou {
            return Err(crate::Refus::Confirmation);
        }
        if plan.version != 1 || !plan.principale.valide() {
            return Err(crate::Refus::Indisponible);
        }
        // Une vue protégée doit rester seule. Ne pas créer de fenêtre système
        // qu'une activation ou un repli du modèle rappellerait immédiatement.
        if self
            .sections
            .iter()
            .any(|s| s.sensible && (s.id == self.actif || s.id == plan.actif))
        {
            return Err(crate::Refus::Protegee);
        }
        let mut reprises = Vec::new();
        for id in self.ordre.clone() {
            if self.fenetres.contains(&id) || self.section(id).is_none_or(|s| s.sensible) {
                continue;
            }
            let Some(f) = plan
                .onglets
                .get(id)
                .and_then(|pos| pos.adapter(ecrans, minimum))
            else {
                continue;
            };
            let mut suivant = self.clone();
            suivant.appliquer(crate::Geste::Detacher(id))?;
            if suivant.fenetres.contains(&id) && ouvrir(id, f) {
                *self = suivant;
                reprises.push(id)
            }
        }
        if let Some(id) = self
            .ordre
            .iter()
            .copied()
            .find(|id| *id == plan.actif && !self.fenetres.contains(id))
        {
            self.activer(id)?;
        }
        Ok(reprises)
    }
}
