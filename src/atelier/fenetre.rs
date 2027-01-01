//! Le navigateur peut restreindre le déplacement de ses fenêtres.
//! Ne cibler que les fenêtres que l’atelier a ouvertes.
use super::*;
use crate::placement::{Placement, Zone};
use std::fmt::Write as _;

fn placer(w: &Window, plan: Placement) -> Result<(), JsValue> {
    let s = w.screen()?;
    let zone = Zone {
        x: s.avail_left().unwrap_or_default(),
        y: s.avail_top().unwrap_or_default(),
        largeur: s.avail_width()?,
        hauteur: s.avail_height()?,
    };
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
    h += "<small>Placement soumis aux réglages du navigateur.</small></div>";
    details.set_inner_html(&h);
    ajouter(body, &details);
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
            "KeyM" if k.alt_key() => bascule(&d, "open", !d.has_attribute("open")),
            "KeyD" if k.alt_key() && k.shift_key() && !k.repeat() => app.rattacher(&id, None),
            "KeyR" if k.alt_key() && !k.repeat() => app.tout_rattacher(),
            _ => return,
        }
        k.prevent_default()
    });
}
