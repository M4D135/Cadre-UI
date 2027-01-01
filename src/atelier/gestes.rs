use super::*;
use web_sys::PointerEvent;
enum Cible {
    Tab(String, bool),
    Sep(String),
    Col(String, String, bool, f64),
    Groupe(String),
}
pub struct Drag {
    objet: Cible,
    x: i32,
    y: i32,
    actif: bool,
}
fn cible(ev: &Event) -> Option<El> {
    ev.target()?.dyn_into().ok()
}
fn proche(n: &El, sel: &str) -> Option<El> {
    n.closest(sel).ok().flatten()
}
fn position(n: &El) -> (i32, i32) {
    let b = n.get_bounding_client_rect();
    (b.left() as i32, b.bottom() as i32)
}
fn nettoyer() {
    for n in tous("#cadreRepere") {
        n.remove()
    }
    let _ = el("body").class_list().remove_1("cadre-en-cours");
}
fn insertion(x: i32, exclu: &str) -> (usize, f64) {
    let mut fin = 0.;
    let mut i = 0;
    for t in tous("#deskTabs [data-tab-id]") {
        if cle(&t) == exclu || t.has_attribute("hidden") {
            continue;
        }
        let r = t.get_bounding_client_rect();
        if r.width() > 0. {
            if f64::from(x) < r.left() + r.width() / 2. {
                return (i, r.left());
            }
            fin = r.right()
        }
        i += 1
    }
    (i, fin)
}
fn bord(x: i32, y: i32) -> Option<u8> {
    let r = el("#deskStage").get_bounding_client_rect();
    let (x, y) = (x as f64, y as f64);
    if x < r.left() || y < r.top() || x > r.right() || y > r.bottom() {
        return None;
    }
    if x < r.left() + 50. {
        Some(0)
    } else if x > r.right() - 50. {
        Some(1)
    } else if y < r.top() + 38. {
        Some(2)
    } else if y > r.bottom() - 38. {
        Some(3)
    } else {
        None
    }
}
fn repere(x: f64, y: f64, w: f64, h: f64) {
    let n = doc().get_element_by_id("cadreRepere").unwrap_or_else(|| {
        let e = creer("div", "");
        e.set_id("cadreRepere");
        ajouter(&el("body"), &e);
        e
    });
    def(
        &n,
        "style",
        &format!("left:{x}px;top:{y}px;width:{w}px;height:{h}px"),
    )
}
impl Atelier {
    fn debut(&mut self, ev: Event) {
        let Some(n) = cible(&ev) else { return };
        let Some(e) = ev.dyn_ref::<PointerEvent>() else {
            return;
        };
        self.ignorer = false;
        if e.button() != 0 {
            return;
        }
        if proche(&n, "input,textarea,select").is_some() {
            return;
        }
        let objet = if let Some(c) = proche(&n, "[data-tab-key]") {
            Cible::Tab(attr(&c, "data-tab-key"), proche(&c, "#deskStage").is_some())
        } else if let Some(c) = proche(&n, "[data-sep]") {
            Cible::Sep(attr(&c, "data-sep"))
        } else if let Some(c) = proche(&n, "table[data-grille] th[data-column]") {
            Cible::Col(
                proche(&c, "table").unwrap().id(),
                attr(&c, "data-column"),
                proche(&n, ".tw-grip").is_some(),
                c.get_bounding_client_rect().width(),
            )
        } else if let Some(c) = proche(&n, ".wx-disclosure") {
            Cible::Groupe(attr(&c, "aria-controls"))
        } else {
            return;
        };
        let _ = n.set_pointer_capture(e.pointer_id());
        self.drag = Some(Drag {
            objet,
            x: e.client_x(),
            y: e.client_y(),
            actif: false,
        });
    }
    fn mouvement(&mut self, ev: Event) {
        for c in tous("[data-survol]") {
            bascule(&c, "data-survol", false)
        }
        let Some(g) = self.drag.as_mut() else { return };
        let Some(e) = ev.dyn_ref::<PointerEvent>() else {
            return;
        };
        let (x, y) = (e.client_x(), e.client_y());
        if !g.actif && f64::from(x - g.x).hypot(f64::from(y - g.y)) < 7. {
            return;
        }
        g.actif = true;
        let _ = el("body").class_list().add_1("cadre-en-cours");
        let s = el("#deskStage").get_bounding_client_rect();
        let barre = el("#deskStrip").get_bounding_client_rect();
        let nav = el("body>aside").get_bounding_client_rect();
        match &g.objet {
            Cible::Tab(id, _) => {
                if (y as f64) >= barre.top() - 12. && (y as f64) <= barre.bottom() + 12. {
                    repere(insertion(x, id).1, barre.top(), 3., barre.height())
                } else if let Some(k) = bord(x, y) {
                    let (w, h) = (s.width(), s.height());
                    repere(
                        s.left() + if k == 1 { w / 2. } else { 0. },
                        s.top() + if k == 3 { h / 2. } else { 0. },
                        if k < 2 { w / 2. } else { w },
                        if k < 2 { h } else { h / 2. },
                    )
                } else {
                    let cell = doc()
                        .element_from_point(x as f32, y as f32)
                        .and_then(|n| proche(&n, ".dk-cell,.dk-pane"));
                    if let Some(cell) = cell {
                        let r = cell.get_bounding_client_rect();
                        repere(r.left(), r.top(), r.width(), r.height())
                    } else {
                        repere(x as f64, y as f64, 165., 34.)
                    }
                }
            }
            Cible::Sep(k) if k == "y" || k == "arbre" => repere(
                if k == "y" { s.left() } else { nav.left() },
                y as f64,
                if k == "y" { s.width() } else { nav.width() },
                3.,
            ),
            Cible::Groupe(_) => repere(nav.left(), y as f64, nav.width(), 3.),
            _ => repere(x as f64, 60., 3., s.bottom() - 60.),
        }
    }
    fn fin(&mut self, ev: Event) {
        let Some(g) = self.drag.take() else { return };
        nettoyer();
        if !g.actif {
            return;
        }
        self.ignorer = true;
        let e = ev.unchecked_into::<PointerEvent>();
        let (x, y) = (e.client_x(), e.client_y());
        let n = doc().element_from_point(x as f32, y as f32);
        let mut p = self.p.clone();
        let s = el("#deskStage").get_bounding_client_rect();
        match g.objet {
            Cible::Tab(id, volet) => {
                let barre = el("#deskStrip").get_bounding_client_rect();
                if (y as f64) >= barre.top() - 12. && (y as f64) <= barre.bottom() + 12. {
                    let (i, _) = insertion(x, &id);
                    self.agir(Geste::Inserer(&id, i));
                    if volet {
                        self.actif = id;
                        self.agir(Geste::Repartir(Disposition::Seule));
                    }
                    return;
                } else if let Some(k) = bord(x, y) {
                    deplacer(&mut p.volets, &self.actif, 0);
                    let mut actif = id;
                    let sorties: Vec<_> = self.fenetres.keys().map(String::as_str).collect();
                    if p.geste(
                        &mut actif,
                        &sorties,
                        Geste::Repartir(Disposition::MENU[k as usize].0),
                    )
                    .is_err()
                    {
                        return msg("Ouvrez une seconde section pour répartir les volets.");
                    }
                    p.separation = 500;
                    p.hauteur = 500;
                    self.actif = actif;
                } else if let Some(c) = n.and_then(|n| proche(&n, ".dk-cell,.dk-pane")) {
                    let dest = if c.id().is_empty() {
                        attr(&c, "data-pane")
                    } else {
                        c.get_attribute("data-vue").unwrap_or_else(|| c.id())
                    };
                    if let (Some(a), Some(b)) = (
                        p.volets.iter().position(|k| k == &id),
                        p.volets.iter().position(|k| k == &dest),
                    ) {
                        p.volets.swap(a, b);
                        self.actif = id;
                    }
                } else {
                    return self.detacher(&id, e.screen_x(), e.screen_y());
                }
            }
            Cible::Sep(k) => match k.as_str() {
                "x" => p.separation = (((x as f64 - s.left()) / s.width()) * 1000.) as u16,
                "y" => p.hauteur = (((y as f64 - s.top()) / s.height()) * 1000.) as u16,
                "arbre" => p.arbre = (y - 60).max(0) as u16,
                _ => {
                    p.largeur = (if p.droite {
                        el("body").client_width() - x
                    } else {
                        x
                    })
                    .max(0) as u16
                }
            },
            Cible::Groupe(id) => {
                if let Some(g) = n.and_then(|n| proche(&n, "#nav .wx-disclosure")) {
                    if let Some(i) = p
                        .groupes
                        .iter()
                        .position(|k| *k == attr(&g, "aria-controls"))
                    {
                        deplacer(&mut p.groupes, &id, i)
                    }
                }
            }
            Cible::Col(t, id, grip, l) => {
                let c = p.tableaux.get_mut(&t).unwrap();
                if grip {
                    c.largeurs.insert(id, (l + f64::from(x - g.x)) as u16);
                } else if let Some(col) =
                    n.and_then(|n| proche(&n, &format!("#{t} th[data-column]")))
                {
                    if let Some(i) = c.ordre.iter().position(|k| *k == attr(&col, "data-column")) {
                        deplacer(&mut c.ordre, &id, i)
                    }
                }
            }
        }
        self.appliquer(p)
    }
    pub(super) fn activer(&mut self, id: String) {
        if !self.r.volets.contains(&id) {
            return;
        }
        if let Some(w) = self.fenetres.get(&id) {
            if w.closed().unwrap_or(true) {
                self.rattacher(&id, None);
            } else {
                fenetre::activer(w, &titre(&id));
            }
            return;
        }
        self.agir(Geste::Ouvrir(&id));
    }
    fn replier(&self) {
        if let Some(extra) = tous("[data-complement]").pop() {
            bascule(&extra, "data-open", false)
        }
        if let Some(b) = tous("[data-plus]").pop() {
            def(&b, "aria-expanded", "false")
        }
    }
    fn clic(&mut self, ev: Event) {
        if self.ignorer {
            self.ignorer = false;
            ev.prevent_default();
            return;
        }
        let Some(n) = cible(&ev) else { return };
        let corps = el("body");
        if corps.has_attribute("data-bureau") && corps.client_width() <= 760 {
            let ouvert = corps.has_attribute("data-tiroir");
            if proche(&n, "#toggleNav").is_some() {
                menus::fermer();
                bascule(&corps, "data-tiroir", !ouvert);
                return self.navigation();
            }
            if ouvert && (proche(&n, "aside").is_none() || proche(&n, "[data-go]").is_some()) {
                bascule(&corps, "data-tiroir", false);
                self.navigation();
            }
        }
        if let Some(b) = proche(&n, "[data-op]") {
            return self.commande(&attr(&b, "data-op"));
        }
        if proche(&n, "#deskPopup").is_some() {
            return;
        }
        menus::fermer();
        let arbre = el("#deskTree");
        if proche(&n, "#deskTreeToggle").is_some() {
            if !self.p.perimetre {
                let mut p = self.p.clone();
                p.perimetre = true;
                self.appliquer(p);
            }
            bascule(&arbre, "data-open", !arbre.has_attribute("data-open"));
            return;
        }
        if proche(&n, "#deskTree").is_none() {
            bascule(&arbre, "data-open", false)
        }
        if proche(&n, "[data-plus]").is_some() {
            let extra = el("[data-complement]");
            let ouvert = !extra.has_attribute("data-open");
            bascule(&extra, "data-open", ouvert);
            def(
                &el("[data-plus]"),
                "aria-expanded",
                if ouvert { "true" } else { "false" },
            );
            return;
        }
        self.replier();
        let Some(b) = proche(&n, "button") else {
            return;
        };
        let (x, y) = position(&b);
        if b.has_attribute("data-recherche") {
            return self.rechercher();
        }
        if b.has_attribute("data-options") {
            return self.menu("affichage", "", x, y);
        }
        if b.has_attribute("data-detacher") {
            return self.detacher(&self.actif.clone(), 0, 0);
        }
        if b.has_attribute("data-reunir") {
            return self.reunir();
        }
        if let Some(id) = b.get_attribute("data-colonnes") {
            if self.r.colonnes.contains_key(&id) {
                return self.menu("colonnes", &id, x, y);
            }
            return;
        }
        if b.has_attribute("data-deplier") {
            let ouvert = attr(&b, "aria-expanded") == "true";
            def(&b, "aria-expanded", if ouvert { "false" } else { "true" });
            raccourcis();
            return;
        }
        if let Some(t) = proche(&n, ".dk-tab .dk-small") {
            let id = cle(&t.parent_element().unwrap());
            return self.menu("tab", &id, x, y);
        }
        if let Some(id) = b.get_attribute("data-rattacher") {
            return self.rattacher(&id, None);
        }
        for k in ["data-activer", "data-tab-key", "data-go"] {
            let id = attr(&b, k);
            if self.r.volets.contains(&id) {
                return self.activer(id);
            }
        }
        let mut p = self.p.clone();
        match b.id().as_str() {
            "cadreRassembler" => return self.tout_rattacher(),
            "deskArrange" => return self.menu("placer", "", x - 220, y),
            "toggleNav" => p.navigation = !p.navigation,
            _ if b.has_attribute("data-elargir") => {
                let sorties: Vec<_> = self.fenetres.keys().map(String::as_str).collect();
                if p.geste(
                    &mut self.actif,
                    &sorties,
                    Geste::Repartir(Disposition::Seule),
                )
                .is_err()
                {
                    return;
                }
                p.navigation = false;
            }
            "wxTheme" => p.sombre = !p.sombre,
            _ if b.has_attribute("data-family") => {
                return self.menu("famille", &attr(&b, "data-family"), x, y);
            }
            _ if b.class_list().contains("wx-disclosure") => {
                let key = attr(&b, "aria-controls");
                if !p.reduits.remove(&key) {
                    p.reduits.insert(key);
                }
            }
            _ if b.has_attribute("data-cadre") => return self.reunir(),
            _ if proche(&b, "#deskStrip").is_some() => return self.menu("onglets", "", x, y),
            _ => {
                return msg(
                    "Atelier de présentation · les actions métier restent dans l’application.",
                )
            }
        }
        self.appliquer(p);
    }
    fn touche(&mut self, ev: Event) {
        let e = ev.unchecked_into::<KeyboardEvent>();
        let key = e.key();
        if e.ctrl_key()
            && !e.alt_key()
            && !e.is_composing()
            && e.code() == "KeyK"
            && !self.grilles.is_empty()
        {
            e.prevent_default();
            menus::fermer();
            return self.rechercher();
        }
        if key == "Escape" {
            if el("body").has_attribute("data-tiroir") {
                bascule(&el("body"), "data-tiroir", false);
                self.navigation();
                let _ = el("#toggleNav").unchecked_ref::<HtmlElement>().focus();
            }
            self.drag = None;
            bascule(&el("#deskTree"), "data-open", false);
            self.replier();
            menus::fermer();
            nettoyer();
            return;
        }
        if let Some(focus) = doc().active_element() {
            let mode = attr(&focus, "data-sep");
            if !mode.is_empty() && key.starts_with("Arrow") {
                e.prevent_default();
                e.stop_propagation();
                let signe = if key == "ArrowLeft" || key == "ArrowUp" {
                    -1
                } else {
                    1
                };
                let mut p = self.p.clone();
                match mode.as_str() {
                    "x" => p.separation = p.separation.saturating_add_signed(25 * signe),
                    "y" => p.hauteur = p.hauteur.saturating_add_signed(25 * signe),
                    "arbre" => {
                        p.arbre = (el("#deskTree").get_bounding_client_rect().height() as u16)
                            .saturating_add_signed(12 * signe)
                    }
                    _ => {
                        p.largeur = p
                            .largeur
                            .saturating_add_signed((if p.droite { -12 } else { 12 }) * signe)
                    }
                }
                self.appliquer(p);
                if let Some(s) = tous(&format!("[data-sep='{mode}']"))
                    .first()
                    .and_then(|n| n.dyn_ref::<HtmlElement>())
                {
                    let _ = s.focus();
                }
                return;
            }
            if let Some(t) = proche(
                &focus,
                "#deskStage [data-tab-key], #deskTabs [data-tab-key]",
            ) {
                if matches!(
                    key.as_str(),
                    "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End"
                ) {
                    let volet = proche(&t, "#deskStage").is_some();
                    let sel = if volet {
                        "#deskStage [data-tab-key]"
                    } else {
                        "#deskTabs .dk-tab:not([hidden]) [data-tab-key]"
                    };
                    let boutons = tous(sel);
                    let id = attr(&t, "data-tab-key");
                    let i = boutons
                        .iter()
                        .position(|k| attr(k, "data-tab-key") == id)
                        .unwrap_or_default();
                    let j = match key.as_str() {
                        "ArrowLeft" | "ArrowUp" => i.saturating_sub(1),
                        "Home" => 0,
                        "End" => boutons.len() - 1,
                        _ => (i + 1).min(boutons.len() - 1),
                    };
                    if !e.alt_key() {
                        e.prevent_default();
                        if let Some(h) = boutons[j].dyn_ref::<HtmlElement>() {
                            let _ = h.focus();
                        }
                        return;
                    }
                    if volet {
                        e.prevent_default();
                        e.stop_propagation();
                        let mut p = self.p.clone();
                        if let (Some(i), Some(j)) = (
                            p.volets.iter().position(|k| *k == id),
                            p.volets
                                .iter()
                                .position(|k| *k == attr(&boutons[j], "data-tab-key")),
                        ) {
                            p.volets.swap(i, j)
                        }
                        self.appliquer(p);
                        if let Some(h) = tous(&format!("#deskStage [data-tab-key='{id}']"))
                            .first()
                            .and_then(|n| n.dyn_ref::<HtmlElement>())
                        {
                            let _ = h.focus();
                        }
                        return;
                    }
                }
            }
        }
        if !e.alt_key() {
            return;
        }
        match key.as_str() {
            "ArrowLeft" | "ArrowRight" | "Home" | "End" => {
                let Some(t) = doc().active_element().and_then(|n| proche(&n, ".dk-tab")) else {
                    return;
                };
                let id = cle(&t);
                let barre = self.barre();
                let Some(i) = barre.iter().position(|k| *k == id) else {
                    return;
                };
                let dest = match key.as_str() {
                    "Home" => 0,
                    "End" => barre.len() - 1,
                    "ArrowLeft" => i.saturating_sub(1),
                    _ => i + 1,
                };
                e.stop_propagation();
                self.agir(Geste::Inserer(&id, dest));
                if let Some(h) = liste(&t, "button")
                    .first()
                    .and_then(|n| n.dyn_ref::<HtmlElement>())
                {
                    let _ = h.focus();
                }
            }
            _ => match e.code().as_str() {
                "KeyM" => self.menu("placer", "", el("body").client_width() - 310, 95),
                "KeyR" if !e.repeat() => self.reunir(),
                "KeyZ" => self.annuler(),
                "KeyD" if !e.repeat() && !e.ctrl_key() && !e.meta_key() && !e.is_composing() => {
                    if doc().active_element().is_some_and(|n| {
                        proche(&n, "input,textarea,select,[contenteditable=true]").is_some()
                    }) {
                        return;
                    }
                    let id = doc()
                        .active_element()
                        .and_then(|n| proche(&n, "#deskTabs [data-tab-key]"))
                        .map(|t| attr(&t, "data-tab-key"))
                        .unwrap_or_else(|| self.actif.clone());
                    if self.fenetres.contains_key(&id) {
                        self.activer(id)
                    } else {
                        self.detacher(&id, 0, 0)
                    }
                }
                "KeyP" => self.menu("affichage", "", 320, 95),
                _ => return,
            },
        }
        e.prevent_default()
    }
    pub fn detacher(&mut self, id: &str, x: i32, y: i32) {
        self.ouvrir(
            id,
            crate::placement::Zone {
                x,
                y,
                largeur: 980,
                hauteur: 720,
            },
            false,
        )
    }
    pub(super) fn ouvrir(&mut self, id: &str, zone: crate::placement::Zone, reprise: bool) {
        let crate::placement::Zone {
            x,
            y,
            largeur,
            hauteur,
        } = zone;
        if self.fenetres.contains_key(id) || !self.visibles().iter().any(|k| k == id) {
            return;
        }
        let Ok(Some(w)) = win().open_with_url_and_target_and_features(
            "about:blank",
            "_blank",
            &format!("popup,width={largeur},height={hauteur},left={x},top={y}"),
        ) else {
            return msg("Fenêtre bloquée par le navigateur. La vue reste attachée.");
        };
        let Some(d) = w.document() else {
            let _ = w.close();
            return;
        };
        d.set_title(&format!("{} · Cadre UI", titre(id)));
        let style = creer("style", "");
        style.set_text_content(el("style").text_content().as_deref());
        d.head().unwrap().append_child(&style).unwrap();
        let body: El = d.body().unwrap().into();
        body.set_class_name("cadre-fenetre");
        if let Some(h) = d.document_element() {
            def(
                &h,
                "data-theme",
                if self.p.sombre { "dark" } else { "light" },
            )
        }
        let retour = creer("button", "outline");
        def(&retour, "draggable", "true");
        def(
            &retour,
            "title",
            "Glissez ce titre vers la barre des onglets ou cliquez pour rattacher",
        );
        let k = id.to_owned();
        ecouter(&retour, "dragstart", move |a, ev| {
            if let Some(t) = ev.unchecked_into::<web_sys::DragEvent>().data_transfer() {
                t.set_effect_allowed("move");
                if t.set_data("application/x-cadre-onglet", "1").is_ok() {
                    a.retour = Some(k.clone())
                }
            }
        });
        ecouter(&retour, "dragend", |a, _| {
            a.retour = None;
            nettoyer()
        });
        let nom = format!("Rattacher · {}", titre(id));
        def(&retour, "aria-label", &nom);
        def(&retour, "type", "button");
        retour.set_inner_html(&crate::icones::svg(crate::icones::REUNIR));
        let texte = creer("span", "");
        texte.set_text_content(Some(&nom));
        ajouter(&retour, &texte);
        ajouter(&body, &retour);
        fenetre::installer(&body, &w, id);
        if !self.agir(Geste::Detacher(id)) {
            let _ = w.close();
            return;
        }
        let pane = panneau(id);
        bascule(&pane, "hidden", false);
        bascule(&pane, "inert", false);
        ajouter(&body, &pane);
        self.contenus.insert(id.to_owned(), pane);
        let k = id.to_owned();
        ecouter(&retour, "click", move |a, _| a.rattacher(&k, None));
        let k = id.to_owned();
        let retour_natif = id.to_owned();
        ecouter(&w, "cadre-rattacher", move |a, _| {
            a.rattacher(&retour_natif, None)
        });
        ecouter(&w, "pagehide", move |a, _| a.rattacher(&k, None));
        ecouter(&w, "resize", |a, _| {
            for g in &mut a.grilles {
                g.afficher(&a.p)
            }
        });
        self.fenetres.insert(id.to_owned(), w);
        self.reprise.attente.remove(id);
        self.afficher();
        if reprise {
            return;
        }
        self.memoriser(false);
        if let Some(h) = retour.dyn_ref::<HtmlElement>() {
            let _ = h.focus();
        }
    }
    pub fn rattacher(&mut self, id: &str, index: Option<usize>) {
        if !self.fenetres.contains_key(id) {
            return;
        }
        let focus_libre = doc()
            .active_element()
            .is_none_or(|n| n.tag_name() == "BODY" || proche(&n, "#deskTabs").is_some());
        let actif = self.actif.clone();
        let rang = self
            .p
            .onglets
            .iter()
            .take_while(|k| *k != id)
            .filter(|k| !self.p.fermes.contains(*k))
            .count();
        if !self.agir(Geste::Rattacher(id, index.unwrap_or(rang))) {
            return;
        }
        let Some(w) = self.fenetres.remove(id) else {
            return;
        };
        self.retour = None;
        self.p.fermes.remove(id);
        if let Some(v) = self.contenus.remove(id) {
            ajouter(&el("#main .content"), &v)
        }
        let _ = w.close();
        if !focus_libre && self.actif != actif {
            self.actif = actif;
            deplacer(&mut self.p.volets, &self.actif, 0);
        }
        if index.is_some() {
            self.sauver(&self.stockage);
        }
        self.afficher();
        self.memoriser(false);
        if focus_libre
            && doc()
                .active_element()
                .is_none_or(|n| n.tag_name() == "BODY" || proche(&n, "#deskTabs").is_some())
        {
            if let Some(h) = liste(&tab(id), "[data-tab-key]")
                .first()
                .and_then(|n| n.dyn_ref::<HtmlElement>())
            {
                let _ = h.focus();
            }
        }
    }
    pub fn reunir(&mut self) {
        self.reprise.attente.clear();
        if self.fenetres.is_empty() {
            self.memoriser(false);
            self.agir(Geste::Reunir);
            return;
        }
        // Un retour groupé restaure l'ordre complet en une seule transition.
        let mut p = self.p.clone();
        let sorties: Vec<_> = self.fenetres.keys().map(String::as_str).collect();
        if p.geste(&mut self.actif, &sorties, Geste::Reunir).is_err() {
            return;
        }
        self.retour = None;
        for (_, v) in std::mem::take(&mut self.contenus) {
            ajouter(&el("#main .content"), &v)
        }
        for (_, w) in std::mem::take(&mut self.fenetres) {
            let _ = w.close();
        }
        self.p = p;
        self.afficher();
        self.memoriser(false);
        if !self.sauver(&self.stockage) {
            msg("Stockage indisponible. Réglages conservés jusqu’à la fermeture.")
        }
    }
    pub fn tout_rattacher(&mut self) {
        self.reprise.attente.clear();
        for id in self.fenetres.keys().cloned().collect::<Vec<_>>() {
            self.rattacher(&id, None)
        }
    }
}
pub fn installer() {
    let d = doc();
    let barre = el("#deskStrip");
    ecouter(&barre, "dragover", |a, ev| {
        if let Some(id) = &a.retour {
            let ev = ev.unchecked_into::<web_sys::DragEvent>();
            ev.prevent_default();
            if let Some(t) = ev.data_transfer() {
                t.set_drop_effect("move")
            }
            let b = el("#deskStrip").get_bounding_client_rect();
            repere(insertion(ev.client_x(), id).1, b.top(), 3., b.height())
        }
    });
    ecouter(&barre, "drop", |a, ev| {
        if let Some(id) = a.retour.take() {
            let ev = ev.unchecked_into::<web_sys::DragEvent>();
            ev.prevent_default();
            nettoyer();
            if ev
                .data_transfer()
                .is_some_and(|t| t.get_data("application/x-cadre-onglet").as_deref() == Ok("1"))
            {
                a.rattacher(&id, Some(insertion(ev.client_x(), &id).0))
            }
        }
    });
    ecouter(&d, "pointerdown", Atelier::debut);
    ecouter(&d, "pointermove", Atelier::mouvement);
    ecouter(&d, "pointerup", Atelier::fin);
    ecouter(&d, "pointercancel", |a, _| {
        a.drag = None;
        nettoyer()
    });
    ecouter(&d, "keydown", Atelier::touche);
    ecouter(&d, "click", Atelier::clic);
    ecouter(&d, "contextmenu", |a, e| {
        let Some(n) = cible(&e) else { return };
        let m = e.unchecked_into::<MouseEvent>();
        let (x, y) = (m.client_x(), m.client_y());
        if let Some(t) = proche(&n, "[data-tab-key]") {
            m.prevent_default();
            a.menu("tab", &attr(&t, "data-tab-key"), x, y)
        } else if let Some(t) = proche(&n, "table[data-grille] th") {
            m.prevent_default();
            a.menu("colonnes", &proche(&t, "table").unwrap().id(), x, y)
        }
    });
    ecouter(&win(), "resize", |a, _| a.placer());
    ecouter(&win(), "pagehide", |a, _| a.fermer_bureau());
}
