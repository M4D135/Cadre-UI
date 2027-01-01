//! Cadre UI. Le produit garde les données, l’autorisation et les actions métier.
//! Le bureau ne détient que les identifiants des sections et leur disposition.
pub use emath;
use emath::{pos2, Rect};
pub mod icones;
pub mod placement;
pub mod rendu;
pub mod reprise;

pub type Id = &'static str;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Section<K = Id> {
    pub id: K,
    pub titre: &'static str,
    pub menu: &'static str,
    /// Une section sensible reste seule dans la fenêtre principale.
    pub sensible: bool,
}
impl<'a> Section<&'a str> {
    pub const fn new(id: &'a str, titre: &'static str, menu: &'static str) -> Self {
        Self {
            id,
            titre,
            menu,
            sensible: false,
        }
    }
    pub const fn sensible(mut self) -> Self {
        self.sensible = true;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    Seule,
    Gauche,
    Droite,
    Haut,
    Bas,
    DeuxTiers,
    Trio,
    Quarts,
}

impl Disposition {
    pub const MENU: [(Self, &'static str); 8] = [
        (Self::Gauche, "Gauche"),
        (Self::Droite, "Droite"),
        (Self::Haut, "Haut"),
        (Self::Bas, "Bas"),
        (Self::Seule, "Réunir"),
        (Self::DeuxTiers, "Deux tiers"),
        (Self::Trio, "Trio"),
        (Self::Quarts, "Quarts"),
    ];
    pub fn nombre(self) -> usize {
        match self {
            Self::Seule => 1,
            Self::Trio => 3,
            Self::Quarts => 4,
            _ => 2,
        }
    }
    pub fn cases(self, r: Rect) -> Vec<Rect> {
        let part = |a: f32, b: f32, c: f32, d: f32| {
            Rect::from_min_max(
                pos2(r.left() + a * r.width(), r.top() + b * r.height()),
                pos2(r.left() + c * r.width(), r.top() + d * r.height()),
            )
        };
        let g = part(0., 0., 0.5, 1.);
        let d = part(0.5, 0., 1., 1.);
        let h = part(0., 0., 1., 0.5);
        let b = part(0., 0.5, 1., 1.);
        let hd = part(0.5, 0., 1., 0.5);
        let bd = part(0.5, 0.5, 1., 1.);
        match self {
            Self::Seule => vec![r],
            Self::Gauche => vec![g, d],
            Self::Droite => vec![d, g],
            Self::Haut => vec![h, b],
            Self::Bas => vec![b, h],
            Self::DeuxTiers => vec![part(0., 0., 2. / 3., 1.), part(2. / 3., 0., 1., 1.)],
            Self::Trio => vec![g, hd, bd],
            Self::Quarts => vec![part(0., 0., 0.5, 0.5), hd, part(0., 0.5, 0.5, 1.), bd],
        }
    }
}
#[derive(Clone, PartialEq, Debug)]
struct Plan<K = Id> {
    forme: Disposition,
    vues: Vec<K>,
}
impl<K> Plan<K> {
    fn vide() -> Self {
        Self {
            forme: Disposition::Seule,
            vues: Vec::new(),
        }
    }
    fn seul(id: K) -> Self {
        Self {
            forme: Disposition::Seule,
            vues: vec![id],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Geste<K = Id> {
    Ouvrir(K),
    Epingler(K),
    Fermer(K),
    Inserer(K, usize),
    Detacher(K),
    Rattacher(K, usize),
    Repartir(Disposition),
    Annuler,
    Reunir,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refus {
    Inconnue,
    Derniere,
    Protegee,
    Confirmation,
    Indisponible,
}

/// Une sélection dans la barre peut rappeler une fenêtre déjà détachée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination<K = Id> {
    Bureau,
    Fenetre(K),
}

#[derive(Clone)]
pub struct Espace<K = Id> {
    sections: Vec<Section<K>>,
    // Les fenêtres détachées conservent leur position dans la barre complète.
    ordre: Vec<K>,
    attaches: Vec<K>,
    epingles: Vec<K>,
    fenetres: Vec<K>,
    actif: K,
    plan: Plan<K>,
    avant: Option<Plan<K>>,
    verrou: bool,
    masque: bool,
}
impl<'a> Espace<&'a str> {
    /// Fournir exclusivement les sections autorisées pour cette session.
    pub fn new(sections: &[Section<&'a str>]) -> Result<Self, Refus> {
        let actif = sections.first().ok_or(Refus::Inconnue)?.id;
        let mut ordre = vec![];
        for s in sections {
            if s.id.is_empty() || ordre.contains(&s.id) {
                return Err(Refus::Inconnue);
            }
            ordre.push(s.id);
        }
        Ok(Self {
            sections: sections.to_vec(),
            attaches: ordre.clone(),
            ordre,
            epingles: vec![actif],
            fenetres: vec![],
            actif,
            plan: Plan::seul(actif),
            avant: None,
            verrou: false,
            masque: false,
        })
    }
    pub fn actif(&self) -> &'a str {
        self.actif
    }
    /// Tous les onglets ouverts, y compris les raccourcis des fenêtres détachées.
    pub fn onglets(&self) -> &[&'a str] {
        &self.ordre
    }
    /// Sous-ensemble qui peut participer à la mosaïque du bureau.
    pub fn onglets_attaches(&self) -> &[&'a str] {
        &self.attaches
    }
    pub fn fenetres(&self) -> &[&'a str] {
        &self.fenetres
    }
    pub fn volets(&self) -> &[&'a str] {
        &self.plan.vues
    }
    pub fn disposition(&self) -> Disposition {
        self.plan.forme
    }
    pub fn section(&self, id: &'a str) -> Option<Section<&'a str>> {
        self.sections.iter().copied().find(|s| s.id == id)
    }
    pub fn epingle(&self, id: &'a str) -> bool {
        self.epingles.contains(&id)
    }
    pub fn confirmation(&mut self, active: bool) {
        self.verrou = active
    }
    pub fn masquer(&mut self, masque: bool) {
        self.masque = masque;
        if masque {
            self.rassembler();
            self.avant = None;
        }
    }
    fn rassembler(&mut self) {
        self.fenetres.clear();
        self.actualiser_barre();
        self.plan = Plan::seul(self.actif);
    }
    fn actualiser_barre(&mut self) {
        self.ordre.sort_by_key(|id| !self.epingles.contains(id));
        self.attaches.clone_from(&self.ordre);
        self.attaches.retain(|id| !self.fenetres.contains(id));
    }
    fn inserer(&mut self, id: &'a str, index: usize) {
        self.ordre.retain(|&k| k != id);
        self.ordre.insert(index.min(self.ordre.len()), id);
        self.actualiser_barre();
    }
    fn verifier(&self, id: &'a str) -> Result<(), Refus> {
        self.ordre
            .contains(&id)
            .then_some(())
            .ok_or(Refus::Inconnue)
    }
    /// Un titre détaché cible sa fenêtre sans perturber le bureau.
    pub fn activer(&mut self, id: &'a str) -> Result<Destination<&'a str>, Refus> {
        if self.verrou || self.masque {
            return Err(Refus::Confirmation);
        }
        let section = self.section(id).ok_or(Refus::Inconnue)?;
        if self.fenetres.contains(&id) {
            return Ok(Destination::Fenetre(id));
        }
        if !self.ordre.contains(&id) {
            self.ordre.push(id);
            self.actualiser_barre();
        }
        if !self.plan.vues.contains(&id) {
            self.plan = Plan::seul(id);
            self.avant = None;
        }
        self.actif = id;
        if section.sensible {
            self.rassembler();
            self.avant = None;
        }
        Ok(Destination::Bureau)
    }
    fn retirer(&mut self, id: &'a str, detacher: bool) -> Result<(), Refus> {
        self.verifier(id)?;
        if self.fenetres.contains(&id) {
            return Err(if detacher {
                Refus::Inconnue
            } else {
                Refus::Indisponible
            });
        }
        if detacher {
            self.fenetres.push(id);
        } else {
            if self.ordre.len() < 2 {
                return Err(Refus::Derniere);
            }
            self.ordre.retain(|&k| k != id);
        }
        self.actualiser_barre();
        if self.attaches.is_empty() {
            self.actif = self.ordre[0];
            self.plan = Plan::vide();
            self.avant = None;
            return Ok(());
        }
        if self.actif == id {
            self.actif = self.attaches[0];
            if self.section(self.actif).is_some_and(|s| s.sensible) {
                self.rassembler();
                self.avant = None;
            }
        }
        if self.plan.vues.contains(&id) {
            self.plan = Plan::seul(self.actif);
            self.avant = None;
        } else if self.avant.as_ref().is_some_and(|p| p.vues.contains(&id)) {
            self.avant = None;
        }
        Ok(())
    }
    fn calcul(&self, forme: Disposition, priorite: &[&str]) -> Result<Plan<&'a str>, Refus> {
        if self.attaches.is_empty() {
            return Err(Refus::Indisponible);
        }
        if forme == Disposition::Seule {
            return Ok(Plan::seul(self.actif));
        }
        if self.section(self.actif).is_none_or(|s| s.sensible) {
            return Err(Refus::Protegee);
        }
        let mut autres: Vec<_> = self
            .attaches
            .iter()
            .copied()
            .filter(|&id| id != self.actif && self.section(id).is_some_and(|s| !s.sensible))
            .collect();
        if !priorite.is_empty() {
            autres.sort_by_key(|id| priorite.iter().position(|k| k == id).unwrap_or(usize::MAX));
        }
        let vues = std::iter::once(self.actif)
            .chain(autres)
            .take(forme.nombre())
            .collect::<Vec<_>>();
        if vues.len() != forme.nombre() {
            return Err(Refus::Indisponible);
        }
        Ok(Plan { forme, vues })
    }
    /// Un seul chemin pour les gestes du clavier, des menus et du glisser-déposer.
    pub fn appliquer(&mut self, g: Geste<&'a str>) -> Result<(), Refus> {
        self.appliquer_avec_ordre(g, &[])
    }
    /// Pour la répartition, les volets peuvent suivre un ordre distinct de la barre.
    /// Les clés absentes, protégées, fermées ou détachées ne sont jamais ajoutées.
    pub fn appliquer_avec_ordre(
        &mut self,
        g: Geste<&'a str>,
        priorite: &[&str],
    ) -> Result<(), Refus> {
        use Geste::*;
        if self.masque || self.verrou {
            return Err(Refus::Confirmation);
        }
        match g {
            Ouvrir(id) => {
                self.activer(id)?;
            }
            Epingler(id) => {
                self.verifier(id)?;
                if self.epingle(id) {
                    self.epingles.retain(|i| *i != id)
                } else {
                    self.epingles.push(id)
                }
                self.actualiser_barre()
            }
            Fermer(id) => {
                if self.epingle(id) {
                    return Err(Refus::Protegee);
                }
                self.retirer(id, false)?
            }
            Inserer(id, index) => {
                self.verifier(id)?;
                self.inserer(id, index)
            }
            Detacher(id) => {
                if self.section(id).ok_or(Refus::Inconnue)?.sensible
                    || self.section(self.actif).is_some_and(|s| s.sensible)
                {
                    return Err(Refus::Protegee);
                }
                self.retirer(id, true)?
            }
            Rattacher(id, index) => {
                if !self.fenetres.contains(&id) {
                    return Err(Refus::Inconnue);
                }
                self.fenetres.retain(|i| *i != id);
                self.inserer(id, index);
                if self.plan.forme == Disposition::Seule {
                    self.actif = id;
                    self.plan = Plan::seul(id);
                    self.avant = None;
                }
            }
            Repartir(forme) => {
                let plan = self.calcul(forme, priorite)?;
                if plan != self.plan {
                    self.avant = Some(std::mem::replace(&mut self.plan, plan))
                }
            }
            Annuler => {
                self.plan = self.avant.take().ok_or(Refus::Indisponible)?;
                if !self.plan.vues.contains(&self.actif) {
                    self.actif = self.plan.vues[0]
                }
            }
            Reunir => {
                if self.plan.forme != Disposition::Seule
                    || (!self.fenetres.is_empty()
                        && self.avant.is_none()
                        && !self.plan.vues.is_empty())
                {
                    self.avant = Some(self.plan.clone());
                }
                self.rassembler();
            }
        }
        Ok(())
    }
}

mod tableau;
pub use tableau::Tableau;
#[cfg(all(feature = "atelier", target_arch = "wasm32"))]
mod atelier;
pub mod bureau;
pub mod grille;
pub mod preferences;

#[cfg(all(windows, feature = "hote"))]
pub mod hote;
