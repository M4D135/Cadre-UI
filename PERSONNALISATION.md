# Personnaliser le bureau Trio

Le [bureau commun](BUREAU.md) propose également GLPI Pilot et Bibliothèque. Les réglages de chaque produit ont une clé distincte. Un déplacement respecte la zone des épingles. Pour changer de zone, choisir explicitement **Épingler** ou **Désépingler**.

Le premier lancement montre le [Trio de référence](reference/trio-finitions.png). Les changements sont locaux. **Affichage → Restaurer le Trio d’origine** remet les groupes, les colonnes, les volets, les onglets et le thème à leur place. Les trois sauvegardes restent disponibles.

## Essayer la version interactive

Utiliser Rust avec la cible wasm32-unknown-unknown et le répertoire target par défaut. Depuis la racine du dépôt, exécuter les deux commandes dans cet ordre après chaque changement.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --target wasm32-unknown-unknown --features atelier --lib
cargo run --locked --features atelier --example atelier > atelier.html
```

Ouvrir le fichier dans un navigateur de bureau. Une fois généré, il fonctionne hors ligne. Les liaisons WebAssembly sont générées par wasm-bindgen, la logique de personnalisation est en Rust. Le navigateur peut restreindre le stockage local, les fenêtres indépendantes et leur position. Une fenêtre bloquée laisse l’onglet en place.

## Gestes à partager entre les applications

| Commande | Effet attendu |
| --- | --- |
| Flèches, Début et Fin sur un titre | Déplacer le focus. Entrée ou Espace active la section. |
| Alt + gauche ou droite, Alt + Début ou Fin | Déplacer l’onglet ou permuter le volet dont le titre a le focus. |
| Glisser le titre de 7 px puis le ramener sur la barre | La ligne bleue indique le point d’insertion. Déposer un titre de volet réunit les sections. |
| Glisser vers le centre d’un autre volet | Échanger les contenus des deux emplacements. |
| Glisser vers un bord | Prévisualiser le côté et y installer la section. Échap annule. |
| Clic droit sur le titre, ou chevron de l’onglet | Déplacer, épingler, isoler, détacher ou fermer. Désépingler avant de fermer. Le dernier onglet reste accessible. |
| Glisser hors des volets et de la barre, ou Alt + Maj + D | Ouvrir une fenêtre indépendante. Le titre reçoit le focus à l’ouverture puis au retour. Alt + D reste disponible dans le modèle sans projection. |
| Glisser le titre « Rattacher » vers la barre | Réinsérer à l’endroit indiqué. Un clic sur ce titre ou la fermeture de la fenêtre réinsère à sa place. |
| Répartir ou Alt + M | Choisir le côté, réunir, répartir en deux tiers, en trio ou en quarts. |
| Clic sur un titre avec flèche sortante | Ramener cette fenêtre au premier plan. Les neuf onglets peuvent rester détachés ensemble. |
| Alt + M dans une fenêtre détachée | Choisir l’écran puis une moitié, un quart, un tiers, deux tiers, le centrage ou le remplissage. Alt + Espace fonctionne aussi quand le navigateur le reçoit. |
| Alt + R | Rattacher la fenêtre courante. Depuis le bureau, les rattacher toutes et réunir les volets. |
| Alt + P → Enregistrer les fenêtres maintenant | Mémoriser la disposition par écran. La fermeture du bureau met cette copie à jour. |
| Alt + P → Oublier et désactiver la reprise | Effacer la disposition des fenêtres sans perdre les trois sauvegardes manuelles. |
| Alt + Z | Annuler la dernière modification du bureau. |
| Affichage → Menu à droite | Passer la navigation à droite ou la remettre à gauche. La largeur reste individuelle et la poignée suit le bord intérieur. |
| Flèches sur un séparateur ou glissement | Régler les proportions horizontales et verticales, la largeur de navigation et la hauteur de l’arborescence. |
| Glisser un groupe de navigation ou cliquer sur son titre | Déplacer ou replier le groupe. |
| Glisser une colonne ou sa poignée | Déplacer ou redimensionner. Le clic droit masque, déplace ou restaure les colonnes de la grille. La première colonne reste visible. |
| Affichage ou Alt + P | Régler les groupes, les colonnes, les panneaux, les actions rapides, la densité, le thème et la hauteur des lignes de 24 à 56 px. |
| Enregistrer 1, 2 ou 3 puis Charger | Retrouver la disposition enregistrée à cet emplacement. Une nouvelle sauvegarde remplace celle de l’emplacement choisi. |

Les raccourcis du navigateur ou du système peuvent être prioritaires. Le clic droit et les menus restent utilisables. Quand l’espace manque, le bureau ne montre temporairement que le volet actif. La disposition est conservée. Le périmètre reste accessible par le bouton d’arborescence en fenêtre étroite.

## Intégration dans un produit

Le [registre de préférences](src/preferences.rs) reçoit uniquement les identifiants connus et autorisés. Appeler Preferences::lire avec ce registre avant de construire les vues. Revalider après chaque changement de rôle. Les onglets fermés restent accessibles depuis le menu des onglets. La sauvegarde limite les tailles et élimine les clés étrangères. Chaque produit doit isoler le stockage par produit et profil. Aucun contenu saisi, filtre métier, nom de poste, lot, ticket ou jeton ne fait partie des préférences.

Le [module interactif](src/atelier/) démontre les gestes sur neuf sections fictives. Les onglets et menus de démonstration servent à manipuler la disposition. Les tableaux proviennent d’un relevé figé. Les boutons métier ne se connectent à aucun service. Utiliser le [guide d’intégration](INTEGRATION.md) et les contrôles d’Espace pour les produits réels. Seul l’hôte peut autoriser une action, ouvrir une vue sensible, gérer une confirmation et révoquer une session.

## Recette reproductible

1. Ouvrir avec un stockage vide à 1 920 × 1 080. Comparer à la référence avant tout mouvement de pointeur. Vérifier la septième ligne active, le lot vide, les trois volets et les deux pieds de page.
2. Enregistrer en 1, glisser Dépôt privé après Requêtes et recharger. Passer en quarts puis activer une autre section. Vérifier que le premier clic ne déclenche aucune action.
3. Déplacer les séparateurs à la souris puis au clavier. Vérifier que la grille n’intercepte pas ces flèches. Déplacer, masquer et élargir une colonne. Rétablir les colonnes. Régler la hauteur à 33 px.
4. Détacher les neuf sections successivement. Vérifier que les neuf titres sont toujours accessibles. Cliquer sur chacun et comparer la fenêtre active à l’identifiant attendu. Vérifier le retour par fermeture, bouton et glissement à l’index choisi. Contrôler que la saisie est toujours présente, sans copie dans les préférences. Vérifier le cas de blocage des fenêtres.
5. Contrôler la navigation repliée à 900 × 615 et 780 × 510, le retour en grand format, le chargement de 1 et la restauration complète. Vérifier les écrans physiques et le lecteur d’écran sur chaque hôte cible.
