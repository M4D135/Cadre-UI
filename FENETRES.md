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
| Clic sur le titre marqué d’une flèche | Restaurer la fenêtre réduite et rappeler cette seule fenêtre. |
| Alt + R | Dans une fenêtre, rattacher sa section. Depuis le bureau, rappeler toutes les sections. |
| Alt + Espace sous Windows | Choisir **Déplacer vers un écran** ou **Placer cette fenêtre**. Respecter la barre des tâches et les dimensions minimales. |

Quand Alt + D ouvre déjà une consultation en lecture seule, conserver cette commande et proposer Alt + Maj + D pour la fenêtre interactive. La flèche sortante sert à détacher, les rectangles superposés à réunir, le rectangle divisé à répartir. Afficher un nom accessible sur les boutons reconstruits.

## Exemple d’intégration de WAPTEXT

La [révision de travail 759a75b](https://github.com/M4D135/WAPTEXT/tree/759a75b57d20682ec3f6a37ce6196e6b1543e236) est indépendante des archives de la série 3.5. Le modèle reste utilisable sans ces sources.

- Le [contrôleur Rust](https://github.com/M4D135/WAPTEXT/blob/759a75b57d20682ec3f6a37ce6196e6b1543e236/Rust/src/controller/seconde.rs) filtre les identifiants locaux et invalide les demandes de l’ancienne session. L’autorisation du pilote distant reste distincte.
- L’[hôte Win32](https://github.com/M4D135/WAPTEXT/blob/759a75b57d20682ec3f6a37ce6196e6b1543e236/Rust/src/window/onglets.rs) permet uniquement une fenêtre vide nommée, demandée par un geste de l’utilisateur depuis le document de confiance. Il refuse les navigations externes, les sous-fenêtres en cascade et tout second pont métier.
- Le [placement](https://github.com/M4D135/WAPTEXT/blob/759a75b57d20682ec3f6a37ce6196e6b1543e236/Rust/src/window/placement.rs) utilise la zone de travail de chaque écran. La liste est recalculée à l’ouverture du menu. Un branchement ou débranchement pendant le choix invalide la commande. Les deux parties d’un partage se rejoignent même avec un nombre impair de pixels.
- L’[adaptateur de la page](https://github.com/M4D135/WAPTEXT/blob/759a75b57d20682ec3f6a37ce6196e6b1543e236/Rust/interface/bureau.js) déplace le nœud de la section et garde son emplacement. Chaque titre reste disponible. Les vues exclues de la mosaïque masquent leur contenu lorsqu’elles sont inactives. Le masquage, une confirmation ou la perte de droits réunissent les vues selon les règles de la console.

Pour demander le premier plan, retrouver le cadre à partir du nom de la section et de la génération de session. Seule la page initiale de confiance peut envoyer ce nom. La vue ne fournit aucune poignée native. Si le cadre appartient toujours au bureau actif, restaurer une fenêtre réduite puis appeler [SetForegroundWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow). Comparer ensuite `GetForegroundWindow()` à la poignée attendue. Si le système refuse ou si une autre application a pris la main, signaler la fenêtre sans insister. Une réception de focus ne doit pas produire une autre demande.

## Vérifier une adaptation

1. Rejouer le [test des onglets](https://github.com/M4D135/WAPTEXT/blob/759a75b57d20682ec3f6a37ce6196e6b1543e236/Tests/test-onglets-fenetres.js) sur un jeu synthétique adapté au produit. Comparer les contrôles avant et après le retour, puis les appels émis pendant le geste.
2. Essayer aussi une section interdite, un masquage pendant l’ouverture, une fenêtre bloquée et un changement d’identité. Aucune action ne doit être rejouée automatiquement.
3. Vérifier la réouverture du menu au clavier avec les technologies d’assistance. Après une première ouverture, le contrôle peut être exposé comme un menu replié à développer.
4. Sur le poste cible, contrôler les écrans de DPI différents, les débordements, le lecteur d’écran, la fermeture système, le retour à l’index choisi et la restauration des préférences.
5. Détacher une fiche puis revenir dans un champ de la fenêtre principale. Saisir du texte, en sélectionner une partie et fermer la fiche en arrière-plan. Contrôler que le même champ reste actif, que sa sélection reste en place et que la frappe suivante arrive dans ce champ. Refaire le test avec un dialogue ouvert ou le masquage actif. Le retour ne doit jamais transférer le clavier derrière un dialogue.
6. Conserver séparément les résultats du navigateur, ceux de l’hôte natif, la révision du produit et celle du banc. Une vérification du cadre ne valide pas les opérations métier qu’il contient.

## Vérification de référence

Le [banc Windows initial](https://github.com/M4D135/WAPTEXT/actions/runs/53138442881) ajoute une instrumentation de test à la révision f349eda. [Le scénario Rust](https://github.com/M4D135/WAPTEXT/blob/928ae5c176a09f90feec81e8f00c2999042be56e/Rust/src/controller/relais/portable/bureau.rs) utilise les contrôles d’accessibilité et un inventaire fictif. Il vérifie le premier plan, la sélection d’une fiche, le détachement de l’inventaire et les treize placements, puis récupère le filtre après rattachement et après fermeture système. Il actionne « Répartir » avec Invoke à la première ouverture et Expand lorsque le menu est replié.

Sur la [révision cab590c](https://github.com/M4D135/WAPTEXT/actions/runs/53142676687), le [bureau Windows](https://github.com/M4D135/WAPTEXT/actions/runs/53147134556) vérifie le démarrage du portable et les thèmes. Dans Chromium, trente cycles de fermeture en arrière-plan ont conservé la saisie, le focus, la sélection de texte et la frappe suivante. Le nombre d’appels de lecture est resté à deux. Le test du retour au titre a aussi réussi sur trente cycles répartis entre le bouton, le clavier et la fermeture système.

Le [contrôle Windows du portable](https://github.com/M4D135/WAPTEXT/actions/runs/53147986956) a utilisé l’exécutable extrait de cette même archive. Le [banc Rust](https://github.com/M4D135/WAPTEXT/blob/16a72661a5bb1a1f7e58aec2bcf16b7f724354f6/Rust/src/controller/relais/portable/bureau.rs) compare les empreintes et le contenu de l’interface avant le scénario. Il vérifie les treize placements, le retour du filtre après rattachement et après fermeture système. Il détache ensuite la fiche, saisit une autre valeur dans l’inventaire et ferme la fiche en arrière-plan. Le même champ conserve sa valeur et le focus pendant les dix contrôles qui suivent la fermeture.

Dans cette ancienne révision, les 39 sections ont été ouvertes séparément dans Chromium sur données fictives. Quinze pouvaient cohabiter avec d’autres sections détachées. Les autres revenaient au changement de section. Le banc Windows a manipulé l’inventaire et la fiche. La coexistence de plusieurs écrans physiques à différentes échelles reste à tester sur matériel.

## Bureau multifenêtre

Dans [le diagnostic Windows](https://github.com/M4D135/WAPTEXT/actions/runs/53163846734), le [test Rust](https://github.com/M4D135/WAPTEXT/blob/a0e41aaa9fcee370cf8c161fd673795987e6e16f/Rust/src/controller/relais/portable/bureau.rs) a invoqué six fois les titres de deux fenêtres. Le bureau était au premier plan avant chaque geste. Les six mesures ont retrouvé le cadre attendu, y compris les deux restaurations après réduction. Le menu indiquait un moniteur, correctement coché. Le filtre et la saisie ont été conservés. Le contrôle complémentaire avec Chromium et pont fictif a ouvert les 39 sections WAPTEXT simultanément, rendu une section au clavier, fermé une deuxième et rappelé les 37 restantes. Les 39 nœuds initiaux ont été retrouvés.

Le [diagnostic Windows à neuf fenêtres](https://github.com/M4D135/WAPTEXT/actions/runs/53166143550) a vérifié la présence simultanée des neuf cadres de la barre d’origine. Pour chaque titre dans l’ordre inverse, il ramène d’abord le bureau au premier plan, invoque le titre puis mesure deux fois la fenêtre Windows réellement active. Les neuf titres ont rappelé la bonne fenêtre. Le retour collectif a conservé le filtre. Le [scénario Rust](https://github.com/M4D135/WAPTEXT/blob/8f981b22102ee666af54adbba446522c3f72c0b6/Rust/src/controller/relais/portable/bureau.rs) attend le bureau actif et retrouve le bouton Répartir si WebView2 a remplacé cet élément. Il ne rejoue aucune commande métier. L’essai utilise un seul moniteur et un programme de développement compilé sur le banc. Sur le rendu de WAPTEXT dans Chromium, 41 clics sur les 39 sections détachées ont activé uniquement la section demandée après chargement.

Dans le modèle, `Espace::activer` indique si la cible est le bureau ou une fenêtre. L’atelier laisse détacher ses neuf titres. Lorsque le dernier volet quitte le bureau, la barre reste active et la surface libre donne accès au rappel individuel ou collectif. Chaque produit conserve ses propres droits et les exclusions des sections protégées.

Sur données fictives, Chrome avec affichage a donné le focus à la seule fenêtre attendue après douze clics sur les neuf onglets, y compris deux clics successifs sur Inventaire. Le test démarre chaque fois sur le bureau. Le test séparé de placement utilise trois moniteurs virtuels. Il vérifie le déplacement à gauche et à droite, le retrait d’un écran après ouverture du sélecteur, le refus de permission et le maintien des contrôles. Cette vérification ne mesure pas la superposition des fenêtres du système.

[Les neuf fenêtres détachées](docs/fenetres-detachees.png) · [Le choix parmi trois écrans](docs/choisir-ecran.png)

## Utiliser le calcul de placement dans un autre produit

Le module Rust [placement](src/placement.rs) reçoit la zone utile de l’écran en pixels et la taille actuelle de la fenêtre. Il fournit les treize positions de WAPTEXT et la commande **Remplir** de l’atelier. L’hôte applique les dimensions minimales de ses propres vues. Un partage calcule une seule frontière pour les deux côtés, y compris si l’écran commence à une coordonnée négative.

```rust
use cadre_ui::placement::{Placement, Zone};
let ecran = Zone { x: -1921, y: 0, largeur: 1921, hauteur: 1079 };
let liste = Placement::DeuxTiersGauche.zone(ecran, (960, 680)).unwrap();
let fiche = Placement::TiersDroit.zone(ecran, (960, 680)).unwrap();
assert_eq!(liste.x + liste.largeur, fiche.x);
```

Dans l’atelier, utilisez **Alt + Maj + D** depuis un titre pour détacher, puis le même raccourci dans la fenêtre pour la rattacher. **Alt + R** rattache la fenêtre courante ou les rappelle toutes depuis le bureau. Laissez le focus au contrôle en cours de saisie dans la console si une autre fenêtre se ferme. Le [correctif WAPTEXT](https://github.com/M4D135/WAPTEXT/commit/cab590c03adcc728a17995cc8c4ac83035a829f2) apporte cette gestion du clavier à l’application.

Dans une fenêtre détachée de l’atelier, ouvrez **Répartir la fenêtre** avec Alt + M, puis **Choisir l’écran**. L’autorisation [de lecture des écrans](https://developer.mozilla.org/en-US/docs/Web/API/Window/getScreenDetails) est demandée uniquement à ce moment. Le modèle relit la destination avant le déplacement. Le refus et l’absence de cette fonction laissent accessibles le déplacement manuel et les quatorze placements. Aucun identifiant d’écran n’est enregistré.

Le navigateur peut bloquer l’ouverture, ignorer une demande de position ou appliquer ses propres dimensions. Vérifier le cadre natif du produit sur les écrans de destination.
