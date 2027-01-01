//! Bureau autonome. Les vues confiées au document restent locales et non sensibles.
use crate::{icones, rendu::Fragment, Espace, Refus, Section};
use std::fmt::Write as _;

mod collection;
mod grille;
pub use collection::{collection, Dossier};
pub use grille::{fiche_grille, grille, lot_grille};

fn texte(x: &str) -> String {
    Fragment::texte(x).html().to_owned()
}

pub(crate) fn valide(x: &str) -> bool {
    !x.is_empty()
        && x.len() <= 80
        && x.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

fn pictogramme(i: usize) -> String {
    icones::svg(match i {
        0 => icones::LISTE,
        1 => "M6 3H14L19 8V21H6ZM14 3V8H19M9 12H16M9 16H14",
        2 => icones::ANNULER,
        _ => icones::REPARTIR,
    })
}

/// Les clés sont stables et indépendantes des titres. Les valeurs variables sont du texte.
/// Le document ne charge aucun script avant l'appel à interactif.
pub fn document(
    cle: &str,
    nom: &str,
    vues: &[Section],
    mut contenu: impl FnMut(Section) -> Fragment,
) -> Result<String, Refus> {
    Espace::new(vues)?;
    if !valide(cle) || vues.iter().any(|s| !valide(s.id)) {
        return Err(Refus::Inconnue);
    }
    if vues.iter().any(|s| s.sensible) {
        return Err(Refus::Protegee);
    }
    let nom = texte(nom);
    let mut onglets = String::new();
    let mut menus = String::new();
    let mut navigation = String::new();
    let mut pages = String::new();
    let mut groupes = Vec::new();
    for (i, s) in vues.iter().enumerate() {
        let id = s.id;
        let titre = texte(s.titre);
        let groupe = texte(s.menu);
        if !groupes.contains(&s.menu) {
            groupes.push(s.menu)
        }
        let icone = pictogramme(i);
        let option = if i == 0 {
            icones::EPINGLE
        } else {
            "M6 9L12 15 18 9"
        };
        write!(onglets,r#"<div class="dk-tab" data-tab-id="{id}" data-menu="{groupe}"><button type="button" class="link" data-rang="{i}" data-tab-key="{id}" title="{titre}">{icone}{}</button><button type="button" class="link dk-small" aria-label="Options de {titre}" title="Options de {titre}">{}</button></div>"#,titre,icones::svg(option)).unwrap();
        write!(pages,r#"<section id="vue-{id}" data-vue="{id}" class="page dk-pane" aria-label="{titre}" hidden>{}</section>"#,contenu(*s).html()).unwrap();
    }
    for (n, groupe) in groupes.iter().enumerate() {
        let label = texte(groupe);
        write!(
            menus,
            r#"<button type="button" data-family="{label}">{label}</button>"#
        )
        .unwrap();
        write!(navigation,r#"<h2><button class="wx-disclosure" aria-controls="g-{n}" aria-expanded="true" aria-label="{label}">{label}</button></h2><div id="g-{n}">"#).unwrap();
        for (i, s) in vues.iter().enumerate().filter(|(_, s)| s.menu == *groupe) {
            write!(navigation,r#"<button type="button" data-go="{}" data-rang="{i}"><span class="repere">{}</span>{}</button>"#,s.id,pictogramme(i),texte(s.titre)).unwrap();
        }
        navigation.push_str("</div>");
    }
    let unite = if vues.len() == 1 {
        "section"
    } else {
        "sections"
    };
    let titre = texte(vues[0].titre);
    let section = texte(vues[0].menu);
    let style = include_str!("../style/bureau.css");
    let grille = include_str!("../style/grille.css");
    let volets = include_str!("../style/volets.css");
    let repartir = icones::svg(icones::REPARTIR);
    Ok(format!(
        r##"<!doctype html><html lang="fr" data-theme="light"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'none'; style-src 'unsafe-inline'; img-src data:; connect-src 'none'; base-uri 'none'; form-action 'none'">
<title>{nom}</title><style>{style}
{volets}
{grille}</style></head>
<body data-bureau data-produit="{cle}">
<a id="wxSkip" href="#title">Aller au contenu</a>
<aside id="navigation"><div class="marque"><i></i><b>{nom}</b></div><div id="deskTree"><strong>Espace de travail</strong><span>{} {unite}</span></div><nav id="nav" aria-label="Navigation">{navigation}</nav></aside>
<header><button id="toggleNav" aria-controls="navigation" aria-label="Masquer le menu">☰</button><b>{nom}</b><span class="souple"></span><button data-recherche hidden>Rechercher <kbd>Ctrl K</kbd></button><span class="lecture">Lecture seule</span><button id="wxTheme">Thème</button><button data-options>Personnaliser</button></header>
<main id="main"><div class="content">
<div id="wxDesk"><div id="deskMenus">{menus}<button data-options>Affichage</button><span class="souple"></span><button id="deskArrange" title="Répartir · Alt + M">{repartir}Répartir</button></div>
<div id="deskStrip"><div id="deskTabs">{onglets}</div><button id="ouvrir" aria-label="Gérer les onglets" title="Gérer les onglets">＋</button></div></div>
<div class="page-head"><span id="section">{section}</span><span> / </span><h1 id="title" tabindex="-1">{titre}</h1><span class="souple"></span><div class="dk-quick"><button data-detacher title="Détacher la section active · Alt + Maj + D">{}Détacher</button><button data-reunir title="Tout réunir · Alt + R">{}Tout réunir</button></div></div>
{pages}</div></main><footer><div><span id="status" role="status">Prêt.</span><span id="contexte"></span></div><div><b>{nom}</b><span>Alt + M · Répartir &nbsp; Alt + P · Affichage</span></div></footer>
<div id="deskStage"></div><noscript>Activez JavaScript pour ouvrir le bureau interactif.</noscript></body></html>"##,
        vues.len(),
        icones::svg(icones::DETACHER),
        icones::svg(icones::REUNIR)
    ))
}

/// Assemble le bureau hors ligne avec le module de confiance compilé pour wasm32.
#[cfg(all(feature = "atelier", not(target_arch = "wasm32")))]
pub fn interactif(
    html: &str,
    module: impl AsRef<std::path::Path>,
) -> Result<String, Box<dyn std::error::Error>> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use sha2::{Digest, Sha256};
    let mut sortie = wasm_bindgen_cli_support::Bindgen::new()
        .input_path(module)
        .no_modules(true)?
        .generate_output()?;
    let wasm = STANDARD.encode(sortie.wasm_mut().emit_wasm());
    let init = format!(
        "{}\nwasm_bindgen.initSync({{module:Uint8Array.from(atob('{wasm}'),c=>c.charCodeAt(0))}});",
        sortie.js()
    );
    let sha = STANDARD.encode(Sha256::digest(init.as_bytes()));
    let style = include_str!("../style/atelier.css");
    let html = html
        .replacen(
            "script-src 'none'",
            &format!("script-src 'wasm-unsafe-eval' 'sha256-{sha}'"),
            1,
        )
        .replacen("</style>", &format!("\n{style}</style>"), 1);
    let (page, fin) = html.rsplit_once("</body>").ok_or("Document incomplet")?;
    Ok(format!(
        r#"{page}<div data-sep="nav" tabindex="0" role="separator" aria-label="Largeur de navigation" aria-orientation="vertical"></div><div data-sep="arbre" tabindex="0" role="separator" aria-label="Hauteur de l’arborescence" aria-orientation="horizontal"></div><script>{init}</script></body>{fin}"#
    ))
}
