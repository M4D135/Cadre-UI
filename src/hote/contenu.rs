//! Une ressource en mémoire. Aucun répertoire partagé, serveur local ou pont
//! d'exécution de commandes. Les vues secondaires partagent le même environnement.
use super::*;
use webview2_com::{
    take_pwstr, DocumentTitleChangedEventHandler, DownloadStartingEventHandler,
    LaunchingExternalUriSchemeEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler,
    WebResourceRequestedEventHandler, WindowCloseRequestedEventHandler,
};
use windows::Win32::UI::Shell::SHCreateMemStream;

const ADRESSE: &str = "https://cadre.invalid/bureau";
pub(super) const URL: PCWSTR = w!("https://cadre.invalid/bureau");
fn lire(obtenir: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut p = PWSTR::null();
    obtenir(&mut p)?;
    Ok(take_pwstr(p))
}
pub(super) fn parametrer(c: &ICoreWebView2Controller, v: &ICoreWebView2) -> Result<()> {
    unsafe {
        c.cast::<ICoreWebView2Controller4>()?
            .SetAllowExternalDrop(false)?;
        let s: ICoreWebView2Settings4 = v.Settings()?.cast()?;
        s.SetAreHostObjectsAllowed(false)?;
        s.SetIsWebMessageEnabled(false)?;
        s.SetAreDevToolsEnabled(false)?;
        s.SetAreBrowserAcceleratorKeysEnabled(false)?;
        s.SetAreDefaultContextMenusEnabled(false)?;
        s.SetAreDefaultScriptDialogsEnabled(false)?;
        s.SetIsGeneralAutofillEnabled(false)?;
        s.SetIsPasswordAutosaveEnabled(false)?;
        s.SetIsStatusBarEnabled(false)?;
    }
    Ok(())
}
pub(super) fn configurer(
    h: HWND,
    env: &ICoreWebView2Environment,
    v: &ICoreWebView2,
    page: Option<String>,
) -> Result<()> {
    unsafe {
        let principale = page.is_some();
        let mut jeton = 0;
        let environnement = env.clone();
        v.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        v.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move|_,args|{
            if let Some(e)=args{
                let autorise=e.Request().and_then(|r|lire(|p|r.Uri(p))).is_ok_and(|uri|uri==ADRESSE);
                let reponse=match page.as_deref().filter(|_|autorise) {
                    Some(html)=>{
                        let flux=SHCreateMemStream(Some(html.as_bytes())).ok_or_else(||Error::from(E_FAIL))?;
                        environnement.CreateWebResourceResponse(&flux,200,w!("OK"),w!("Content-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff"))?
                    }
                    None=>environnement.CreateWebResourceResponse(None,403,w!("Forbidden"),w!("Cache-Control: no-store"))?,
                };
                e.SetResponse(&reponse)?;
            }
            Ok(())
        })),&mut jeton)?;
        if principale && CONTROLE.get().is_some() {
            v.add_NavigationCompleted(&webview2_com::NavigationCompletedEventHandler::create(Box::new(move|vue,_|{
                let fin=ExecuteScriptCompletedHandler::create(Box::new(move|hr,resultat|{
                    CONTROLE.set(Some(hr.is_ok() && resultat=="true"));
                    poster(h,FERMER);
                    Ok(())
                }));
                if let Some(v)=vue {
                    let test=w!("!!(document.querySelector('#deskStage .dk-current') && document.querySelector('#deskTabs [aria-current=page]') && document.querySelector('main .dk-pane:not([hidden])'))");
                    if v.ExecuteScript(test,&fin).is_err(){poster(h,ECHEC)}
                }else{poster(h,ECHEC)}
                Ok(())
            })),&mut jeton)?;
        }
        v.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(e) = args {
                    let cible = if principale { ADRESSE } else { "about:blank" };
                    if !lire(|p| e.Uri(p)).is_ok_and(|u| u == cible) {
                        e.SetCancel(true)?
                    }
                }
                Ok(())
            })),
            &mut jeton,
        )?;
        v.add_FrameNavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_, args| {
                if let Some(e) = args {
                    e.SetCancel(true)?
                }
                Ok(())
            })),
            &mut jeton,
        )?;
        v.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(e) = args {
                    e.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?
                }
                Ok(())
            })),
            &mut jeton,
        )?;
        v.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(|_, args| {
                if let Some(e) = args {
                    e.SetCancel(true)?
                }
                Ok(())
            })),
            &mut jeton,
        )?;
        if let Ok(v18) = v.cast::<ICoreWebView2_18>() {
            v18.add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                    if let Some(e) = args {
                        e.SetCancel(true)?
                    }
                    Ok(())
                })),
                &mut jeton,
            )?;
        }
        let environnement = env.clone();
        v.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(e) = args {
                    e.SetHandled(true)?;
                    let mut user = windows::core::BOOL(0);
                    e.IsUserInitiated(&mut user)?;
                    if principale
                        && user.as_bool()
                        && lire(|p| e.Uri(p)).is_ok_and(|u| u == "about:blank")
                    {
                        detacher(&environnement, e)?;
                    }
                }
                Ok(())
            })),
            &mut jeton,
        )?;
        v.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                poster(h, FERMER);
                Ok(())
            })),
            &mut jeton,
        )?;
        v.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |vue, _| {
                if let Some(v) = vue {
                    let titre = lire(|p| v.DocumentTitle(p))?;
                    if !titre.is_empty() && titre != "about:blank" {
                        SetWindowTextW(h, &HSTRING::from(titre))?;
                    }
                }
                Ok(())
            })),
            &mut jeton,
        )?;
    }
    Ok(())
}
