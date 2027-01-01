//! Placement d'une fenêtre dans la zone utile de son écran, en pixels.
//! Le produit choisit l'écran, applique les minima et déplace son propre cadre.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    pub x: i32,
    pub y: i32,
    pub largeur: i32,
    pub hauteur: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    Gauche,
    Droite,
    Haut,
    Bas,
    HautGauche,
    HautDroit,
    BasGauche,
    BasDroit,
    DeuxTiersGauche,
    TiersDroit,
    TiersGauche,
    DeuxTiersDroite,
    Centrer,
    Remplir,
}
impl Placement {
    pub const MENU: [(Self, &'static str); 14] = [
        (Self::Gauche, "Gauche"),
        (Self::Droite, "Droite"),
        (Self::Haut, "Haut"),
        (Self::Bas, "Bas"),
        (Self::HautGauche, "Haut gauche"),
        (Self::HautDroit, "Haut droit"),
        (Self::BasGauche, "Bas gauche"),
        (Self::BasDroit, "Bas droit"),
        (Self::DeuxTiersGauche, "⅔ gauche"),
        (Self::TiersDroit, "⅓ droit"),
        (Self::TiersGauche, "⅓ gauche"),
        (Self::DeuxTiersDroite, "⅔ droite"),
        (Self::Centrer, "Centrer"),
        (Self::Remplir, "Remplir"),
    ];
    /// Deux zones jointives partagent la même frontière, même à gauche
    /// de l'écran d'origine ou si la largeur ne se divise pas exactement.
    pub fn zone(self, ecran: Zone, taille: (i32, i32)) -> Option<Zone> {
        use Placement::*;
        let (w, h) = (ecran.largeur, ecran.hauteur);
        if w <= 0 || h <= 0 {
            return None;
        }
        let (m, n, t, u) = (w / 2, h / 2, w / 3, (i64::from(w) * 2 / 3) as i32);
        let (x, y, d, b) = match self {
            Gauche => (0, 0, m, h),
            Droite => (m, 0, w, h),
            Haut => (0, 0, w, n),
            Bas => (0, n, w, h),
            HautGauche => (0, 0, m, n),
            HautDroit => (m, 0, w, n),
            BasGauche => (0, n, m, h),
            BasDroit => (m, n, w, h),
            DeuxTiersGauche => (0, 0, u, h),
            TiersDroit => (u, 0, w, h),
            TiersGauche => (0, 0, t, h),
            DeuxTiersDroite => (t, 0, w, h),
            Centrer => {
                let (l, a) = (taille.0.clamp(1, w), taille.1.clamp(1, h));
                let (x, y) = ((w - l) / 2, (h - a) / 2);
                (x, y, x + l, y + a)
            }
            Remplir => (0, 0, w, h),
        };
        if d <= x || b <= y {
            return None;
        }
        Some(Zone {
            x: ecran.x.checked_add(x)?,
            y: ecran.y.checked_add(y)?,
            largeur: d - x,
            hauteur: b - y,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::{Placement::*, *};
    const ECRAN: Zone = Zone {
        x: -1921,
        y: -45,
        largeur: 1921,
        hauteur: 1079,
    };
    #[test]
    fn partage_sans_trou_ni_chevauchement() {
        for largeur in [901, 1366, 1920, 1921, 1922] {
            let e = Zone { largeur, ..ECRAN };
            let z = |p: Placement| p.zone(e, (801, 511)).unwrap();
            for (g, d) in [
                (Gauche, Droite),
                (DeuxTiersGauche, TiersDroit),
                (TiersGauche, DeuxTiersDroite),
                (HautGauche, HautDroit),
                (BasGauche, BasDroit),
            ] {
                assert_eq!(z(g).x + z(g).largeur, z(d).x);
                assert_eq!(z(g).largeur + z(d).largeur, largeur);
            }
            for (h, b) in [(Haut, Bas), (HautGauche, BasGauche), (HautDroit, BasDroit)] {
                assert_eq!(z(h).y + z(h).hauteur, z(b).y);
                assert_eq!(z(h).hauteur + z(b).hauteur, e.hauteur)
            }
            assert_eq!(z(TiersGauche).largeur, largeur / 3);
            assert_eq!(z(DeuxTiersGauche).largeur, largeur * 2 / 3);
        }
    }
    #[test]
    fn centrer_sans_agrandir_et_refuser_un_ecran_absent() {
        assert_eq!(
            Centrer.zone(ECRAN, (801, 511)),
            Some(Zone {
                x: -1361,
                y: 239,
                largeur: 801,
                hauteur: 511
            })
        );
        assert_eq!(Centrer.zone(ECRAN, (2900, 2200)), Some(ECRAN));
        assert_eq!(Remplir.zone(ECRAN, (500, 400)), Some(ECRAN));
        for (p, _) in Placement::MENU {
            assert_eq!(
                p.zone(
                    Zone {
                        largeur: 0,
                        ..ECRAN
                    },
                    (400, 200)
                ),
                None
            )
        }
    }
}
