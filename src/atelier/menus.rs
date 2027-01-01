use super::*;
use std::fmt::Write as _;
fn bouton(op: &str, nom: &str) -> String {
    let icone = crate::icones::bouton(op).unwrap_or_default();
    format!(
        r#"<button type="button" class="link" data-op="{op}">{icone}{}</button>"#,
        crate::rendu::Fragment::texte(nom).html()
    )
}
fn etat(b: bool, nom: &str) -> String {
    format!("{}  {nom}", if b { "✓" } else { "○" })
}
pub fn fermer() {
    for n in tous("#deskPopup") {
        n.remove()
    }
}
fn rang(v: &[String], id: &str) -> usize {
    v.iter().position(|k| k == id).unwrap_or_default()
}
pub fn bouger(v: &mut Vec<String>, id: &str, avant: bool) {
    let i = rang(v, id);
    deplacer(v, id, if avant { i.saturating_sub(1) } else { i + 1 })
}
impl Atelier {
    pub fn menu(&self, genre: &str, k: &str, x: i32, y: i32) {
        fermer();
        let n = creer("div", "");
        n.set_id("deskPopup");
        def(&n, "data-menu", genre);
        def(&n, "data-cle", k);
        def(&n, "role", "dialog");
        def(&n, "aria-label", "Personnaliser le bureau");
        let mut h = String::new();
        let p = &self.p;
        match genre {
            "famille" => {
                h += "<strong>Vues de démonstration</strong>";
                let vues: &[&str] = match k {
                    "Serveur" => &["Postes", "Requetes", "Annuaire"],
                    "Agent" => &["Accueil", "Operations", "wads"],
                    "Paquets" => &["Depot", "Applications", "Lots"],
                    "Outils" => &["Requetes", "Annuaire", "Operations"],
                    _ => &["Postes", "Accueil", "Depot"],
                };
                for id in vues {
                    if let Some(i) = p.onglets.iter().position(|k| k == id) {
                        h += &bouton(&format!("ouvrir-{i}"), &titre(id))
                    }
                }
                h += &bouton("affichage", "Personnaliser le bureau…");
            }
            "tab" => {
                h += &format!(
                    "<strong>{}</strong>",
                    crate::rendu::Fragment::texte(&titre(k)).html()
                );
                h += &bouton("gauche", "←  Déplacer à gauche");
                h += &bouton("droite", "→  Déplacer à droite");
                h += &bouton(
                    "epingle",
                    if p.epingles.contains(k) {
                        "Désépingler"
                    } else {
                        "Épingler"
                    },
                );
                let libre = self.fenetres.contains_key(k);
                if libre {
                    h += &bouton("activer", "Afficher la fenêtre");
                    h += &bouton("reunir", "Rattacher ici");
                } else {
                    h += &bouton("seul", "Afficher seul");
                    h += &bouton("detacher", "Détacher en fenêtre");
                    h += &bouton("placer", "Répartir…");
                }
                h += &bouton("onglets", "Gérer les onglets…");
                if !libre && !p.epingles.contains(k) {
                    h += &bouton("fermer", "Fermer l’onglet")
                }
            }
            "placer" => {
                for (i, (d, nom)) in Disposition::MENU.iter().enumerate() {
                    if i % 4 == 0 {
                        h += if i == 0 {
                            "<strong>Placer la section active</strong>"
                        } else {
                            "<strong>Organiser les sections ouvertes</strong>"
                        };
                        h += "<div class=\"dk-choices\">"
                    }
                    let manque = if d.nombre() > self.visibles().len() {
                        " disabled"
                    } else {
                        ""
                    };
                    write!(h, r#"<button class="link" data-op="plan-{i}"{manque}><i>"#).unwrap();
                    for rect in d.cases(crate::emath::Rect::from_x_y_ranges(0.0..=100., 0.0..=100.))
                    {
                        write!(
                            h,
                            r#"<i style="left:{}%;top:{}%;width:{}%;height:{}%"></i>"#,
                            rect.left(),
                            rect.top(),
                            rect.width(),
                            rect.height()
                        )
                        .unwrap();
                    }
                    write!(h, "</i>{nom}</button>").unwrap();
                    if i % 4 == 3 {
                        h += "</div>"
                    }
                }
                if !self.visibles().is_empty() {
                    h += &bouton("detacher", "Détacher la section active");
                }
                h += &bouton("rassembler", "Rattacher les fenêtres");
                h += &bouton("annuler", "Annuler le dernier changement");
                h += &bouton("affichage", "Personnaliser…");
            }
            "onglets" => {
                h += "<strong>Onglets et fenêtres</strong>";
                for (i, id) in p.onglets.iter().enumerate() {
                    let label = if self.fenetres.contains_key(id) {
                        format!("↙  Rattacher · {}", titre(id))
                    } else {
                        etat(!p.fermes.contains(id), &titre(id))
                    };
                    h += &bouton(&format!("onglet-{i}"), &label)
                }
                h += &bouton("affichage", "←  Affichage");
            }
            "groupes" => {
                h += "<strong>Groupes de navigation</strong>";
                for (i, id) in p.groupes.iter().enumerate() {
                    let Some(g) = tous("#nav .wx-disclosure")
                        .into_iter()
                        .find(|e| attr(e, "aria-controls") == *id)
                    else {
                        continue;
                    };
                    h += "<div class=\"cadre-choix\">";
                    h += &bouton(
                        &format!("groupe-{i}"),
                        &etat(!p.reduits.contains(id), &attr(&g, "aria-label")),
                    );
                    h += &bouton(&format!("monter-{i}"), "↑");
                    h += &bouton(&format!("descendre-{i}"), "↓");
                    h += "</div>"
                }
                h += &bouton("affichage", "←  Affichage");
            }
            "colonnes" => {
                if doc().get_element_by_id(k).is_none() {
                    return msg("Rattachez d’abord la fenêtre du tableau.");
                }
                h += "<strong>Visibilité et ordre des colonnes</strong>";
                let c = &p.tableaux[k];
                for (i, id) in c.ordre.iter().enumerate() {
                    let e = el(&format!("#{k} th[data-column='{id}']"));
                    let label = e.text_content().unwrap_or_default();
                    h += "<div class=\"cadre-choix\">";
                    h += &bouton(
                        &format!("col-{i}"),
                        &etat(!c.masquees.contains(id), label.trim()),
                    );
                    if i != 0 {
                        h += &bouton(&format!("precede-{i}"), "←");
                        h += &bouton(&format!("suit-{i}"), "→")
                    }
                    h += "</div>";
                }
                h += &bouton("origine", "Rétablir ces colonnes");
            }
            _ => {
                h += "<strong>Personnaliser le bureau</strong>";
                h += &bouton("placer", "Répartir les volets…");
                h += &bouton("onglets", "Onglets et fenêtres…");
                h += &bouton("groupes", "Groupes de navigation…");
                h += &bouton("inventaire", "Colonnes de l’inventaire…");
                h += &bouton("depot", "Colonnes du dépôt…");
                for (op, val, texte) in [
                    ("navigation", p.navigation, "Barre latérale"),
                    ("cote", p.droite, "Menu à droite"),
                    ("arbre", p.perimetre, "Arborescence"),
                    ("outils", p.outils, "Actions rapides"),
                    ("sombre", p.sombre, "Thème sombre"),
                    ("compact", p.compact, "Grille compacte"),
                ] {
                    h += &bouton(op, &etat(val, texte))
                }
                let h_ligne = if p.ligne > 0 {
                    p.ligne
                } else if p.compact {
                    24
                } else {
                    31
                };
                h += "<div class=\"cadre-choix\">";
                h += &bouton("normal", &format!("Hauteur des lignes · {h_ligne} px"));
                h += &bouton("moins", "−");
                h += &bouton("plus", "+");
                h += "</div><strong>Au prochain lancement</strong>";
                if !self.reprise.attente.is_empty() {
                    h += &bouton(
                        "reprendre",
                        &format!(
                            "Rouvrir la prochaine fenêtre · {} en attente",
                            self.reprise.attente.len()
                        ),
                    );
                }
                h += &bouton(
                    "memoriser",
                    if self.reprise.desactivee {
                        "Activer et enregistrer les fenêtres"
                    } else {
                        "Enregistrer les fenêtres maintenant"
                    },
                );
                if !self.reprise.desactivee {
                    h += &bouton("oublier", "Oublier et désactiver la reprise");
                }
                h += "<strong>Mes dispositions</strong>";
                for i in 1..=3 {
                    h += "<div class=\"cadre-choix\">";
                    h += &bouton(&format!("rappel-{i}"), &format!("Charger {i}"));
                    h += &bouton(&format!("sauver-{i}"), &format!("Enregistrer {i}"));
                    h += "</div>";
                }
                h += &bouton("annuler", "Annuler la dernière modification");
                h += &bouton("reset", "Restaurer le Trio d’origine");
            }
        }
        n.set_inner_html(&h);
        ajouter(&el("body"), &n);
        let b = n.get_bounding_client_rect();
        css(
            &n,
            "left",
            &format!(
                "{}px",
                (x.min(el("body").client_width() - b.width() as i32 - 8)).max(8)
            ),
        );
        css(
            &n,
            "top",
            &format!(
                "{}px",
                (y.min(el("body").client_height() - b.height() as i32 - 8)).max(8)
            ),
        );
        if let Some(btn) = liste(&n, "button:enabled")
            .first()
            .and_then(|b| b.dyn_ref::<HtmlElement>())
        {
            let _ = btn.focus();
        }
    }
    pub fn commande(&mut self, choix: &str) {
        let n = el("#deskPopup");
        let genre = attr(&n, "data-menu");
        let k = attr(&n, "data-cle");
        let b = n.get_bounding_client_rect();
        let (x, y) = (b.left() as i32, b.top() as i32);
        let scroll = n.scroll_top();
        fermer();
        let mut p = self.p.clone();
        let (op, i) = choix
            .split_once('-')
            .map(|(op, i)| (op, i.parse::<usize>().unwrap_or_default()))
            .unwrap_or((choix, 0));
        let mut suite = matches!(
            op,
            "groupe" | "monter" | "descendre" | "col" | "precede" | "suit" | "onglet"
        );
        match op {
            "placer" | "affichage" | "onglets" | "groupes" => return self.menu(op, &k, x, y),
            "inventaire" | "depot" => {
                return self.menu(
                    "colonnes",
                    if op == "inventaire" {
                        "machineTable"
                    } else {
                        "depotTable"
                    },
                    x,
                    y,
                )
            }
            "plan" => {
                p.disposition = i as u8;
                p.separation = if i == 5 { 667 } else { 500 };
                p.hauteur = 500;
                deplacer(&mut p.volets, &self.actif, 0)
            }
            "seul" => {
                p.disposition = 4;
                self.actif = k.clone();
                deplacer(&mut p.volets, &k, 0)
            }
            "epingle" => {
                if !p.epingles.remove(&k) {
                    p.epingles.insert(k.clone());
                }
            }
            "gauche" | "droite" => {
                let index = rang(&p.onglets, &k);
                p.inserer(
                    &k,
                    if op == "gauche" {
                        index.saturating_sub(1)
                    } else {
                        (index + 1).min(p.onglets.len() - 1)
                    },
                )
            }
            "fermer" => {
                if self.visibles().len() <= 1 {
                    return msg("Gardez au moins un onglet dans la fenêtre.");
                }
                p.fermes.insert(k.clone());
            }
            "detacher" => {
                let id = if genre == "tab" {
                    k
                } else {
                    self.actif.clone()
                };
                return self.detacher(&id, 0, 0);
            }
            "activer" => return self.activer(k),
            "reunir" => return self.rattacher(&k, None),
            "rassembler" => return self.tout_rattacher(),
            "reprendre" => return self.reprendre_suivante(),
            "memoriser" => {
                self.memoriser(true);
                return;
            }
            "oublier" => return self.oublier(),
            "annuler" => return self.annuler(),
            "reset" => {
                self.reinitialiser();
                self.tout_rattacher();
                p = self.origine.clone();
                for d in tous("#deskTree details") {
                    bascule(&d, "open", d.has_attribute("data-defaut"))
                }
                for n in tous("#nav,#deskTabs,#deskTree,.dk-pane") {
                    n.set_scroll_top(0);
                    n.set_scroll_left(0)
                }
                msg("Prêt.");
                self.actif = "Postes".into();
                self.avant = Some(self.p.clone());
                self.p = p;
                self.afficher();
                self.sauver(CLE);
                return;
            }
            "ouvrir" => return self.activer(p.onglets[i].clone()),
            "onglet" => {
                let id = p.onglets[i].clone();
                if self.fenetres.contains_key(&id) {
                    return self.rattacher(&id, None);
                }
                if !p.fermes.remove(&id) {
                    if p.epingles.contains(&id) {
                        return msg("Désépinglez cet onglet avant de le fermer.");
                    }
                    if self.visibles().len() <= 1 {
                        return msg("Gardez au moins un onglet.");
                    }
                    p.fermes.insert(id);
                }
            }
            "groupe" | "monter" | "descendre" => {
                let id = p.groupes[i].clone();
                if op == "groupe" {
                    if !p.reduits.remove(&id) {
                        p.reduits.insert(id);
                    }
                } else {
                    bouger(&mut p.groupes, &id, op == "monter")
                }
            }
            "col" | "precede" | "suit" => {
                let c = p.tableaux.get_mut(&k).unwrap();
                let id = c.ordre[i].clone();
                if i == 0 {
                    return msg("La première colonne identifie chaque ligne.");
                }
                if op == "col" {
                    if !c.masquees.remove(&id) {
                        c.masquees.insert(id);
                    }
                } else {
                    bouger(&mut c.ordre, &id, op == "precede")
                }
            }
            "origine" => {
                p.tableaux.remove(&k);
            }
            "navigation" => p.navigation = !p.navigation,
            "cote" => p.droite = !p.droite,
            "arbre" => p.perimetre = !p.perimetre,
            "outils" => p.outils = !p.outils,
            "compact" => {
                p.ligne = 0;
                p.compact = !p.compact
            }
            "normal" => {
                p.ligne = 0;
                p.compact = false;
                suite = true;
            }
            "plus" | "moins" => {
                let ligne: u16 = if p.ligne > 0 {
                    p.ligne
                } else if p.compact {
                    24
                } else {
                    31
                };
                p.ligne = if op == "plus" { ligne + 1 } else { ligne - 1 };
                p.compact = false;
                suite = true;
            }
            "sombre" => p.sombre = !p.sombre,
            "sauver" => {
                return msg(if self.sauver(&format!("{CLE}.{i}")) {
                    "Disposition enregistrée sur cet appareil."
                } else {
                    "Stockage local indisponible."
                })
            }
            "rappel" => {
                let Some(v) = lire(&format!("{CLE}.{i}"), &self.r) else {
                    return msg("Aucune disposition enregistrée à cet emplacement.");
                };
                self.tout_rattacher();
                p = v;
            }
            _ => suite = false,
        }
        self.appliquer(p);
        if suite {
            self.menu(&genre, &k, x, y);
            el("#deskPopup").set_scroll_top(scroll)
        }
    }
    pub fn annuler(&mut self) {
        if let Some(p) = self.avant.take() {
            self.appliquer(p)
        } else {
            msg("Aucune modification à annuler.")
        }
    }
}
