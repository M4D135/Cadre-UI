//! Grille virtualisée. Les clés des lignes restent stables quand le tri change.
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Tableau {
    pub coches: BTreeSet<u64>,
    pub courant: Option<u64>,
    ancre: Option<u64>,
    pub tri: usize,
    pub inverse: bool,
    pub apercu: bool,
}
impl Tableau {
    pub(crate) fn retenir(&mut self, existe: impl Fn(u64) -> bool) {
        self.ancre = self.ancre.filter(|id| existe(*id));
        self.courant = self.courant.filter(|id| existe(*id));
        self.coches.retain(|id| existe(*id));
    }
    pub fn choisir(&mut self, ordre: &[u64], id: u64, ajout: bool, plage: bool) {
        let Some(i) = ordre.iter().position(|v| *v == id) else {
            return;
        };
        if plage {
            let Some(j) = self.ancre.and_then(|k| ordre.iter().position(|v| *v == k)) else {
                return;
            };
            self.coches
                .extend(ordre[i.min(j)..=i.max(j)].iter().copied());
        } else {
            self.ancre = Some(id);
            if ajout && !self.coches.insert(id) {
                self.coches.remove(&id);
            }
        }
        self.courant = Some(id);
    }
}
