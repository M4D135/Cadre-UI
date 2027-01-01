#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("Cet exemple requiert Windows.");
}
#[cfg(windows)]
fn lancer(controle: bool) -> Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};
    let fichier = std::env::current_exe()?.with_file_name("bureau.html");
    let page = std::fs::read_to_string(fichier)?;
    let empreinte = format!("{:x}", Sha256::digest(page.as_bytes()));
    let attendue =
        option_env!("CADRE_UI_SHA256").ok_or("Définir CADRE_UI_SHA256 lors de la compilation.")?;
    if empreinte != attendue {
        return Err(
            "Le fichier bureau.html ne correspond pas à cette version de l’application.".into(),
        );
    }
    let cle = option_env!("CADRE_UI_PRODUIT").unwrap_or("demonstration");
    if controle {
        cadre_ui::hote::verifier(cle, page)?;
    } else {
        cadre_ui::hote::ouvrir(cle, "Cadre UI", page)?;
    }
    Ok(())
}
#[cfg(windows)]
fn main() {
    use windows::{
        core::{w, HSTRING},
        Win32::UI::WindowsAndMessaging::*,
    };
    let controle = std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--controle");
    if let Err(e) = lancer(controle) {
        if controle {
            std::process::exit(1)
        }
        let message=format!("Impossible d’ouvrir le bureau. Vérifiez le dossier de l’application et le runtime Microsoft Edge WebView2.\n\n{e}");
        unsafe {
            let _ = MessageBoxW(
                None,
                &HSTRING::from(message),
                w!("Cadre UI"),
                MB_OK | MB_ICONERROR,
            );
        }
        std::process::exit(1)
    }
}
