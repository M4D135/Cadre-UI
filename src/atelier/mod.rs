//! Atelier hors ligne. Cette couche ne possède aucun canal de commande métier.
use crate::{
    preferences::{deplacer, Preferences, Registre},
    Disposition, Geste,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Document, Element as El, Event, HtmlElement, KeyboardEvent, MouseEvent, Window};
mod fenetre;
mod gestes;
mod grille;
mod menus;
mod reprise;

thread_local! {static APP:RefCell<Option<Atelier>>=const{RefCell::new(None)};}
fn win() -> Window {
    web_sys::window().unwrap()
}
fn doc() -> Document {
    win().document().unwrap()
}
fn el(q: &str) -> El {
    doc()
        .query_selector(q)
        .unwrap()
        .unwrap_or_else(|| panic!("Composant absent {q}"))
}
fn liste(parent: &El, q: &str) -> Vec<El> {
    let ns = parent.query_selector_all(q).unwrap();
    (0..ns.length())
        .filter_map(|i| ns.get(i)?.dyn_into().ok())
        .collect()
}
fn tous(q: &str) -> Vec<El> {
    liste(&doc().document_element().unwrap(), q)
}
fn attr(n: &El, k: &str) -> String {
    n.get_attribute(k).unwrap_or_default()
}
fn def(n: &El, k: &str, v: &str) {
    let _ = n.set_attribute(k, v);
}
fn bascule(n: &El, k: &str, b: bool) {
    if b {
        def(n, k, "")
    } else {
        let _ = n.remove_attribute(k);
    }
}
fn css(n: &El, k: &str, v: &str) {
    if let Some(h) = n.dyn_ref::<HtmlElement>() {
        let _ = h.style().set_property(k, v);
    }
}
fn msg(s: &str) {
    el("#status").set_text_content(Some(s))
}
// Le gabarit contient aussi les raccourcis repliés. Seule la rangée qui tient
// dans le volet reste ouverte. Aucune information du parc n'est demandée.
fn raccourcis() {
    let Some(plus) = tous("[data-deplier]").pop() else {
        return;
    };
    let liste = tous("[data-raccourcis] [data-raccourci]");
    let ouvert = attr(&plus, "aria-expanded") == "true";
    for item in &liste {
        bascule(item, "hidden", false);
    }
    let top = el("[data-raccourcis]").get_bounding_client_rect().top();
    let visibles = liste
        .iter()
        .take_while(|item| item.get_bounding_client_rect().top() < top + 1.)
        .count();
    let reste = liste.len() - visibles;
    if !ouvert {
        for item in &liste[visibles..] {
            bascule(item, "hidden", true);
        }
    }
    let (nom, label) = if ouvert {
        ("Réduire les raccourcis".to_owned(), "Moins".to_owned())
    } else {
        (
            format!("Afficher les {reste} autres raccourcis"),
            format!("+ {reste}"),
        )
    };
    bascule(&plus, "hidden", reste == 0 && !ouvert);
    def(&plus, "aria-label", &nom);
    def(&plus, "title", &nom);
    el("[data-deplier] span").set_text_content(Some(&label));
}
fn creer(tag: &str, classe: &str) -> El {
    let e = doc().create_element(tag).unwrap();
    e.set_class_name(classe);
    e
}
fn ajouter(p: &El, n: &El) {
    p.append_child(n).unwrap();
}
fn cle(n: &El) -> String {
    attr(n, "data-tab-id")
}
fn tab(id: &str) -> El {
    el(&format!("#deskTabs [data-tab-id='{id}']"))
}
fn panneau(id: &str) -> El {
    doc()
        .get_element_by_id(&format!("vue-{id}"))
        .or_else(|| doc().get_element_by_id(id))
        .expect("Vue déclarée absente")
}
fn titre(id: &str) -> String {
    let b = &liste(&tab(id), "[data-tab-key]")[0];
    b.get_attribute("data-titre")
        .unwrap_or_else(|| attr(b, "title"))
}
fn stockage() -> Option<web_sys::Storage> {
    win().local_storage().ok().flatten()
}
fn lire(k: &str, r: &Registre) -> Option<Preferences> {
    Preferences::lire(&stockage()?.get_item(k).ok()??, r)
}
fn ecouter(d: &web_sys::EventTarget, n: &str, f: impl Fn(&mut Atelier, Event) + 'static) {
    let cb = Closure::wrap(Box::new(move |ev: Event| {
        APP.with(|a| {
            if let Ok(mut app) = a.try_borrow_mut() {
                if let Some(app) = app.as_mut() {
                    f(app, ev)
                }
            }
        })
    }) as Box<dyn FnMut(Event)>);
    d.add_event_listener_with_callback(n, cb.as_ref().unchecked_ref())
        .unwrap();
    let _ = cb.into_js_value();
}
struct Atelier {
    grilles: Vec<grille::Vue>,
    stockage: String,
    origine: Preferences,
    r: Registre,
    p: Preferences,
    avant: Option<Preferences>,
    actif: String,
    drag: Option<gestes::Drag>,
    ignorer: bool,
    fenetres: BTreeMap<String, Window>,
    retour: Option<String>,
    contenus: BTreeMap<String, El>,
    reprise: reprise::Memoire,
}
impl Atelier {
    fn defaut(r: &Registre) -> Preferences {
        let mut p = Preferences::default();
        if let Some(id) = r.onglets.first() {
            p.epingles.insert(id.clone());
        }
        if r.onglets.len() < 3 {
            p.disposition = 4;
        }
        for e in tous("#nav .wx-disclosure") {
            if attr(&e, "aria-expanded") == "false" {
                p.reduits.insert(attr(&e, "aria-controls"));
            }
        }
        p.verifier(r);
        p
    }
    fn init() -> Self {
        let mut r = Registre {
            onglets: tous("#deskTabs [data-tab-id]").iter().map(cle).collect(),
            volets: tous("#deskStage [data-pane]")
                .iter()
                .map(|n| attr(n, "data-pane"))
                .collect(),
            groupes: tous("#nav .wx-disclosure")
                .iter()
                .map(|n| attr(n, "aria-controls"))
                .collect(),
            ..Default::default()
        };
        for id in &r.onglets {
            if !r.volets.contains(id) {
                r.volets.push(id.clone())
            }
        }
        for t in tous("table[data-grille][id]") {
            let id = t.id();
            let cols = liste(&t, "col");
            let noms: Vec<_> = cols.iter().map(|n| attr(n, "data-column")).collect();
            for col in &cols {
                def(col, "data-defaut", &attr(col, "style"))
            }
            for tr in liste(&t, "tr") {
                for (n, key) in liste(&tr, ":scope>td,:scope>th").iter().zip(&noms) {
                    if !key.is_empty() {
                        def(n, "data-cadre-col", key)
                    }
                }
            }
            r.colonnes
                .insert(id, noms.into_iter().filter(|n| !n.is_empty()).collect());
        }
        let origine = Self::defaut(&r);
        for d in tous("#deskTree details") {
            bascule(&d, "data-defaut", d.has_attribute("open"))
        }
        let stockage = format!("cadre-ui.{}.v1", attr(&el("body"), "data-produit"));
        let p = lire(&stockage, &r).unwrap_or_else(|| origine.clone());
        let actif = p
            .volets
            .iter()
            .find(|id| !p.fermes.contains(*id))
            .cloned()
            .unwrap();
        Self {
            grilles: grille::charger(),
            stockage,
            origine,
            r,
            p,
            avant: None,
            actif,
            drag: None,
            ignorer: false,
            fenetres: BTreeMap::new(),
            retour: None,
            contenus: BTreeMap::new(),
            reprise: reprise::Memoire::default(),
        }
    }
    fn sauver(&self, k: &str) -> bool {
        stockage()
            .zip(self.p.enregistrer(&self.r))
            .is_some_and(|(s, v)| s.set_item(k, &v).is_ok())
    }
    fn appliquer(&mut self, mut p: Preferences) {
        p.verifier(&self.r);
        if p == self.p {
            return;
        }
        self.avant = Some(std::mem::replace(&mut self.p, p));
        self.afficher();
        if !self.sauver(&self.stockage) {
            msg("Stockage indisponible. Réglages conservés jusqu’à la fermeture.")
        }
    }
    fn agir(&mut self, geste: Geste<&str>) -> bool {
        let mut p = self.p.clone();
        let sorties: Vec<_> = self.fenetres.keys().map(String::as_str).collect();
        let actif = self.actif.clone();
        if let Err(refus) = p.geste(&mut self.actif, &sorties, geste) {
            msg(match refus {
                crate::Refus::Protegee => "Désépinglez cet onglet avant de le fermer.",
                crate::Refus::Derniere => "Gardez au moins un onglet.",
                _ => "Ce geste est indisponible.",
            });
            return false;
        }
        if let Geste::Repartir(d) = geste {
            p.separation = if d == Disposition::DeuxTiers {
                667
            } else {
                500
            };
            p.hauteur = 500;
        }
        if matches!(geste, Geste::Detacher(_) | Geste::Rattacher(..)) {
            // Un instantané qui fermerait un onglet détaché invaliderait le retour.
            if let Geste::Detacher(id) = geste {
                if self.avant.as_ref().is_some_and(|a| {
                    a.fermes.contains(id)
                        || a.onglets.iter().all(|k| {
                            k == id || a.fermes.contains(k) || self.fenetres.contains_key(k)
                        })
                }) {
                    self.avant = None;
                }
            }
            self.p = p;
        } else if p != self.p {
            self.appliquer(p)
        } else if self.actif != actif {
            self.placer()
        }
        true
    }
    fn barre(&self) -> Vec<String> {
        self.p
            .onglets
            .iter()
            .filter(|id| !self.p.fermes.contains(*id))
            .cloned()
            .collect()
    }
    fn visibles(&self) -> Vec<String> {
        self.p
            .volets
            .iter()
            .filter(|id| !self.p.fermes.contains(*id) && !self.fenetres.contains_key(*id))
            .cloned()
            .collect()
    }
    fn afficher(&mut self) {
        let b = el("body");
        let p = &self.p;
        let hauteur = if p.ligne > 0 {
            format!("{}px", p.ligne)
        } else {
            String::new()
        };
        bascule(&b, "data-hauteur", p.ligne > 0);
        css(&b, "--cadre-ligne", &hauteur);
        for w in self.fenetres.values() {
            if let Some(corps) = w.document().and_then(|d| d.body()) {
                let corps: El = corps.into();
                bascule(&corps, "data-compact", p.compact);
                bascule(&corps, "data-hauteur", p.ligne > 0);
                css(&corps, "--cadre-ligne", &hauteur);
            }
            if let Some(h) = w.document().and_then(|d| d.document_element()) {
                def(&h, "data-theme", if p.sombre { "dark" } else { "light" })
            }
        }
        for id in &p.onglets {
            let n = tab(id);
            ajouter(&el("#deskTabs"), &n);
            let libre = self.fenetres.contains_key(id);
            bascule(&n, "hidden", p.fermes.contains(id) && !libre);
            bascule(&n, "data-detache", libre);
            let bouton = &liste(&n, "[data-tab-key]")[0];
            let nom = titre(id);
            def(bouton, "data-titre", &nom);
            let aide = if libre {
                format!("Afficher la fenêtre · {nom}")
            } else {
                nom
            };
            def(bouton, "title", &aide);
            def(bouton, "aria-label", &aide);
            bascule(&n, "data-epingle", p.epingles.contains(id));
            let icone = if p.epingles.contains(id) {
                crate::icones::EPINGLE
            } else {
                "M6 9L12 15 18 9"
            };
            if let Some(path) = liste(&n, ".dk-small path").first() {
                if attr(path, "data-base").is_empty() {
                    def(path, "data-base", &attr(path, "d"))
                }
                let base = attr(path, "data-base");
                def(
                    path,
                    "d",
                    if libre {
                        crate::icones::DETACHER
                    } else if p.epingles.contains(id) == self.origine.epingles.contains(id) {
                        &base
                    } else {
                        icone
                    },
                )
            }
        }
        def(
            &el("html"),
            "data-theme",
            if p.sombre { "dark" } else { "light" },
        );
        def(
            &el("html"),
            "data-density",
            if p.compact { "compact" } else { "comfort" },
        );
        bascule(&b, "data-compact", p.compact);

        bascule(&b, "data-droite", p.droite);
        bascule(&el("#deskTree"), "hidden", !p.perimetre);
        bascule(&el(".dk-quick"), "hidden", !p.outils);
        if p.arbre > 0 {
            css(&el("#deskTree"), "height", &format!("{}px", p.arbre))
        } else {
            css(&el("#deskTree"), "height", "")
        }
        let nav = el("#nav");
        let boutons = liste(&nav, ".wx-disclosure");
        for key in &p.groupes {
            let Some(t) = boutons.iter().find(|n| attr(n, "aria-controls") == *key) else {
                continue;
            };
            let replie = p.reduits.contains(key);
            def(t, "aria-expanded", if replie { "false" } else { "true" });
            ajouter(&nav, &t.parent_element().unwrap());
            for id in key.split_whitespace() {
                if let Some(n) = doc().get_element_by_id(id) {
                    ajouter(&nav, &n);
                    let _ = n.class_list().toggle_with_force("wx-retracted", replie);
                }
            }
        }
        for (id, c) in &p.tableaux {
            let Some(t) = doc().get_element_by_id(id) else {
                continue;
            };
            let cols = liste(&t, "colgroup");
            if cols.is_empty() {
                continue;
            }
            let mut largeur = 0;
            for col in liste(&t, "col") {
                let k = attr(&col, "data-column");
                let style = attr(&col, "data-defaut");
                let base: u16 = style
                    .trim_start_matches("width: ")
                    .trim_end_matches("px;")
                    .parse()
                    .unwrap_or(100);
                let taille = *c.largeurs.get(&k).unwrap_or(&base);
                bascule(&col, "hidden", c.masquees.contains(&k));
                if !c.masquees.contains(&k) {
                    largeur += i32::from(taille)
                }
                css(&col, "width", &format!("{taille}px"));
            }
            css(&t, "width", &format!("{largeur}px"));
            for k in &c.ordre {
                let sel = format!("[data-column='{k}']");
                if let Some(col) = liste(&cols[0], &sel).first() {
                    ajouter(&cols[0], col)
                }
                for cellule in liste(&t, &format!("[data-cadre-col='{k}']")) {
                    bascule(&cellule, "hidden", c.masquees.contains(k));
                    ajouter(&cellule.parent_element().unwrap(), &cellule)
                }
            }
        }
        self.placer()
    }
    fn navigation(&self) {
        let b = el("body");
        let petit = b.has_attribute("data-bureau") && b.client_width() <= 760;
        if !petit {
            bascule(&b, "data-tiroir", false);
        }
        let visible = if petit {
            b.has_attribute("data-tiroir")
        } else {
            self.p.navigation
        };
        bascule(&el("body>aside"), "hidden", !visible);
        let bouton = el("#toggleNav");
        def(
            &bouton,
            "aria-expanded",
            if visible { "true" } else { "false" },
        );
        for champ in ["title", "aria-label"] {
            def(
                &bouton,
                champ,
                if visible {
                    "Masquer le menu"
                } else {
                    "Afficher le menu"
                },
            );
        }
    }
    fn placer(&mut self) {
        self.navigation();
        let b = el("body");
        let p = &self.p;
        css(
            &b,
            "--side",
            if !p.navigation {
                "0px".into()
            } else if b.client_width() <= 1010 {
                String::new()
            } else {
                format!("{}px", p.largeur)
            }
            .as_str(),
        );
        let arbre = el("#deskTree").get_bounding_client_rect();
        let sep = el("[data-sep=arbre]");
        def(&sep, "aria-valuenow", &arbre.height().round().to_string());
        def(
            &el("[data-sep=nav]"),
            "aria-valuenow",
            &p.largeur.to_string(),
        );
        bascule(&sep, "hidden", arbre.height() == 0.);
        css(&sep, "top", &format!("{}px", arbre.bottom()));
        bascule(
            &el("[data-sep=nav]"),
            "hidden",
            !self.p.navigation || b.client_width() <= 1010,
        );
        let slot = el("#deskStage");
        slot.set_inner_html("");
        for e in tous(".cadre-sep") {
            e.remove()
        }
        let main = el("#main").get_bounding_client_rect();
        let haut = el(".page-head").get_bounding_client_rect().bottom() + 4.;
        css(&b, "--cadre-haut", &format!("{haut}px"));
        css(
            &b,
            "--cadre-bas",
            &format!("{}px", b.client_height() as f64 - main.bottom() + 5.),
        );
        let mut ids = self.visibles();
        if ids.is_empty() {
            for n in tous("main .page.dk-pane") {
                bascule(&n, "hidden", true)
            }
            for n in tous("#nav [aria-current],#deskTabs [aria-current]") {
                let _ = n.remove_attribute("aria-current");
            }
            el("#title").set_text_content(Some("Fenêtres détachées"));
            el("#section").set_text_content(Some("Bureau"));
            let recap = creer("div", "cadre-rappel");
            let texte = creer("strong", "");
            texte.set_text_content(Some("Afficher ou rattacher une fenêtre"));
            ajouter(&recap, &texte);
            let liste = creer("div", "cadre-liste");
            ajouter(&recap, &liste);
            for id in self
                .p
                .onglets
                .iter()
                .filter(|k| self.fenetres.contains_key(*k))
            {
                let ligne = creer("div", "cadre-libre");
                let nom = titre(id);
                for (action, libelle, icone) in [
                    ("data-activer", "Afficher", crate::icones::DETACHER),
                    ("data-rattacher", "Rattacher", crate::icones::REUNIR),
                ] {
                    let b = creer("button", "link");
                    def(&b, "type", "button");
                    def(&b, action, id);
                    let aide = format!("{libelle} · {nom}");
                    def(&b, "aria-label", &aide);
                    def(&b, "title", &aide);
                    b.set_inner_html(&crate::icones::svg(icone));
                    if action == "data-activer" {
                        let label = creer("span", "");
                        label.set_text_content(Some(&nom));
                        ajouter(&b, &label);
                    }
                    ajouter(&ligne, &b);
                }
                ajouter(&liste, &ligne);
            }
            let tous = creer("button", "primary");
            tous.set_id("cadreRassembler");
            tous.set_text_content(Some("Tout rattacher · Alt + R"));
            ajouter(&recap, &tous);
            ajouter(&slot, &recap);
            return;
        }
        if !ids.contains(&self.actif) {
            self.actif = ids[0].clone()
        }
        let mut disp = Disposition::MENU[self.p.disposition as usize].0;
        let etroit =
            !self.grilles.is_empty() && (main.width() < 860. || main.bottom() - haut < 440.);
        if etroit || ids.len() < disp.nombre() || main.width() < 680. || main.bottom() - haut < 260.
        {
            disp = Disposition::Seule
        }
        if !ids[..disp.nombre()].contains(&self.actif) {
            deplacer(&mut ids, &self.actif, 0)
        }
        ids.truncate(disp.nombre());
        bascule(&b, "data-seule", disp == Disposition::Seule);
        for n in tous("main .page.dk-pane") {
            let id = n.get_attribute("data-vue").unwrap_or_else(|| n.id());
            bascule(&n, "hidden", !ids.contains(&id))
        }
        let onglet = tab(&self.actif);
        let nom = onglet
            .get_attribute("data-titre")
            .unwrap_or_else(|| titre(&self.actif));
        el("#title").set_text_content(Some(&nom));
        el("#section").set_text_content(Some(&attr(&onglet, "data-menu")));
        for n in tous("#nav [data-go]") {
            if attr(&n, "data-go") == self.actif {
                def(&n, "aria-current", "page")
            } else {
                let _ = n.remove_attribute("aria-current");
            }
        }
        for n in tous("#deskTabs [data-tab-key]") {
            if attr(&n, "data-tab-key") == self.actif {
                def(&n, "aria-current", "page")
            } else {
                let _ = n.remove_attribute("aria-current");
            }
        }
        let x = f32::from(self.p.separation) / 1000.;
        let y = f32::from(self.p.hauteur) / 1000.;
        let cases = disp.cases(crate::emath::Rect::from_x_y_ranges(0.0..=1., 0.0..=1.));
        for (id, r) in ids.iter().zip(&cases) {
            let actif = *id == self.actif;
            let axe = |a: f32, coupe: f32| if a > 0. && a < 1. { coupe } else { a };
            let (g, h) = (axe(r.left(), x), axe(r.top(), y));
            let style = format!(
                "--x:{g};--y:{h};--w:{};--h:{}",
                axe(r.right(), x) - g,
                axe(r.bottom(), y) - h
            );
            let pane = panneau(id);
            def(&pane, "style", &style);
            bascule(&pane, "inert", !actif);
            let cell = creer(
                "div",
                if actif {
                    "dk-cell dk-current"
                } else {
                    "dk-cell"
                },
            );
            def(&cell, "style", &style);
            def(&cell, "data-pane", id);
            let bouton = liste(&tab(id), "[data-tab-key]")[0]
                .clone_node_with_deep(true)
                .unwrap()
                .dyn_into::<El>()
                .unwrap();
            let _ = bouton.remove_attribute("aria-current");
            ajouter(&cell, &bouton);
            let reunir = creer("button", "link dk-small");
            def(&reunir, "title", "Réunir les sections");
            def(&reunir, "aria-label", "Réunir les sections");
            def(&reunir, "data-cadre", "reunir");
            reunir.set_inner_html(&crate::icones::svg(crate::icones::REUNIR));
            ajouter(&cell, &reunir);
            if !actif {
                let c = creer("button", "link dk-cover");
                def(&c, "data-activer", id);
                let span = creer("span", "");
                span.set_text_content(Some(&format!("Activer {}", titre(id))));
                ajouter(&c, &span);
                ajouter(&cell, &c)
            }
            ajouter(&slot, &cell);
        }
        let sep = |mode: &str, l: f32, t: f32, w: f32, h: f32| {
            let s = creer("div", "cadre-sep");
            def(&s, "data-sep", mode);
            def(&s, "role", "separator");
            def(&s, "tabindex", "0");
            def(
                &s,
                "aria-label",
                if mode == "x" {
                    "Largeur des volets"
                } else {
                    "Hauteur des volets"
                },
            );
            def(&s, "aria-valuemin", "18");
            def(&s, "aria-valuemax", "82");
            def(
                &s,
                "aria-valuenow",
                &format!(
                    "{}",
                    if mode == "x" {
                        self.p.separation / 10
                    } else {
                        self.p.hauteur / 10
                    }
                ),
            );
            def(
                &s,
                "aria-orientation",
                if mode == "x" {
                    "vertical"
                } else {
                    "horizontal"
                },
            );
            def(
                &s,
                "style",
                &format!(
                    "left:{}%;top:{}%;width:{}%;height:{}%",
                    l * 100.,
                    t * 100.,
                    w * 100.,
                    h * 100.
                ),
            );
            ajouter(&slot, &s)
        };
        if cases.iter().any(|r| r.left() > 0.) {
            sep("x", x, 0., 0., 1.)
        }
        if cases.iter().any(|r| r.top() > 0.) {
            let start = if disp == Disposition::Trio { x } else { 0. };
            sep("y", start, y, 1. - start, 0.)
        }
        raccourcis();
        for g in &mut self.grilles {
            g.afficher(&self.p)
        }
    }
}
#[wasm_bindgen(start)]
fn initialiser() {
    let mut a = Atelier::init();
    a.afficher();
    if a.p == a.origine {
        let id = attr(&el("body"), "data-survol-initial");
        if let Some(e) = tous("[data-activer]")
            .iter()
            .find(|e| attr(e, "data-activer") == id)
        {
            bascule(e, "data-survol", true);
        }
    }
    APP.with(|app| *app.borrow_mut() = Some(a));
    gestes::installer();
    reprise::installer()
}
