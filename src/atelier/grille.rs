//! Les écouteurs restent sur la grille lorsque son volet change de fenêtre.
//! Seul le corps du tableau est recyclé. En-têtes et champs gardent le focus.
use super::*;
use crate::{
    grille::{Colonne, Grille, Ligne},
    rendu::Fragment,
};
use std::{cell::Cell, fmt::Write as _};
use web_sys::HtmlInputElement;

fn texte(x: &str) -> String {
    Fragment::texte(x).html().to_owned()
}
fn trouver(e: &El, q: &str) -> El {
    e.query_selector(q)
        .ok()
        .flatten()
        .expect("Structure de grille")
}
fn proche(e: &El, q: &str) -> Option<El> {
    e.closest(q).ok().flatten()
}
fn valeur(e: &El) -> String {
    e.unchecked_ref::<HtmlInputElement>().value()
}

pub(super) struct Vue {
    modele: Grille,
    root: El,
    zone: El,
    corps: El,
    detail: Option<El>,
    lot: Option<El>,
    volet: String,
    colonnes: Vec<usize>,
    pas: usize,
    // Première et dernière position montées dans le DOM.
    plage: Cell<(usize, usize)>,
}

impl Vue {
    fn charger(root: El) -> Option<Self> {
        let cle = attr(&root, "data-cg");
        let donnees = trouver(&root, "[data-modele]");
        let (cols, lignes): (Vec<Colonne>, Vec<Ligne>) =
            serde_json::from_str(&donnees.text_content()?).ok()?;
        let mut modele = Grille::new(cols, lignes).ok()?;
        if let Some(&id) = modele.vue().first() {
            modele.choisir(id, false, false);
        }
        donnees.remove();
        let volet = attr(&proche(&root, "[data-vue]")?, "data-vue");
        let chercher = |type_vue: &str| tous(&format!("[data-{type_vue}-grille='{cle}']")).pop();
        Some(Self {
            modele,
            zone: trouver(&root, ".cg-zone"),
            corps: trouver(&root, "tbody"),
            detail: chercher("fiche"),
            lot: chercher("lot"),
            root,
            volet,
            colonnes: vec![],
            pas: 34,
            plage: Cell::new((0, 0)),
        })
    }
    pub(super) fn afficher(&mut self, p: &Preferences) {
        let Some(c) = p.tableaux.get(&trouver(&self.root, "table").id()) else {
            return;
        };
        let bouton = trouver(&self.root, "[data-colonnes]");
        let detache = proche(&self.root, ".cadre-fenetre").is_some();
        bascule(&bouton, "disabled", detache);
        def(
            &bouton,
            "title",
            if detache {
                "Rattacher la vue pour modifier les colonnes"
            } else {
                "Afficher, masquer ou déplacer des colonnes"
            },
        );
        let pas_precedent = self.pas;
        let premiere = self.zone.scroll_top().max(0) as usize / pas_precedent;
        self.pas = if p.ligne != 0 {
            usize::from(p.ligne)
        } else if p.compact {
            24
        } else {
            34
        };
        css(&self.root, "--pas", &format!("{}px", self.pas));
        self.colonnes = c
            .ordre
            .iter()
            .filter(|k| !c.masquees.contains(*k))
            .filter_map(|k| self.modele.colonnes().iter().position(|v| v.id == *k))
            .collect();
        if self.pas != pas_precedent {
            self.dessiner(true);
            self.zone.set_scroll_top((premiere * self.pas) as i32);
        }
        self.dessiner(true);
        self.bilan();
    }
    fn dessiner(&self, forcer: bool) {
        let n = self.modele.vue().len();
        let premier = (self.zone.scroll_top().max(0) as usize / self.pas).min(n);
        let nombre = (self.zone.client_height() as usize).div_ceil(self.pas);
        let plage = self.modele.fenetre(premier, nombre, 5);
        let (debut, fin) = (plage.start, plage.end);
        if !forcer && self.plage.get() == (debut, fin) {
            return;
        }
        self.plage.set((debut, fin));
        let espace = |n: usize| {
            if n == 0 {
                String::new()
            } else {
                format!(
                    r#"<tr aria-hidden="true"><td colspan="{}" style="height:{}px"></td></tr>"#,
                    self.colonnes.len(),
                    n * self.pas
                )
            }
        };
        let mut html = espace(debut);
        let t = self.modele.selection();
        for (i, &id) in self.modele.vue()[debut..fin].iter().enumerate() {
            let l = self.modele.ligne(id).unwrap();
            let actif = t.courant == Some(id);
            let coche = if t.coches.contains(&id) {
                " checked"
            } else {
                ""
            };
            write!(
                html,
                r#"<tr data-ligne="{id}" aria-rowindex="{}" aria-current="{actif}">"#,
                debut + i + 2
            )
            .unwrap();
            for &j in &self.colonnes {
                let v = texte(&l.cellules[j]);
                html += "<td><div>";
                if j == 0 {
                    write!(html,r#"<input type="checkbox" data-cocher tabindex="-1" aria-label="Cocher {v}"{coche}>"#).unwrap()
                }
                let classe = if self.modele.colonnes()[j].id == "etat" {
                    "etat"
                } else {
                    ""
                };
                write!(
                    html,
                    r#"<span class="{classe}" title="{v}">{v}</span></div></td>"#
                )
                .unwrap();
            }
            html += "</tr>";
        }
        html += &espace(n - fin);
        self.corps.set_inner_html(&html);
    }
    fn bilan(&self) {
        let m = &self.modele;
        let t = m.selection();
        let visibles = m.vue();
        let n = visibles.len();
        let hors = m.hors_filtre();
        let nb = t.coches.len();
        let courant = t.courant.and_then(|id| m.ligne(id));
        let selection = courant
            .map(|l| {
                let etat = if visibles.contains(&l.id) {
                    ""
                } else {
                    " · hors filtre"
                };
                format!("Sélection · {}{etat}", l.cellules[0])
            })
            .unwrap_or_else(|| "Aucune sélection".into());
        let afficher = |q: &str, val: &str| trouver(&self.root, q).set_text_content(Some(val));
        afficher("[data-courant]", &selection);
        afficher(
            "[data-lot-compte]",
            &format!("Lot · {nb}  /  Hors filtre · {hors}"),
        );
        afficher("output", &format!("{n} / {}", m.total()));
        bascule(&trouver(&self.root, "[data-vide]"), "hidden", n != 0);
        bascule(&trouver(&self.root, "[data-aucun]"), "disabled", nb == 0);
        bascule(&trouver(&self.root, "[data-tout]"), "disabled", n == 0);
        def(
            &trouver(&self.root, "table"),
            "aria-rowcount",
            &(n + 1).to_string(),
        );
        if let Some(contexte) = doc().get_element_by_id("contexte") {
            contexte.set_text_content(Some(&selection));
        }
        if let Some(d) = &self.detail {
            let mut s = String::new();
            if let Some(l) = courant {
                write!(
                    s,
                    r#"<span class="code">{}</span><h2>{}</h2><dl>"#,
                    texte(&l.cellules[0]),
                    texte(l.cellules.get(1).unwrap_or(&l.cellules[0]))
                )
                .unwrap();
                for (col, v) in m.colonnes().iter().zip(&l.cellules).skip(2) {
                    write!(
                        s,
                        "<div><dt>{}</dt><dd>{}</dd></div>",
                        texte(&col.titre),
                        texte(v)
                    )
                    .unwrap()
                }
                s += "</dl>";
            } else {
                s += "Aucune sélection."
            }
            d.set_inner_html(&s);
        }
        if let Some(lot) = &self.lot {
            let mut s = format!("<h2>Lot de travail · {nb}</h2>");
            if nb == 0 {
                s+="<p>Cochez une ligne ou utilisez Ctrl + clic. Maj + clic sélectionne une plage.</p>"
            } else {
                write!(
                    s,
                    "<p>Dans le filtre · {} &nbsp; Hors filtre · {hors}</p><ul>",
                    nb - hors
                )
                .unwrap();
                for &id in t.coches.iter().take(24) {
                    let masque = if visibles.contains(&id) {
                        ""
                    } else {
                        " data-masque"
                    };
                    if let Some(l) = m.ligne(id) {
                        write!(s, "<li{masque}>{}</li>", texte(&l.cellules[0])).unwrap()
                    }
                }
                s += "</ul>";
                if nb > 24 {
                    write!(s, "<p>Et {} autres lignes.</p>", nb - 24).unwrap()
                }
            }
            lot.set_inner_html(&s)
        }
    }
}
impl Vue {
    fn actualiser(&self, depart: bool) {
        if depart {
            self.zone.set_scroll_top(0)
        }
        self.dessiner(true);
        self.bilan();
    }
    fn filtrer(&mut self) {
        let global = valeur(&trouver(&self.root, "[data-filtre]"));
        let mut filtres = vec![String::new(); self.modele.colonnes().len()];
        for champ in liste(&self.root, "[data-filtre-col]") {
            if let Ok(i) = attr(&champ, "data-filtre-col").parse::<usize>() {
                filtres[i] = valeur(&champ);
            }
        }
        let n = filtres.iter().filter(|v| !v.trim().is_empty()).count();
        let label = if n > 0 {
            format!("Filtres ({n})")
        } else {
            "Filtres".into()
        };
        trouver(&self.root, "[data-filtres-col]").set_text_content(Some(&label));
        self.modele.filtrer(&global, &filtres);
        self.actualiser(true);
    }
    fn positionner(&self, id: u64) {
        if let Some(i) = self.modele.vue().iter().position(|k| *k == id) {
            let top = self.zone.scroll_top().max(0) as usize;
            let h = (self.zone.client_height() - trouver(&self.root, "thead").client_height())
                .max(0) as usize;
            if i * self.pas < top {
                self.zone.set_scroll_top((i * self.pas) as i32)
            } else if (i + 1) * self.pas > top + h {
                self.zone.set_scroll_top(((i + 1) * self.pas - h) as i32)
            }
        }
    }
    fn clavier(&mut self, e: &KeyboardEvent) -> Option<u64> {
        if e.is_composing() || e.alt_key() {
            return None;
        }
        let visibles = self.modele.vue();
        let fin = visibles.len().checked_sub(1)?;
        let actuel = self
            .modele
            .selection()
            .courant
            .and_then(|id| visibles.iter().position(|k| *k == id));
        let i = actuel.unwrap_or_default();
        let saut = (self.zone.client_height() as usize / self.pas)
            .saturating_sub(1)
            .max(1);
        let touche = e.key();
        let j = match touche.as_str() {
            "ArrowDown" => actuel.map_or(0, |i| i + 1),
            "ArrowUp" => i.saturating_sub(1),
            "Home" => 0,
            "End" => fin,
            "PageDown" => i + saut,
            "PageUp" => i.saturating_sub(saut),
            " " | "Enter" => actuel?,
            _ => return None,
        }
        .min(fin);
        let id = visibles[j];
        e.prevent_default();
        e.stop_propagation();
        self.modele.choisir(id, touche == " ", e.shift_key());
        self.positionner(id);
        self.actualiser(false);
        self.modele.selection().courant
    }
    fn cliquer(&mut self, n: &El, e: &MouseEvent) -> Option<u64> {
        if let Some(tr) = proche(n, "[data-ligne]") {
            let id = attr(&tr, "data-ligne").parse().ok()?;
            let ajout = e.ctrl_key() || e.meta_key() || n.has_attribute("data-cocher");
            self.modele.choisir(id, ajout, e.shift_key());
            let _ = self.zone.unchecked_ref::<HtmlElement>().focus();
            self.actualiser(false);
            return self.modele.selection().courant;
        }
        if let Some(b) = proche(n, "[data-tri]") {
            let i = attr(&b, "data-tri").parse::<usize>().ok()?;
            let cle = self.modele.colonnes().get(i)?.id.clone();
            self.modele.trier(&cle);
            for th in liste(&self.root, "th") {
                let _ = th.remove_attribute("aria-sort");
            }
            def(
                &proche(&b, "th")?,
                "aria-sort",
                if self.modele.tri_inverse() {
                    "descending"
                } else {
                    "ascending"
                },
            );
            self.actualiser(true);
        } else if n.has_attribute("data-filtres-col") {
            let actif = !self.root.has_attribute("data-filtres");
            bascule(&self.root, "data-filtres", actif);
            def(n, "aria-pressed", if actif { "true" } else { "false" });
            self.dessiner(true)
        } else if n.has_attribute("data-effacer") {
            for c in liste(&self.root, "input[type=search]") {
                c.unchecked_ref::<HtmlInputElement>().set_value("");
            }
            self.filtrer()
        } else if n.has_attribute("data-tout") {
            self.modele.cocher_visibles();
            self.actualiser(false);
        } else if n.has_attribute("data-aucun") {
            self.modele.vider_lot();
            self.actualiser(false);
        }
        None
    }
}
impl Atelier {
    pub(super) fn rechercher(&mut self) {
        let Some(g) = self
            .grilles
            .iter()
            .find(|g| g.volet == self.actif)
            .or(self.grilles.first())
        else {
            return;
        };
        let champ = trouver(&g.root, "[data-filtre]");
        self.activer(g.volet.clone());
        let champ = champ.unchecked_ref::<HtmlInputElement>();
        let _ = champ.focus();
        champ.select();
    }
    fn selection(&mut self, id: u64, ouvrir: bool) {
        if !el("body").has_attribute("data-collection") {
            return;
        }
        let valeur = id.to_string();
        for i in [1, 2] {
            let k = &self.r.volets[i];
            let vue = self.contenus.get(k).cloned().unwrap_or_else(|| panneau(k));
            for fiche in liste(&vue, "[data-fiche]") {
                bascule(&fiche, "hidden", attr(&fiche, "data-fiche") != valeur);
            }
            vue.set_scroll_top(0);
        }
        if ouvrir
            && el("body").has_attribute("data-seule")
            && !self.contenus.contains_key(&self.r.volets[0])
        {
            self.activer(self.r.volets[1].clone());
        }
        msg("Sélection mise à jour.");
    }
}
pub(super) fn charger() -> Vec<Vue> {
    let grilles: Vec<_> = tous("[data-cg]")
        .into_iter()
        .filter_map(Vue::charger)
        .collect();
    if !grilles.is_empty() {
        bascule(&el("[data-recherche]"), "hidden", false)
    }
    for (i, g) in grilles.iter().enumerate() {
        ecouter(&g.zone, "scroll", move |a, _| a.grilles[i].dessiner(false));
        ecouter(&g.zone, "keydown", move |a, e| {
            let k = e.unchecked_into::<KeyboardEvent>();
            if k.target()
                .is_some_and(|t| t.unchecked_ref::<El>() == &a.grilles[i].zone)
            {
                if let Some(id) = a.grilles[i].clavier(&k) {
                    a.selection(id, k.key() == "Enter")
                }
            }
        });
        ecouter(&g.root, "input", move |a, e| {
            if e.target().is_some_and(|t| {
                t.unchecked_ref::<El>().has_attribute("data-filtre")
                    || t.unchecked_ref::<El>().has_attribute("data-filtre-col")
            }) {
                a.grilles[i].filtrer()
            }
        });
        ecouter(&g.root, "click", move |a, e| {
            let Some(t) = e.target() else { return };
            let n = t.unchecked_into::<El>();
            if n.has_attribute("data-colonnes") {
                return;
            }
            e.stop_propagation();
            if a.ignorer {
                a.ignorer = false;
                return;
            }
            menus::fermer();
            let souris = e.unchecked_into::<MouseEvent>();
            if let Some(id) = a.grilles[i].cliquer(&n, &souris) {
                a.selection(
                    id,
                    !souris.ctrl_key()
                        && !souris.meta_key()
                        && !souris.shift_key()
                        && !n.has_attribute("data-cocher"),
                )
            }
        })
    }
    grilles
}
