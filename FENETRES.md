# Onglets et fenêtres Windows

Le [Trio](reference/trio-finitions.png) donne la disposition initiale et le [standard](STANDARD.md) décrit les gestes communs. Cette fiche relie le démonstrateur Rust aux sources publiques de WAPTEXT. Chaque application possède son propre contrôleur. Aucun compte de test ni profil machine n’est requis pour consulter les sources.

## Ce que voit l’utilisateur

| Geste | Résultat attendu |
| --- | --- |
| Glisser le titre de 7 pixels dans la barre | La barre indique le point d’insertion. Échap abandonne le geste. |
| Glisser au bord de la zone de travail | Prévisualiser le côté et la taille. La section peut rejoindre une mosaïque. |
| Sortir le titre de la fenêtre | Détacher une section visitée et autorisée. Conserver la saisie et la sélection. |
| Utiliser le menu de l’onglet ou Répartir | Retrouver la commande de détachement sans exiger la souris. |
| Déplacer le titre détaché au-dessus de la barre | Réinsérer l’onglet au repère. |
| Fermer la fenêtre ou choisir Rattacher | Retrouver les contrôles d’origine, y compris les filtres locaux. |
| Alt + R ou Tout réunir | Rappeler les sections et quitter la mosaïque. |
| Alt + Espace sous Windows | Placer le cadre sur son écran, en tenant compte de la barre des tâches et des dimensions minimales. |

Quand Alt + D ouvre déjà une consultation en lecture seule, conserver cette commande et proposer Alt + Maj + D pour la fenêtre interactive. La flèche sortante sert à détacher, les rectangles superposés à réunir, le rectangle divisé à répartir. Afficher un nom accessible sur les boutons reconstruits.

## Ordre des onglets et maintien des volets

Dans le moteur Rust `Espace`, une fenêtre détachée conserve sa place dans l’ordre des onglets. **Tout réunir** et le masquage rétablissent cet ordre, même si les fenêtres sont parties dans un autre ordre. Un rattachement par glissement utilise la position choisie parmi les onglets visibles, en respectant les épingles.

Par exemple, dans le Trio Inventaire, Fiche et Dépôt, fermer ou détacher l’onglet Suivi laisse les trois volets en place. **Annuler** reste disponible si la disposition précédente ne contient pas Suivi. Une disposition qui le contenait est oubliée pour éviter de rouvrir ou de dupliquer la vue.

Si plusieurs volets sont affichés, `Geste::Rattacher` remet l’onglet dans la barre et conserve le volet actif. En vue simple, l’onglet rattaché redevient actif. L’hôte peut demander explicitement `Geste::Ouvrir` pour afficher l’onglet revenu à la place de la mosaïque.

Les [tests du moteur](tests/contrat.rs) contrôlent ces règles. L’atelier WebAssembly gère ses fenêtres avec le navigateur. Dans chaque application Windows, vérifier aussi le retour du clavier, du filtre et de la saisie après une fermeture système.

## Exemple d’intégration de WAPTEXT

La [révision de travail cab590c](https://github.com/M4D135/WAPTEXT/tree/cab590c03adcc728a17995cc8c4ac83035a829f2) est indépendante des archives de la série 3.5. Le modèle reste utilisable sans ces sources.

- Le [contrôleur Rust](https://github.com/M4D135/WAPTEXT/blob/cab590c03adcc728a17995cc8c4ac83035a829f2/Rust/src/controller/seconde.rs) filtre les identifiants locaux et invalide les demandes de l’ancienne session. L’autorisation du pilote distant reste distincte.
- L’[hôte Win32](https://github.com/M4D135/WAPTEXT/blob/cab590c03adcc728a17995cc8c4ac83035a829f2/Rust/src/window/onglets.rs) permet uniquement une fenêtre vide nommée, demandée par un geste de l’utilisateur depuis le document de confiance. Il refuse les navigations externes, les sous-fenêtres en cascade et tout second pont métier.
- Le [placement](https://github.com/M4D135/WAPTEXT/blob/cab590c03adcc728a17995cc8c4ac83035a829f2/Rust/src/window/placement.rs) utilise la zone de travail de l’écran courant. Les deux parties d’un partage se rejoignent même avec un nombre impair de pixels.
- L’[adaptateur de la page](https://github.com/M4D135/WAPTEXT/blob/cab590c03adcc728a17995cc8c4ac83035a829f2/Rust/interface/bureau.js) déplace le nœud de la section et garde son emplacement. Une vue sensible est seule. Le changement de section la rappelle. Le masquage, une confirmation ou la perte de droits réunissent les vues selon les règles de la console.

## Vérifier une adaptation

1. Rejouer le [test des onglets](https://github.com/M4D135/WAPTEXT/blob/cab590c03adcc728a17995cc8c4ac83035a829f2/Tests/test-onglets-fenetres.js) sur un jeu synthétique adapté au produit. Comparer les contrôles avant et après le retour, puis les appels émis pendant le geste.
2. Essayer aussi une section interdite, un masquage pendant l’ouverture, une fenêtre bloquée et un changement d’identité. Aucune action ne doit être rejouée automatiquement.
3. Vérifier la réouverture du menu au clavier avec les technologies d’assistance. Après une première ouverture, le contrôle peut être exposé comme un menu replié à développer.
4. Sur le poste cible, contrôler les écrans de DPI différents, les débordements, le lecteur d’écran, la fermeture système, le retour à l’index choisi et la restauration des préférences.
5. Détacher une fiche puis revenir dans un champ de la fenêtre principale. Saisir du texte, en sélectionner une partie et fermer la fiche en arrière-plan. Contrôler que le même champ reste actif, que sa sélection reste en place et que la frappe suivante arrive dans ce champ. Refaire le test avec un dialogue ouvert ou le masquage actif. Le retour ne doit jamais transférer le clavier derrière un dialogue.
6. Conserver séparément les résultats du navigateur, ceux de l’hôte natif, la révision du produit et celle du banc. Une vérification du cadre ne valide pas les opérations métier qu’il contient.

## Vérification de référence

Le [banc Windows initial](https://github.com/M4D135/WAPTEXT/actions/runs/53138442881) ajoute une instrumentation de test à la révision f349eda. [Le scénario Rust](https://github.com/M4D135/WAPTEXT/blob/928ae5c176a09f90feec81e8f00c2999042be56e/Rust/src/controller/relais/portable/bureau.rs) utilise les contrôles d’accessibilité et un inventaire fictif. Il vérifie le premier plan, la sélection d’une fiche, le détachement de l’inventaire et les treize placements, puis récupère le filtre après rattachement et après fermeture système. Il actionne « Répartir » avec Invoke à la première ouverture et Expand lorsque le menu est replié.

Sur la [révision cab590c](https://github.com/M4D135/WAPTEXT/actions/runs/53142676687), le [bureau Windows](https://github.com/M4D135/WAPTEXT/actions/runs/53147134556) vérifie le démarrage du portable et les thèmes. Dans Chromium, trente cycles de fermeture en arrière-plan ont conservé la saisie, le focus, la sélection de texte et la frappe suivante. Le nombre d’appels de lecture est resté à deux. Le test du retour au titre a aussi réussi sur trente cycles répartis entre le bouton, le clavier et la fermeture système.

Le [contrôle Windows du portable](https://github.com/M4D135/WAPTEXT/actions/runs/53147986956) a utilisé l’exécutable extrait de cette même archive. Le [banc Rust](https://github.com/M4D135/WAPTEXT/blob/16a72661a5bb1a1f7e58aec2bcf16b7f724354f6/Rust/src/controller/relais/portable/bureau.rs) compare les empreintes et le contenu de l’interface avant le scénario. Il vérifie les treize placements, le retour du filtre après rattachement et après fermeture système. Il détache ensuite la fiche, saisit une autre valeur dans l’inventaire et ferme la fiche en arrière-plan. Le même champ conserve sa valeur et le focus pendant les dix contrôles qui suivent la fermeture.

Les 39 sections ont été ouvertes séparément dans Chromium sur données fictives. Quinze peuvent cohabiter avec d’autres sections détachées. Les autres reviennent au changement de section. Le banc Windows a manipulé l’inventaire et la fiche. La coexistence de plusieurs écrans physiques à différentes échelles reste à tester sur matériel.

## Utiliser le calcul de placement dans un autre produit

Le module Rust [placement](src/placement.rs) reçoit la zone utile de l’écran en pixels et la taille actuelle de la fenêtre. Il fournit les treize positions de WAPTEXT et la commande **Remplir** de l’atelier. L’hôte applique les dimensions minimales de ses propres vues. Un partage calcule une seule frontière pour les deux côtés, y compris si l’écran commence à une coordonnée négative.

```rust
use cadre_ui::placement::{Placement, Zone};
let ecran = Zone { x: -1921, y: 0, largeur: 1921, hauteur: 1079 };
let liste = Placement::DeuxTiersGauche.zone(ecran, (960, 680)).unwrap();
let fiche = Placement::TiersDroit.zone(ecran, (960, 680)).unwrap();
assert_eq!(liste.x + liste.largeur, fiche.x);
```

Dans l’atelier, utilisez **Alt + Maj + D** depuis un titre pour détacher, puis le même raccourci dans la fenêtre pour la rattacher. **Alt + R** rappelle toutes les fenêtres. Laissez le focus au contrôle en cours de saisie dans la console si une autre fenêtre se ferme. Le [correctif WAPTEXT](https://github.com/M4D135/WAPTEXT/commit/cab590c03adcc728a17995cc8c4ac83035a829f2) apporte cette gestion du clavier à l’application.

Le navigateur peut bloquer l’ouverture, ignorer une demande de position ou appliquer ses propres dimensions. Vérifier le cadre natif du produit sur les écrans de destination.
