//! Le navigateur peut restreindre le déplacement de ses fenêtres.
//! Ne cibler que les fenêtres que l’atelier a ouvertes.
use super::*;
use crate::placement::{Placement, Zone};
use js_sys::{Array, Function, Promise, Reflect};
use std::fmt::Write as _;

pub(super) fn activer(w: &Window, titre: &str) {
    let aide =
        format!("Premier plan non confirmé pour {titre}. Utilisez le sélecteur de fenêtres.");
    if w.focus().is_err() {
        return msg(&aide);
    }
    let cible = w.clone();
    let test = Closure::once_into_js(move || {
        if !cible.closed().unwrap_or(true)
            && doc().has_focus().unwrap_or(false)
            && !cible
                .document()
                .is_some_and(|d| d.has_focus().unwrap_or(false))
        {
            msg(&aide);
        }
    });
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(test.unchecked_ref(), 250);
}

pub(super) fn zone(ecran: &JsValue) -> Option<Zone> {
    let valeur = |cle: &str| {
        let n = Reflect::get(ecran, &cle.into()).ok()?.as_f64()?;
        (n.is_finite() && n.fract() == 0. && n >= i32::MIN as f64 && n <= i32::MAX as f64)
            .then_some(n as i32)
    };
    let zone = Zone {
        x: valeur("availLeft")?,
        y: valeur("availTop")?,
        largeur: valeur("availWidth")?,
        hauteur: valeur("availHeight")?,
    };
    (zone.largeur > 0 && zone.hauteur > 0).then_some(zone)
}

pub(super) fn moniteurs(details: &JsValue) -> Array {
    Reflect::get(details, &"screens".into())
        .ok()
        .filter(Array::is_array)
        .map(|v| Array::from(&v))
        .unwrap_or_default()
}

// L'autorisation est demandée uniquement au clic. Aucune description
// d'écran n'est conservée. Seule sa zone utile sert à la reprise.
fn demander(w: &Window, liste: El) {
    let manuel =
        "Choix d’écran indisponible. Déplacez la fenêtre à la main puis choisissez sa position.";
    let Ok(f) = Reflect::get(w, &"getScreenDetails".into()).and_then(|f| f.dyn_into::<Function>())
    else {
        return liste.set_text_content(Some(manuel));
    };
    let Ok(reponse) = f.call0(w) else {
        return liste.set_text_content(Some(manuel));
    };
    liste.set_text_content(Some("Lecture des écrans…"));
    let w = w.clone();
    js_sys::futures::spawn_local(async move {
        let Ok(details) = Promise::resolve(&reponse).await else {
            return liste.set_text_content(Some(manuel));
        };
        if w.closed().unwrap_or(true) || !liste.is_connected() {
            return;
        }
        let courant = Reflect::get(&details, &"currentScreen".into()).unwrap_or_default();
        liste.set_text_content(None);
        for (i, ecran) in moniteurs(&details).iter().enumerate() {
            let Some(dest) = zone(&ecran) else { continue };
            let b = creer("button", "link");
            let ici = courant == ecran;
            let principal = Reflect::get(&ecran, &"isPrimary".into())
                .ok()
                .and_then(|n| n.as_bool())
                .unwrap_or(false);
            let nom = format!(
                "Écran {} · {} × {}{}{}",
                i + 1,
                dest.largeur,
                dest.hauteur,
                if principal { " · principal" } else { "" },
                if ici { " · actuel" } else { "" }
            );
            b.set_text_content(Some(&nom));
            def(&b, "type", "button");
            def(&b, "title", &nom);
            def(&b, "aria-label", &nom);
            def(&b, "data-ecran", &i.to_string());
            if ici {
                def(&b, "aria-current", "true")
            }
            let details = details.clone();
            ecouter(&b, "click", move |_, e| {
                let Some(b) = e.current_target().and_then(|n| n.dyn_into::<El>().ok()) else {
                    return;
                };
                let Some(liste) = b.parent_element() else {
                    return;
                };
                let Some(w) = b.owner_document().and_then(|d| d.default_view()) else {
                    return;
                };
                if !moniteurs(&details)
                    .iter()
                    .any(|e| e == ecran && zone(&e) == Some(dest))
                {
                    return liste.set_text_content(Some(
                        "Écrans modifiés. Cliquez de nouveau sur Choisir l’écran.",
                    ));
                }
                if appliquer(&w, Placement::Centrer, dest).is_err() {
                    liste.set_text_content(Some(manuel));
                } else {
                    liste.set_text_content(Some(
                        "Déplacement demandé. Vérifiez la position de la fenêtre.",
                    ));
                }
            });
            ajouter(&liste, &b)
        }
        if liste.child_element_count() == 0 {
            liste.set_text_content(Some(manuel))
        }
    });
}

fn placer(w: &Window, plan: Placement) -> Result<(), JsValue> {
    let s = w.screen()?;
    let zone = Zone {
        x: s.avail_left().unwrap_or_default(),
        y: s.avail_top().unwrap_or_default(),
        largeur: s.avail_width()?,
        hauteur: s.avail_height()?,
    };
    appliquer(w, plan, zone)
}

fn appliquer(w: &Window, plan: Placement, zone: Zone) -> Result<(), JsValue> {
    let taille = (
        w.outer_width()?.as_f64().unwrap_or_default() as i32,
        w.outer_height()?.as_f64().unwrap_or_default() as i32,
    );
    let r = plan.zone(zone, taille).ok_or(JsValue::NULL)?;
    w.resize_to(r.largeur, r.hauteur)?;
    w.move_to(r.x, r.y)
}

pub(super) fn installer(body: &El, w: &Window, id: &str) {
    let details = creer("details", "cadre-disposition");
    let mut h = format!(
        r#"<summary title="Répartir la fenêtre · Alt + M" aria-label="Répartir la fenêtre">{}Répartir la fenêtre</summary><div class="dk-choices">"#,
        crate::icones::svg(crate::icones::REPARTIR)
    );
    for (i, (plan, nom)) in Placement::MENU.iter().enumerate() {
        let r = plan
            .zone(
                Zone {
                    x: 0,
                    y: 0,
                    largeur: 100,
                    hauteur: 100,
                },
                (60, 66),
            )
            .unwrap();
        write!(h,r#"<button type="button" class="link" data-position="{i}" title="{nom}" aria-label="{nom}"><i aria-hidden="true"><i style="left:{}%;top:{}%;width:{}%;height:{}%"></i></i>{nom}</button>"#,r.x,r.y,r.largeur,r.hauteur).unwrap();
    }
    h += r#"<small>Placement soumis aux réglages du navigateur.</small>
    <button class="outline" type="button" data-choisir title="Choisir l’écran de cette fenêtre" aria-label="Choisir l’écran de cette fenêtre">Choisir l’écran</button>
    <div data-ecrans role="status" aria-live="polite"></div></div>"#;
    details.set_inner_html(&h);
    ajouter(body, &details);
    let choix = &liste(&details, "[data-choisir]")[0];
    ecouter(choix, "click", move |_, e| {
        let Some(b) = e.current_target().and_then(|n| n.dyn_into::<El>().ok()) else {
            return;
        };
        let Some(w) = b.owner_document().and_then(|d| d.default_view()) else {
            return;
        };
        if let Some(liste) = b.next_element_sibling() {
            demander(&w, liste)
        }
    });
    ecouter(&details, "click", move |_, e| {
        let Some(n) = e
            .target()
            .and_then(|n| n.dyn_into::<El>().ok())
            .and_then(|n| n.closest("[data-position]").ok().flatten())
        else {
            return;
        };
        let Some((plan, _)) = attr(&n, "data-position")
            .parse::<usize>()
            .ok()
            .and_then(|i| Placement::MENU.get(i))
        else {
            return;
        };
        if let Some(fenetre) = n.owner_document().and_then(|d| d.default_view()) {
            if placer(&fenetre, *plan).is_err() {
                msg("Placement indisponible dans ce navigateur.")
            }
        }
        if let Some(d) = n.closest("details").ok().flatten() {
            bascule(&d, "open", false);
            if let Some(h) = liste(&d, "summary")
                .first()
                .and_then(|n| n.dyn_ref::<HtmlElement>())
            {
                let _ = h.focus();
            }
        }
    });
    let id = id.to_owned();
    ecouter(w, "keydown", move |app, e| {
        let k = e.unchecked_into::<KeyboardEvent>();
        if k.default_prevented() || k.is_composing() || k.ctrl_key() || k.meta_key() {
            return;
        }
        let Some(d) = app
            .fenetres
            .get(&id)
            .and_then(|w| w.document())
            .and_then(|d| d.query_selector(".cadre-disposition").ok().flatten())
        else {
            return;
        };
        match k.code().as_str() {
            "Escape" if d.has_attribute("open") => {
                bascule(&d, "open", false);
                if let Some(h) = liste(&d, "summary")
                    .first()
                    .and_then(|n| n.dyn_ref::<HtmlElement>())
                {
                    let _ = h.focus();
                }
            }
            "KeyM" | "Space" if k.alt_key() => bascule(&d, "open", !d.has_attribute("open")),
            "KeyD" if k.alt_key() && k.shift_key() && !k.repeat() => app.rattacher(&id, None),
            "KeyR" if k.alt_key() && !k.repeat() => app.rattacher(&id, None),
            _ => return,
        }
        k.prevent_default()
    });
}
