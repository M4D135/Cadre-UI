//! Le navigateur peut restreindre le déplacement de ses fenêtres.
//! Ne cibler que les fenêtres que l’atelier a ouvertes.
use super::*;
use std::fmt::Write as _;
const POSITIONS: [(&str, Disposition, usize); 10] = [
    ("Gauche", Disposition::Gauche, 0),
    ("Droite", Disposition::Droite, 0),
    ("Haut", Disposition::Haut, 0),
    ("Bas", Disposition::Bas, 0),
    ("Haut gauche", Disposition::Quarts, 0),
    ("Haut droit", Disposition::Quarts, 1),
    ("Bas gauche", Disposition::Quarts, 2),
    ("Bas droit", Disposition::Quarts, 3),
    ("Deux tiers", Disposition::DeuxTiers, 0),
    ("Remplir", Disposition::Seule, 0),
];
fn placer(w: &Window, index: usize) -> Result<(), JsValue> {
    let s = w.screen()?;
    let x = s.avail_left().unwrap_or_default();
    let y = s.avail_top().unwrap_or_default();
    let ecran = emath::Rect::from_min_size(
        emath::pos2(x as f32, y as f32),
        emath::vec2(s.avail_width()? as f32, s.avail_height()? as f32),
    );
    let (_, plan, part) = POSITIONS[index];
    let r = plan.cases(ecran)[part];
    w.resize_to(r.width().round() as i32, r.height().round() as i32)?;
    w.move_to(r.left().round() as i32, r.top().round() as i32)
}
pub(super) fn installer(body: &El, w: &Window) {
    let details = creer("details", "cadre-disposition");
    let mut h = String::from(r#"<summary>Répartir la fenêtre</summary><div class="dk-choices">"#);
    for (i, (nom, plan, part)) in POSITIONS.iter().enumerate() {
        let cases = plan.cases(emath::Rect::from_x_y_ranges(0.0..=100., 0.0..=100.));
        let r = cases[*part];
        write!(h,r#"<button class="link" data-position="{i}"><i aria-hidden="true"><i style="left:{}%;top:{}%;width:{}%;height:{}%"></i></i>{nom}</button>"#,r.left(),r.top(),r.width(),r.height()).unwrap();
    }
    h += "<small>Placement soumis aux réglages du navigateur.</small></div>";
    details.set_inner_html(&h);
    ajouter(body, &details);
    let fenetre = w.clone();
    ecouter(&details, "click", move |_, e| {
        let Some(n) = e
            .target()
            .and_then(|n| n.dyn_into::<El>().ok())
            .and_then(|n| n.closest("[data-position]").ok().flatten())
        else {
            return;
        };
        if let Ok(i) = attr(&n, "data-position").parse::<usize>() {
            if i < POSITIONS.len() && placer(&fenetre, i).is_err() {
                msg("Placement indisponible dans ce navigateur.")
            }
            if let Some(d) = n.closest("details").ok().flatten() {
                bascule(&d, "open", false)
            }
        }
    });
    let d = details.clone();
    ecouter(w, "keydown", move |_, e| {
        let k = e.unchecked_into::<KeyboardEvent>();
        if k.key() == "Escape" {
            bascule(&d, "open", false)
        }
        if k.alt_key() && k.code() == "KeyM" {
            k.prevent_default();
            bascule(&d, "open", !d.has_attribute("open"))
        }
    });
}
