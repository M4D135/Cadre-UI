use super::*;

// Les nœuds, champs et écouteurs suivent la vue lorsqu'elle change de fenêtre.
impl Atelier {
    fn vue(&self, i: usize) -> El {
        let id = &self.r.volets[i];
        self.contenus
            .get(id)
            .cloned()
            .unwrap_or_else(|| panneau(id))
    }
    pub(super) fn rechercher(&mut self) {
        self.activer(self.r.volets[0].clone());
        if let Some(champ) = liste(&self.vue(0), "[data-filtre]").first() {
            let champ = champ.unchecked_ref::<web_sys::HtmlInputElement>();
            let _ = champ.focus();
            champ.select();
        }
    }
    fn contexte(&self) {
        let Some(ligne) = liste(&self.vue(0), "[aria-pressed=true]").pop() else {
            return;
        };
        let id = liste(&ligne, ".code")[0].text_content().unwrap_or_default();
        let hors = if ligne.has_attribute("hidden") {
            " · hors filtre"
        } else {
            ""
        };
        el("#contexte").set_text_content(Some(&format!("Sélection · {id}{hors}")));
    }
    fn selectionner(&mut self, valeur: &str) {
        for ligne in liste(&self.vue(0), "[data-ligne]") {
            def(
                &ligne,
                "aria-pressed",
                if attr(&ligne, "data-ligne") == valeur {
                    "true"
                } else {
                    "false"
                },
            )
        }
        for i in [1, 2] {
            let vue = self.vue(i);
            for fiche in liste(&vue, "[data-fiche]") {
                bascule(&fiche, "hidden", attr(&fiche, "data-fiche") != valeur)
            }
            vue.set_scroll_top(0);
        }
        if el("body").has_attribute("data-seule") && !self.contenus.contains_key(&self.r.volets[0])
        {
            self.activer(self.r.volets[1].clone());
        }
        self.contexte();
        msg("Sélection mise à jour.");
    }
    fn filtrer(&self, valeur: &str) {
        let panneau = self.vue(0);
        let filtre = valeur.trim().to_lowercase();
        let lignes = liste(&panneau, "[data-ligne]");
        let mut n = 0;
        for l in &lignes {
            let visible = l
                .text_content()
                .unwrap_or_default()
                .to_lowercase()
                .contains(&filtre);
            bascule(l, "hidden", !visible);
            n += usize::from(visible);
        }
        liste(&panneau, "output")[0].set_text_content(Some(&format!("{n} / {}", lignes.len())));
        bascule(&liste(&panneau, "[data-vide]")[0], "hidden", n != 0);
        self.contexte();
    }
}
pub(super) fn installer() {
    if !el("body").has_attribute("data-collection") {
        return;
    }
    bascule(&el("[data-recherche]"), "hidden", false);
    APP.with(|a| a.borrow().as_ref().unwrap().contexte());
    for l in tous("[data-ligne]") {
        let id = attr(&l, "data-ligne");
        ecouter(&l, "click", move |a, e| {
            e.stop_propagation();
            menus::fermer();
            a.selectionner(&id)
        })
    }
    ecouter(&el("[data-filtre]"), "input", |a, e| {
        if let Some(t) = e.target() {
            a.filtrer(&t.unchecked_into::<web_sys::HtmlInputElement>().value())
        }
    });
}
