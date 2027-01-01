//! Cadre UI. Le produit garde les données, l’autorisation et les actions métier.
//! Le bureau ne détient que les identifiants des sections et leur disposition.
pub use emath;
use emath::{pos2, Rect};
pub mod icones;
pub mod placement;
pub mod rendu;

pub type Id = &'static str;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Section {
    pub id: Id,
    pub titre: &'static str,
    pub menu: &'static str,
    /// Une section sensible reste seule dans la fenêtre principale.
    pub sensible: bool,
}
impl Section {
    pub const fn new(id: Id, titre: &'static str, menu: &'static str) -> Self {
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
struct Plan {
    forme: Disposition,
    vues: Vec<Id>,
}
impl Plan {
    fn seul(id: Id) -> Self {
        Self {
            forme: Disposition::Seule,
            vues: vec![id],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Geste {
    Ouvrir(Id),
    Epingler(Id),
    Fermer(Id),
    Inserer(Id, usize),
    Detacher(Id),
    Rattacher(Id, usize),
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

pub struct Espace {
    sections: Vec<Section>,
    // L'ordre inclut les fenêtres détachées. La barre n'affiche que les onglets attachés.
    ordre: Vec<Id>,
    barre: Vec<Id>,
    epingles: Vec<Id>,
    fenetres: Vec<Id>,
    actif: Id,
    plan: Plan,
    avant: Option<Plan>,
    verrou: bool,
    masque: bool,
}
impl Espace {
    /// Fournir exclusivement les sections autorisées pour cette session.
    pub fn new(sections: &[Section]) -> Result<Self, Refus> {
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
            barre: ordre.clone(),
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
    pub fn actif(&self) -> Id {
        self.actif
    }
    pub fn onglets(&self) -> &[Id] {
        &self.barre
    }
    pub fn fenetres(&self) -> &[Id] {
        &self.fenetres
    }
    pub fn volets(&self) -> &[Id] {
        &self.plan.vues
    }
    pub fn disposition(&self) -> Disposition {
        self.plan.forme
    }
    pub fn section(&self, id: Id) -> Option<Section> {
        self.sections.iter().copied().find(|s| s.id == id)
    }
    pub fn epingle(&self, id: Id) -> bool {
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
        self.barre.clone_from(&self.ordre);
        self.barre.retain(|id| !self.fenetres.contains(id));
    }
    fn inserer(&mut self, id: Id, index: usize) {
        // Repérer la destination dans l'ordre complet avant de déplacer le titre.
        // Au rattachement, l'onglet est déjà sorti de la liste des fenêtres.
        let index = index.min(self.ordre.len() - self.fenetres.len() - 1);
        let cible = self
            .ordre
            .iter()
            .enumerate()
            .filter(|(_, k)| !self.fenetres.contains(k))
            .nth(index)
            .map_or(self.ordre.len() - 1, |(i, _)| i);
        self.ordre.retain(|&k| k != id);
        self.ordre.insert(cible, id);
        self.actualiser_barre();
    }
    fn verifier(&self, id: Id) -> Result<(), Refus> {
        if self.barre.contains(&id) {
            Ok(())
        } else {
            Err(Refus::Inconnue)
        }
    }
    fn retirer(&mut self, id: Id, detacher: bool) -> Result<(), Refus> {
        self.verifier(id)?;
        if self.barre.len() < 2 {
            return Err(Refus::Derniere);
        }
        if detacher {
            self.fenetres.push(id);
        } else {
            self.ordre.retain(|&k| k != id);
        }
        self.actualiser_barre();
        if self.actif == id {
            self.actif = self.barre[0];
        }
        if self.plan.vues.contains(&id) {
            self.plan = Plan::seul(self.actif);
            self.avant = None;
        } else if self.avant.as_ref().is_some_and(|p| p.vues.contains(&id)) {
            self.avant = None;
        }
        Ok(())
    }
    fn calcul(&self, forme: Disposition) -> Result<Plan, Refus> {
        if forme == Disposition::Seule {
            return Ok(Plan::seul(self.actif));
        }
        if self.section(self.actif).is_none_or(|s| s.sensible) {
            return Err(Refus::Protegee);
        }
        let vues =
            std::iter::once(self.actif)
                .chain(self.barre.iter().copied().filter(|&id| {
                    id != self.actif && self.section(id).is_some_and(|s| !s.sensible)
                }))
                .take(forme.nombre())
                .collect::<Vec<_>>();
        if vues.len() != forme.nombre() {
            return Err(Refus::Indisponible);
        }
        Ok(Plan { forme, vues })
    }
    /// Un seul chemin pour les gestes du clavier, des menus et du glisser-déposer.
    pub fn appliquer(&mut self, g: Geste) -> Result<(), Refus> {
        use Geste::*;
        if self.masque || self.verrou {
            return Err(Refus::Confirmation);
        }
        match g {
            Ouvrir(id) => {
                self.section(id).ok_or(Refus::Inconnue)?;
                if self.fenetres.contains(&id) {
                    return Err(Refus::Indisponible);
                }
                if !self.ordre.contains(&id) {
                    self.ordre.push(id);
                    self.actualiser_barre()
                }
                if !self.plan.vues.contains(&id) {
                    self.plan = Plan::seul(id);
                    self.avant = None
                }
                self.actif = id;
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
                if self.section(id).ok_or(Refus::Inconnue)?.sensible {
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
                let plan = self.calcul(forme)?;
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
                self.avant = Some(self.plan.clone());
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
pub mod preferences;
