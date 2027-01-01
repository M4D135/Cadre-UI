//! Rendu de la console de référence. Aucun accès réseau, ni script embarqué.
//! L'hôte injecte ses fragments de confiance et contrôle les actions du produit.
use crate::{emath::Rect, Espace, Id, Refus, Section};
use std::fmt::Write as _;

pub const STYLE: &str = include_str!("../style/cadre.css");
pub const REFERENCE: &str = "reference/apres-07-trio.png";
pub const FINITIONS: &str = "reference/trio-finitions.png";
pub const SOMBRE: &str = "reference/trio-sombre.png";

/// Seuls les gabarits compilés entrent comme balisage. Les données restent du texte.
#[derive(Clone, Default)]
pub struct Fragment(pub(crate) String);
impl Fragment {
    pub fn gabarit(html: &'static str) -> Self {
        Self(html.to_owned())
    }
    pub fn texte(valeur: &str) -> Self {
        Self(
            valeur
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&#39;"),
        )
    }
    pub fn ajouter(&mut self, autre: Self) {
        self.0.push_str(&autre.0);
    }
    pub fn html(&self) -> &str {
        &self.0
    }
}

/// Une zone par composant, y compris les commandes de la vue et les deux pieds de page.
#[derive(Default)]
pub struct Cadre {
    pub marque: Fragment,
    pub arbre: Fragment,
    pub navigation: Fragment,
    pub bandeau: Fragment,
    pub menus: Fragment,
    pub onglets: Fragment,
    pub commandes: Fragment,
    pub complement: Fragment,
    pub etat: Fragment,
    pub sombre: bool,
}

pub struct Volet {
    pub icone: &'static str,
    pub contenu: Fragment,
}

pub const ECRAN: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 3H20Q22 3 22 5V15Q22 17 20 17H4Q2 17 2 15V5Q2 3 4 3ZM12 17V21M8 21H16"></path></svg>"#;
pub const PAQUET: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2L22 7V17L12 22 2 17V7ZM2 7L12 12 22 7M12 12V22M7 4.5L17 9.5V14"></path></svg>"#;
const REUNIR: &str = r#"<button class="link dk-small" title="Réunir les sections" type="button" aria-label="Réunir les sections" data-cadre="reunir"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 9H21V21H9ZM15 5V3H3V15H5"></path></svg><span>Réunir les sections</span></button>"#;

impl Cadre {
    /// Le rappel est appelé une seule fois par volet visible, jamais en mode masqué.
    /// La surbrillance facultative décrit le volet sous le pointeur, sans changer l'actif.
    pub fn rendre(
        &self,
        titre: &str,
        espace: &Espace,
        survol: Option<Id>,
        mut vue: impl FnMut(Section) -> Result<Volet, Refus>,
    ) -> Result<String, Refus> {
        if espace.masque {
            return Err(Refus::Confirmation);
        }
        let actif = espace.actif();
        let theme = if self.sombre { "dark" } else { "light" };
        let mut html = format!(
            r##"<!doctype html>
<html lang="fr" data-theme="{theme}" data-density="comfort" data-contrast="normal" style="--fc-head:0px">
<head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'none'; style-src 'unsafe-inline'; img-src data:; connect-src 'none'; base-uri 'none'; form-action 'none'">
<title>{}</title><style>{STYLE}
{}</style></head>
<body data-page="{}"><a id="wxSkip" href="#title">Aller au contenu</a>
<aside>{}{}{}</aside>
<header>{}</header>
<main id="main" aria-busy="false"><div class="content">
<div id="wxDesk"><div id="deskMenus">{}</div><div id="deskStrip">{}</div></div>
<div class="page-head">{}</div>{}
"##,
            Fragment::texte(titre).html(),
            include_str!("../style/volets.css"),
            Fragment::texte(actif).html(),
            self.marque.html(),
            self.arbre.html(),
            self.navigation.html(),
            self.bandeau.html(),
            self.menus.html(),
            self.onglets.html(),
            self.commandes.html(),
            self.complement.html()
        );
        let mut titres = String::new();
        let cases = espace
            .disposition()
            .cases(Rect::from_x_y_ranges(0.0..=1., 0.0..=1.));
        for (&id, rect) in espace.volets().iter().zip(cases) {
            let section = espace.section(id).ok_or(Refus::Inconnue)?;
            let volet = vue(section)?;
            let cle = Fragment::texte(id);
            let cle = cle.html();
            if espace.volets().len() == 1 {
                write!(
                    html,
                    r#"<section class="page" id="{cle}">{}</section>"#,
                    volet.contenu.html()
                )
                .unwrap();
                continue;
            }
            let titre = Fragment::texte(section.titre);
            let titre = titre.html();
            let etat = if actif == id { " dk-current" } else { "" };
            let inerte = if actif == id {
                ""
            } else {
                r#" inert data-dk-inert="""#
            };
            let variables = format!(
                "--x:{};--y:{};--w:{};--h:{}",
                rect.left(),
                rect.top(),
                rect.width(),
                rect.height()
            );
            write!(html,r#"<section class="page dk-pane" id="{cle}"{inerte} style="{variables}">{}</section>"#,volet.contenu.html()).unwrap();
            write!(titres,r#"<div class="dk-cell{etat}" data-pane="{cle}" style="{variables}"><button type="button" class="link" title="{titre}" data-tab-key="{cle}">{}<span>{titre}</span></button>{REUNIR}"#,volet.icone).unwrap();
            if id != actif {
                let cible = if survol == Some(id) {
                    " data-survol"
                } else {
                    ""
                };
                write!(titres,r#"<button class="link dk-cover" type="button" data-activer="{cle}"{cible} title="Activer {titre}"><span>Activer {titre}</span></button>"#).unwrap();
            }
            titres.push_str("</div>");
        }
        html.push_str("</div></main>");
        html.push_str(self.etat.html());
        if !titres.is_empty() {
            write!(html, r#"<div id="deskStage">{titres}</div>"#).unwrap()
        }
        html.push_str("</body></html>");
        Ok(html)
    }
}
