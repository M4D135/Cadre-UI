use std::io::{self, Write};

/// L'écriture directe conserve l’UTF-8, quelle que soit la console Windows.
pub fn exporter(page: &str) -> Result<(), Box<dyn std::error::Error>> {
    let module = std::env::var_os("CADRE_UI_WASM")
        .unwrap_or_else(|| "target/wasm32-unknown-unknown/debug/cadre_ui.wasm".into());
    let html = cadre_ui::bureau::interactif(page, module)?;
    if let Some(dest) = std::env::args_os().nth(1) {
        std::fs::write(dest, html)?;
    } else {
        io::stdout().lock().write_all(html.as_bytes())?;
    }
    Ok(())
}
