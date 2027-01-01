//! Hôte Windows du bureau local. Une pompe STA et un environnement WebView2
//! par application. Les projections ne reçoivent aucun objet métier natif.
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    path::PathBuf,
};
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    ExecuteScriptCompletedHandler, Microsoft::Web::WebView2::Win32::*,
};
use windows::{
    core::{w, Error, Interface, Result, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{
            E_FAIL, E_INVALIDARG, E_POINTER, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM,
        },
        System::{
            Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
            WindowsAndMessaging::*,
        },
    },
};
mod contenu;

const CLASSE: PCWSTR = w!("CadreUI.Bureau");
const FERMER: u32 = WM_APP + 61;
const ECHEC: u32 = WM_APP + 62;
const ATTENTE: usize = 87;
const RETOUR: usize = 88;
thread_local! {
    static CONTROLE:Cell<Option<bool>>=const{Cell::new(None)};
    static PRINCIPALE:Cell<HWND>=Cell::new(HWND::default());
    static CONTROLES:RefCell<BTreeMap<usize,ICoreWebView2Controller>>=const{RefCell::new(BTreeMap::new())};
}

fn controle(h: HWND) -> Option<ICoreWebView2Controller> {
    CONTROLES.with_borrow(|v| v.get(&(h.0 as usize)).cloned())
}
fn poster(h: HWND, msg: u32) {
    unsafe {
        let _ = PostMessageW(Some(h), msg, WPARAM(0), LPARAM(0));
    }
}
fn ajuster(h: HWND, c: &ICoreWebView2Controller) -> Result<()> {
    unsafe {
        if IsIconic(h).as_bool() {
            return c.SetIsVisible(false);
        }
        let mut r = RECT::default();
        GetClientRect(h, &mut r)?;
        c.SetBounds(r)?;
        c.SetIsVisible(true)
    }
}
fn liberer(h: HWND) {
    let c = CONTROLES.with_borrow_mut(|v| v.remove(&(h.0 as usize)));
    if let Some(c) = c {
        unsafe {
            let _ = c.Close();
        }
    }
}

// Aucun emprunt de la table des contrôleurs ne traverse un appel à COM.
// Un appel peut déclencher une nouvelle livraison de messages Win32.
extern "system" fn procedure(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let racine = h == PRINCIPALE.get();
        match msg {
            WM_DPICHANGED if lp.0 != 0 => {
                // Windows garantit un RECT valide pour la durée de ce message.
                let r = *(lp.0 as *const RECT);
                let _ = SetWindowPos(
                    h,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                return LRESULT(0);
            }
            WM_SIZE | WM_MOVE | WM_SETFOCUS => {
                if let Some(c) = controle(h) {
                    let _ = match msg {
                        WM_MOVE => c.NotifyParentWindowPositionChanged(),
                        WM_SETFOCUS => c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC),
                        _ => ajuster(h, &c),
                    };
                }
            }
            WM_CLOSE if !racine => {
                // Demander le retour du nœud avant de détruire la vue secondaire.
                if let Some(v) = controle(h).and_then(|c| c.CoreWebView2().ok()) {
                    let fin = ExecuteScriptCompletedHandler::create(Box::new(move |_, _| {
                        poster(h, FERMER);
                        Ok(())
                    }));
                    if SetTimer(Some(h), RETOUR, 2000, None) != 0
                        && v.ExecuteScript(
                            w!("window.dispatchEvent(new Event('cadre-rattacher'))"),
                            &fin,
                        )
                        .is_ok()
                    {
                        return LRESULT(0);
                    }
                }
                poster(h, FERMER);
                return LRESULT(0);
            }
            WM_TIMER if wp.0 == RETOUR => poster(h, FERMER),
            WM_TIMER if wp.0 == ATTENTE => poster(h, ECHEC),
            ECHEC => {
                let _ = KillTimer(Some(h), ATTENTE);
                if racine {
                    CONTROLE.set(Some(false));
                } else {
                    let _=MessageBoxW(Some(h),w!("Impossible de charger le bureau. Vérifiez le runtime Microsoft Edge WebView2."),w!("Cadre UI"),MB_ICONERROR|MB_OK);
                }
                let _ = DestroyWindow(h);
                return LRESULT(0);
            }
            FERMER | WM_CLOSE => {
                let _ = DestroyWindow(h);
                return LRESULT(0);
            }
            WM_DESTROY => {
                liberer(h);
                if racine {
                    PostQuitMessage(0);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(h, msg, wp, lp)
    }
}

fn fenetre(titre: &str, parent: Option<HWND>) -> Result<HWND> {
    unsafe {
        let (largeur, hauteur) = if parent.is_some() {
            (980, 720)
        } else {
            (1366, 850)
        };
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CLASSE,
            &HSTRING::from(titre),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            largeur,
            hauteur,
            parent,
            None,
            Some(HINSTANCE(GetModuleHandleW(None)?.0)),
            None,
        )
    }
}
struct Projection {
    demande: ICoreWebView2NewWindowRequestedEventArgs,
    attente: ICoreWebView2Deferral,
}
impl Drop for Projection {
    fn drop(&mut self) {
        unsafe {
            let _ = self.attente.Complete();
        }
    }
}
fn detacher(
    env: &ICoreWebView2Environment,
    demande: ICoreWebView2NewWindowRequestedEventArgs,
) -> Result<()> {
    let projection = Projection {
        attente: unsafe { demande.GetDeferral()? },
        demande,
    };
    let h = fenetre("Cadre UI", Some(PRINCIPALE.get()))?;
    if let Err(e) = installer(h, env, None, Some(projection)) {
        unsafe {
            let _ = DestroyWindow(h);
        }
        return Err(e);
    }
    Ok(())
}
fn installer(
    h: HWND,
    env: &ICoreWebView2Environment,
    page: Option<String>,
    projection: Option<Projection>,
) -> Result<()> {
    let environnement = env.clone();
    let pret = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |hr, c| {
        let resultat = hr.and_then(|_| {
            let c = c.ok_or_else(|| Error::from(E_POINTER))?;
            unsafe {
                if !IsWindow(Some(h)).as_bool() {
                    return c.Close();
                }
                let v = c.CoreWebView2()?;
                contenu::parametrer(&c, &v)?;
                // WebView2 remplace la page interne à SetNewWindow. Les gestionnaires
                // de ressources doivent être installés sur la vue définitive.
                if let Some(p) = &projection {
                    p.demande.SetNewWindow(&v)?;
                }
                contenu::configurer(h, &environnement, &v, page)?;
                ajuster(h, &c)?;
                if let Some(p) = projection {
                    p.demande.SetHandled(true)?;
                    drop(p);
                } else {
                    v.Navigate(contenu::URL)?;
                }
                CONTROLES.with_borrow_mut(|m| m.insert(h.0 as usize, c));
                if CONTROLE.get().is_none() {
                    let _ = KillTimer(Some(h), ATTENTE);
                }
                let _ = ShowWindow(
                    h,
                    if h == PRINCIPALE.get() {
                        SW_MAXIMIZE
                    } else {
                        SW_SHOWNORMAL
                    },
                );
                Ok(())
            }
        });
        if resultat.is_err() {
            poster(h, ECHEC)
        }
        Ok(())
    }));
    unsafe { env.CreateCoreWebView2Controller(h, &pret) }
}

fn session(titre: &str, profil: PathBuf, html: String) -> Result<()> {
    let h = fenetre(titre, None)?;
    PRINCIPALE.set(h);
    let demarrer =
        CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |hr, env| {
            if hr
                .and_then(|_| {
                    installer(
                        h,
                        &env.ok_or_else(|| Error::from(E_POINTER))?,
                        Some(html),
                        None,
                    )
                })
                .is_err()
            {
                poster(h, ECHEC)
            }
            Ok(())
        }));
    let resultat = (|| unsafe {
        if SetTimer(Some(h), ATTENTE, 45000, None) == 0 {
            return Err(Error::from_thread());
        }
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(profil.as_path()),
            None,
            &demarrer,
        )?;
        let mut message = MSG::default();
        loop {
            match GetMessageW(&mut message, None, 0, 0).0 {
                -1 => return Err(Error::from_thread()),
                0 if CONTROLE.get() == Some(false) => return Err(Error::from(E_FAIL)),
                0 => return Ok(()),
                _ => {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    })();
    PRINCIPALE.set(HWND::default());
    unsafe {
        if IsWindow(Some(h)).as_bool() {
            let _ = DestroyWindow(h);
        }
    }
    resultat
}

/// Appeler depuis le thread principal. Fournir un document de confiance généré
/// par Cadre UI et une clé de profil stable sans nom d'utilisateur.
pub fn ouvrir(cle: &str, titre: &str, html: String) -> Result<()> {
    executer(cle, titre, html, None)
}

/// Ouvre le même bureau puis contrôle que le module embarqué a effectivement
/// monté une vue active et un onglet. Une fermeture anticipée est un échec.
pub fn verifier(cle: &str, html: String) -> Result<()> {
    executer(cle, "Cadre UI · contrôle", html, Some(false))
}
fn executer(cle: &str, titre: &str, html: String, controle: Option<bool>) -> Result<()> {
    if !crate::bureau::valide(cle)
        || html.is_empty()
        || html.len() > 64 * 1024 * 1024
        || !PRINCIPALE.get().0.is_null()
    {
        return Err(Error::from(E_INVALIDARG));
    }
    CONTROLE.set(controle);
    let profil =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(|| Error::from(E_FAIL))?)
            .join("CadreUI")
            .join(format!("profil-{cle}"));
    std::fs::create_dir_all(&profil).map_err(|_| Error::from(E_FAIL))?;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let classe = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASSE,
            lpfnWndProc: Some(procedure),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: LoadIconW(None, IDI_APPLICATION)?,
            ..Default::default()
        };
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let resultat = if RegisterClassW(&classe) == 0 {
            Err(Error::from_thread())
        } else {
            let r = session(titre, profil, html);
            let _ = UnregisterClassW(CLASSE, Some(instance));
            r
        };
        CoUninitialize();
        resultat
    }
}
