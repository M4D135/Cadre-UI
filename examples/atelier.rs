//! Assemble localement le rendu, le module Rust compilé et sa liaison générée.
mod trio;
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path("target/wasm32-unknown-unknown/debug/cadre_ui.wasm")
        .no_modules(true)?
        .generate("target/liaison")?;
    let wasm = STANDARD.encode(fs::read("target/liaison/cadre_ui_bg.wasm")?);
    let liaison = fs::read_to_string("target/liaison/cadre_ui.js")?;
    let init=format!("{liaison}\nwasm_bindgen.initSync({{module:Uint8Array.from(atob('{wasm}'),c=>c.charCodeAt(0))}});");
    let sha = STANDARD.encode(Sha256::digest(init.as_bytes()));
    let mut vues = String::new();
    for (id, source) in [
        ("Applications", include_str!("vues/Applications.html")),
        ("Requetes", include_str!("vues/Requetes.html")),
        ("Lots", include_str!("vues/Lots.html")),
        ("Annuaire", include_str!("vues/Annuaire.html")),
        ("wads", include_str!("vues/wads.html")),
        ("Operations", include_str!("vues/suivi.html")),
    ] {
        vues += &format!(r#"<section id="{id}" class="page dk-pane" hidden>{source}</section>"#);
    }
    let html = trio::document()
        .map_err(|_| "Jeu de démonstration incomplet")?
        .replace(
            "script-src 'none'",
            &format!("script-src 'wasm-unsafe-eval' 'sha256-{sha}'"),
        )
        .replace(
            "</style>",
            &format!("\n{}</style>", include_str!("../style/atelier.css")),
        )
        .replace("</main>", &format!("{vues}</main>"))
        .replace(
            "</body>",
            &format!("<div data-sep=\"nav\" tabindex=\"0\" role=\"separator\" aria-label=\"Largeur de navigation\" aria-orientation=\"vertical\"></div><div data-sep=\"arbre\" tabindex=\"0\" role=\"separator\" aria-label=\"Hauteur de l’arborescence\" aria-orientation=\"horizontal\"></div><script>{init}</script></body>"),
        );
    print!("{html}");
    Ok(())
}
