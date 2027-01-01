//! La position physique reste sous le contrôle du navigateur. Les fenêtres
//! refusées restent dans le bureau, disponibles sur le prochain geste explicite.
use super::*;
use crate::{
    placement::Zone,
    reprise::{Bureau, Ecran, Fenetre},
};
use js_sys::{Function, Promise, Reflect};

#[derive(Default)]
pub(super) struct Memoire {
    pub attente: BTreeMap<String, Fenetre>,
    pub desactivee: bool,
    precedente: Option<Bureau>,
    chargement: bool,
    fermeture: bool,
}

fn ecran(v: &JsValue) -> Option<Ecran> {
    let zone = fenetre::zone(v)?;
    let principal = Reflect::get(v, &"isPrimary".into())
        .ok()
        .and_then(|b| b.as_bool())
        .unwrap_or(zone.x == 0 && zone.y == 0);
    Some(Ecran {
        numero: 0,
        principal,
        zone,
    })
}

fn mesurer(w: &Window, avant: Option<&Fenetre>) -> Option<Fenetre> {
    let ecran = ecran(&w.screen().ok()?.into())?;
    let cadre = Zone {
        x: w.screen_x().ok()?.as_f64()? as i32,
        y: w.screen_y().ok()?.as_f64()? as i32,
        largeur: w.outer_width().ok()?.as_f64()? as i32,
        hauteur: w.outer_height().ok()?.as_f64()? as i32,
    };
    // Le Web n'expose pas l'état Win32. Reconnaître uniquement le remplissage
    // de l'aire disponible, jamais un volet simplement étiré sur un axe.
    let z = ecran.zone;
    let agrandie = [
        (cadre.x, z.x),
        (cadre.y, z.y),
        (cadre.largeur, z.largeur),
        (cadre.hauteur, z.hauteur),
    ]
    .iter()
    .all(|(a, b)| a.abs_diff(*b) <= 2);
    let normale = avant
        .filter(|_| agrandie)
        .and_then(|f| f.adapter(&[ecran], (1, 1)))
        .map_or(cadre, |f| f.normale);
    Some(Fenetre {
        ecran,
        normale,
        agrandie,
    })
}

fn rectangle(f: Fenetre) -> Zone {
    if f.agrandie {
        f.ecran.zone
    } else {
        f.normale
    }
}
fn ajuster(w: &Window, f: Fenetre) {
    let z = rectangle(f);
    let _ = w.move_to(z.x, z.y);
    let _ = w.resize_to(z.largeur, z.hauteur);
    let _ = w.move_to(z.x, z.y);
}

// Ne pas demander une permission au démarrage. En son absence, rester sur
// l'écran accessible. Le sélecteur manuel conserve sa demande explicite.
async fn ecrans() -> Option<Vec<Ecran>> {
    let get = |v: &JsValue, k: &str| Reflect::get(v, &k.into()).ok();
    let w = win();
    let p = get(&get(&w, "navigator")?, "permissions")?;
    let objet = js_sys::Object::new();
    Reflect::set(&objet, &"name".into(), &"window-management".into()).ok()?;
    let reponse = get(&p, "query")?
        .dyn_into::<Function>()
        .ok()?
        .call1(&p, &objet)
        .ok()?;
    let accord = Promise::resolve(&reponse).await.ok()?;
    if get(&accord, "state")?.as_string()?.as_str() != "granted" {
        return None;
    }
    let reponse = get(&w, "getScreenDetails")?
        .dyn_into::<Function>()
        .ok()?
        .call0(&w)
        .ok()?;
    let details = Promise::resolve(&reponse).await.ok()?;
    let liste = fenetre::moniteurs(&details)
        .iter()
        .filter_map(|s| ecran(&s))
        .collect::<Vec<_>>();
    (!liste.is_empty()).then_some(liste)
}

impl Atelier {
    fn cle_fenetres(&self) -> String {
        // Conserver les emplacements du Trio enregistrés avant le bureau partagé.
        if self.stockage == "cadre-ui.trio.v1" {
            "cadre-ui.fenetres.v1".into()
        } else {
            format!("{}.fenetres", self.stockage)
        }
    }

    fn capture(&self) -> Option<Bureau> {
        let ancien = self.reprise.precedente.as_ref();
        let principale = mesurer(&win(), ancien.map(|b| &b.principale))?;
        let mut onglets = self.reprise.attente.clone();
        for (id, w) in &self.fenetres {
            if w.closed().unwrap_or(true) {
                return None;
            }
            let f = mesurer(w, ancien.and_then(|b| b.onglets.get(id)))?;
            onglets.insert(id.clone(), f);
        }
        onglets.retain(|id, _| !self.p.fermes.contains(id));
        Some(Bureau {
            version: 1,
            principale,
            onglets,
            actif: self.actif.clone(),
        })
    }
    pub(super) fn memoriser(&mut self, manuel: bool) {
        if self.reprise.fermeture || self.reprise.chargement || (!manuel && self.reprise.desactivee)
        {
            return;
        }
        let Some(plan) = self.capture() else {
            if manuel {
                msg("Fenêtre indisponible. Réessayez après son ouverture.")
            }
            return;
        };
        if !manuel && self.reprise.precedente.as_ref() == Some(&plan) {
            return;
        }
        let ok = stockage()
            .zip(plan.enregistrer(&self.r.onglets))
            .is_some_and(|(s, v)| s.set_item(&self.cle_fenetres(), &v).is_ok());
        if ok {
            self.reprise.precedente = Some(plan);
            self.reprise.desactivee = false;
            if manuel {
                msg("Fenêtres enregistrées. La reprise automatique est active.")
            }
        } else if manuel {
            msg("Enregistrement impossible sur cet appareil.")
        }
    }
    pub(super) fn oublier(&mut self) {
        if stockage().is_some_and(|s| s.set_item(&self.cle_fenetres(), "off").is_ok()) {
            self.reprise = Memoire {
                desactivee: true,
                ..Default::default()
            };
            msg("Disposition oubliée. Reprise désactivée.")
        } else {
            msg("Stockage local indisponible.")
        }
    }
    pub(super) fn reinitialiser(&mut self) {
        self.reprise.attente.clear();
        self.reprise.chargement = false;
        self.reprise.precedente = None;
    }
    pub(super) fn fermer_bureau(&mut self) {
        self.memoriser(false);
        self.reprise.fermeture = true;
        self.tout_rattacher()
    }
    fn rouvrir(&mut self, id: &str, f: Fenetre) {
        self.ouvrir(id, rectangle(f), true);
        if let Some(w) = self.fenetres.get(id) {
            ajuster(w, f)
        }
    }
    pub(super) fn reprendre_suivante(&mut self) {
        if let Some((id, f)) = self.reprise.attente.clone().into_iter().next() {
            self.rouvrir(&id, f);
            if !self.reprise.attente.is_empty() {
                msg("D’autres fenêtres attendent une autorisation dans Alt + P.")
            }
        }
    }
    fn restaurer(&mut self, plan: Bureau, zones: &[Ecran]) {
        if !self.reprise.chargement {
            return;
        }
        if let Some(f) = plan.principale.adapter(zones, (780, 510)) {
            // Un onglet de navigateur partagé n'est pas une fenêtre du produit.
            if win()
                .opener()
                .is_ok_and(|v| !v.is_null() && !v.is_undefined())
            {
                ajuster(&win(), f)
            }
        }
        self.reprise.precedente = Some(plan.clone());
        for (id, p) in plan.onglets {
            if self.p.fermes.contains(&id) || self.fenetres.contains_key(&id) {
                continue;
            }
            if let Some(f) = p.adapter(zones, (280, 180)) {
                self.reprise.attente.insert(id.clone(), f);
                self.rouvrir(&id, f)
            }
        }
        self.actif = plan.actif;
        self.afficher();
        self.reprise.chargement = false;
        if !self.reprise.attente.is_empty() {
            msg("Ouverture bloquée. Alt + P pour rouvrir les fenêtres en attente.")
        }
    }
}

fn avec(f: impl FnOnce(&mut Atelier)) {
    APP.with(|app| {
        if let Ok(mut a) = app.try_borrow_mut() {
            if let Some(a) = a.as_mut() {
                f(a)
            }
        }
    })
}
pub(super) fn installer() {
    avec(|a| {
        let valeur = stockage().and_then(|s| s.get_item(&a.cle_fenetres()).ok().flatten());
        a.reprise.desactivee = valeur.as_deref() == Some("off");
        if let Some(plan) = valeur.and_then(|v| Bureau::lire(&v, &a.r.onglets)) {
            a.reprise.chargement = true;
            js_sys::futures::spawn_local(async move {
                let zones = ecrans()
                    .await
                    .or_else(|| Some(vec![ecran(&win().screen().ok()?.into())?]));
                avec(|a| {
                    if let Some(zones) = zones {
                        a.restaurer(plan, &zones)
                    } else {
                        a.reprise.chargement = false;
                        msg("Écran indisponible. Reprise suspendue.")
                    }
                })
            })
        }
    });
    // Les déplacements de fenêtre ne déclenchent pas toujours resize.
    let tick = Closure::wrap(Box::new(|| avec(|a| a.memoriser(false))) as Box<dyn FnMut()>);
    if win()
        .set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(), 900)
        .is_ok()
    {
        tick.forget()
    }
}
