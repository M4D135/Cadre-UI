# Reprendre la nouvelle interface WAPTEXT

Le [Trio](reference/apres-07-trio.png) est le point de comparaison visuelle de WAPTEXT, GLPI Pilot, Relais et des futurs logiciels. Les commandes et les permissions viennent du produit. Le code de rendu et de placement est en Rust. Les gabarits HTML et la feuille de style proviennent du rendu WAPTEXT sur le parc fictif.

## Reproduire le bureau

```sh
cargo test --locked --all-targets
cargo run --locked --example trio > trio.html
```

Ouvrir le fichier dans Chromium, zone de contenu de 1 920 × 1 080 px, zoom 100 %, langue française et thème clair. Le fichier se suffit à lui-même. Il comporte du texte sélectionnable, les icônes SVG, des grilles et des panneaux HTML. L’exemple fige un état de présentation, y compris le survol de la fiche. Il n’exécute aucune commande WAPT. Les chiffres de l’exemple proviennent uniquement des jeux de test. L’hôte fournit les données et le circuit des événements interactifs.

La capture approuvée provient de la console WAPTEXT au commit `67cd90e23247485b0daeb840901e5ce6bbfb5a7c`. Les composants ont été extraits à partir de la révision `a12c360a040b8e2cff26dbc9a9411c5e5530057e`. Pour rejouer le scénario dans WAPTEXT, ouvrir l’inventaire des 2 844 postes fictifs, activer la septième ligne sans la cocher, visiter la fiche, charger les 14 paquets fictifs, passer par le suivi puis revenir à l’inventaire et choisir **Répartir → Trio**. Le relevé date du 1er janvier 2027 à 10 h 17 min 46 s, heure de Paris.

## Intégrer le composant

```toml
[dependencies]
cadre-ui = { path = "../Cadre-UI" }
```

Pour une distribution privée, figer le même commit dans les produits. Une application publique doit rester reconstructible sans identifiants privés. Conserver les licences et les mentions d’origine.

1. Partir de [l’exemple complet](examples/trio.rs). Charger les zones de [la console](examples/trio/) et conserver les classes, les dimensions, les pictogrammes et les rôles d’accessibilité. Séparer le contexte global, les deux rangées de navigation, la barre de commandes, les trois contenus et le pied.
2. Remplacer les contenus fictifs par les vues autorisées du produit. Construire les fragments de structure avec `Fragment::gabarit` à partir de constantes de confiance. Insérer les valeurs variables en ajoutant des `Fragment::texte` aux endroits réservés au texte. Ne jamais injecter de données dans les scripts, URL, styles ou attributs d’événements. Les modèles de démonstration restent hors de la bibliothèque.
3. Construire un `Espace` par session. Donner à chaque section une clé stable indépendante de sa traduction. Déclarer explicitement les sections sensibles par `Section::sensible`. Les exclure des répartitions et projections. Le premier élément de la liste définit la section active. Dans le trio initial, les deux suivants occupent le coin supérieur droit puis le coin inférieur droit.
4. Appeler `Cadre::rendre` avec le titre, l’espace, l’éventuel volet survolé et le rappel de contenu. Le rappel ne lit que l’état déjà disponible. Un nouveau dessin ne lance aucune requête. Passer `None` pour le survol ordinaire. Le paramètre `Some("Accueil")` reproduit le contour de la capture. L’hôte mesure sa zone utile et renseigne les variables de [placement](style/volets.css) si le bandeau change de hauteur.
5. Pour changer la présentation, utiliser les événements typés ci-dessous. Le moteur mémorise les clés et les proportions. L’hôte crée les fenêtres du système, garde l’unique session et gère le focus. Lors d’une révocation, masquer immédiatement les vues, fermer les projections, annuler les lectures périmées, effacer la sélection et reconstruire l’espace avec les droits restants.

| Événement dans la vue | Traitement commun |
| --- | --- |
| Clic sur `data-activer` ou `data-tab-key` | `Geste::Ouvrir` consomme le premier clic et conserve le plan si la vue est déjà visible. |
| Glissement dans la barre | `Geste::Inserer` sous le repère d’insertion. |
| Sortie de la barre ou retour à un emplacement | `Geste::Detacher`, `Geste::Rattacher` avec l’index de destination. |
| Répartir, annuler, tout réunir | `Geste::Repartir`, `Geste::Annuler`, `Geste::Reunir`. |
| Épingler ou fermer | `Geste::Epingler`, `Geste::Fermer`. |
| Ligne, Ctrl ou Commande, Maj | `Tableau::choisir` sur les identifiants stables dans l’ordre visible. |
| Dialogue sensible | `Espace::confirmation(true)` pendant la décision. Le produit vérifie de nouveau la cible, la révision et les droits. |

## Vérifier la fidélité

```sh
(cd reference && shasum -a 256 -c SHA256.txt)
cargo run --locked --example comparer -- reference/apres-07-trio.png essai.png
```

Le comparateur Rust décode les PNG, compare chaque pixel RVBA sans redimensionnement et renvoie le nombre de différences et le rectangle qui les contient. Le code de retour vaut 0 pour une égalité stricte, 1 si un pixel diffère et 2 si une image est illisible ou de taille incompatible. Conserver les mesures même en cas d’écart. Pour comparer une autre application, charger d’abord le jeu commun. Vérifier ensuite séparément les données, parcours, autorisations, fenêtres et états propres au produit.

## Personnalisation

Le [guide du bureau interactif](PERSONNALISATION.md) décrit les gestes, les raccourcis, la construction du fichier hors ligne et le parcours de contrôle. Les structures Preferences, Registre et Colonnes sont réutilisables indépendamment du navigateur. Les exemples regroupent les gabarits de WAPTEXT et les gestionnaires de démonstration. Ne branchez pas ces exemples directement sur un parc réel.

### GLPI Pilot, WAPTEXT et Relais

Pour GLPI Pilot, conserver les qualités visuelles de l’ancienne interface GLPI dans l’organisation du Trio. Comparer les titres, le relief des panneaux, les icônes du produit, les couleurs des états et la lisibilité des actions sur le même ticket fictif. La reprise de l’ancienne interface GLPI concerne GLPI Pilot.

Une fois la nouvelle interface de GLPI Pilot terminée et vérifiée, elle servira de référence visuelle pour les prochaines révisions de WAPTEXT et de Relais. Relever le commit et les captures finales de GLPI Pilot avant de modifier le rendu. Conserver les fonctionnalités WAPT, l’organisation du Trio, les onglets déplaçables, les volets, le détachement, les réglages et les contrôles d’accès. Comparer les écrans sur données fictives à taille et zoom identiques. La capture actuelle du Trio reste le témoin de départ. Chaque produit conserve son identité, ses termes métier, ses données et ses confirmations.
