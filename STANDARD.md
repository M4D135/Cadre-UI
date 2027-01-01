# Contrat d’interface

## Disposition et finition du Trio

Décision du 1er janvier 2027. [GLPI Pilot `94cef062`](https://github.com/M4D135/GLPI-Pilot/commit/94cef062a299933fcb60ab0faf2906655c41c044) donne le traitement des surfaces, des titres, des actions et des grilles. Le [Trio clair](reference/trio-finitions.png) et le [Trio sombre](reference/trio-sombre.png) montrent son application aux mêmes postes fictifs. L’original ci-dessous fixe les dimensions. Les gestes et les tracés de fenêtres restent communs.

### Repères pour intégrer un produit

- Garder le bandeau commun et l’identité du produit. Le filet sous le bandeau passe du bleu à l’indigo puis au turquoise. Un état de connexion ou une opération dangereuse conserve sa couleur fonctionnelle.
- Dans la navigation, colorer le fond de chaque pictogramme selon son espace. Renforcer le pictogramme actif par un fond bleu et indigo et un filet latéral. Une icône seule garde un nom accessible.
- Utiliser la couleur de la section sur son icône de volet même après permutation. Le tableau principal est bleu, la fiche violette et le tableau complémentaire vert. Le cadre actif reste visible au clavier. Une ligne courante et les cases cochées sont indépendantes.
- Distinguer une action principale par un fond bleu et indigo et garder les actions secondaires sur fond neutre. Réserver les effets de relief aux cartes, aux actions principales et à la sélection. Vérifier les thèmes clair, sombre, à contraste renforcé et les couleurs système imposées.
- Sur [petit écran](reference/trio-900.png), compacter les commandes en fonction de la largeur du volet. Le tableau reste consultable et les commandes gardent leur accès au clavier. Tout réglage local doit pouvoir revenir à l’organisation de référence.

[apres-07-trio.png](reference/apres-07-trio.png) · 1 920 × 1 080 px · taille réelle à 100 % · thème clair. Empreinte SHA-256 `d9149557063416e3145eecff9b96d1952d40011c28a05a974cd334c2c37fea21`. Cette décision de David du 1er janvier 2027 remplace la vue simple à 65 lignes cochées. Celle-ci reste un cas de test de sélection.

| Position | WAPTEXT | GLPI Pilot | Relais |
| --- | --- | --- | --- |
| À gauche, pleine hauteur | Inventaire | Liste des tickets | Conversations |
| En haut à droite | Fiche du poste actif | Fiche du ticket actif | Conversation active |
| En bas à droite | Dépôt privé | Suivi et pièces du ticket | Sources et actions préparées |

À la taille de référence, la zone de travail commence vers x = 219, y = 166. La séparation verticale est à x = 1 067 et la séparation de la colonne droite vers y = 584. Le pied commence à y = 1 008. Conserver les proportions dans l’espace disponible après retrait de la navigation et des barres communes. Garder les menus au-dessus des onglets. Seuls les contenus changent entre produits. La vue Trio est une disposition du même bureau. Elle ne crée aucune seconde session.

## Une console, un état

L’utilisateur arrive dans sa vue métier. La console reste reconnaissable d’une application à l’autre. On ne change pas de mode pour retrouver une fonction. Les étiquettes viennent du produit et les commandes de son registre autorisé.

| Zone | Contenu attendu | Exemple de transposition |
| --- | --- | --- |
| Bandeau haut | Produit, recherche Ctrl + K, contexte, sélection ou lot, connexion, lecture seule et profil | Ticket, conversation ou poste actif |
| Menus et onglets | Menus métier, affichage, outils, aide, disposition et ouverture par + | Inventaire, tickets, sources, dossier, journal |
| Colonne gauche | Périmètre hiérarchique, compteurs, groupes repliables | Sites, entités, connecteurs |
| Centre | Recherche locale, filtres cumulables, tri, grille dense, menu contextuel | Postes, actifs, conversations |
| Droite | Aperçu redimensionnable, détails et actions sur la cible vérifiée | Fiche du ticket, du poste ou de la source |
| Pied | Contexte, fraîcheur, compteurs, activité, masquage | Sélection hors filtre et état des opérations |

La colonne gauche mesure 214 points au départ. En fenêtre étroite, replier le périmètre et garder son bouton accessible. Éviter les retours à la ligne lors d’une sélection. Les lignes de données font environ 30 points. Maintenir les titres et identifiants visibles. Un changement de largeur ne doit jamais provoquer de clic sur la ligne voisine.

## Couleurs

Les thèmes de la référence utilisent les rôles suivants. Préserver le contraste du focus et accompagner chaque état d’un texte.

| Rôle | Clair | Sombre |
| --- | --- | --- |
| Fond | `#F5F7FB` | `#0D1626` |
| Panneau | `#FFFFFF` | `#162338` |
| Fond secondaire | `#F0F5FC` | `#111D31` |
| Séparateur | `#DCE4EF` | `#30435E` |
| Sélection | `#E6EFFF` | `#233D63` |
| Texte | `#17263D` | `#EDF3FF` |
| Texte secondaire | `#50647D` | `#B1C2DD` |
| Accent | `#125CE0` | `#8EBEFF` |
| Succès | `#007760` | `#57DFBC` |

## Gestes communs visés

- Les flèches, Début et Fin parcourent les onglets. Alt les déplace. Le menu contextuel permet d’épingler, de détacher et de fermer.
- Déplacer un titre dans la barre montre le point d’insertion. Vers un bord, montrer le futur emplacement. Hors du cadre, proposer une fenêtre indépendante. Échap annule. Le titre détaché revient dans la barre à l’emplacement visé ou par **Rattacher**. Fermer une fenêtre détachée réunit son contenu.
- Laisser détacher tous les onglets autorisés, y compris le dernier. Maintenir chaque titre dans la barre à son rang, avec la flèche sortante. Un clic sur le titre doit restaurer la fenêtre réduite et rappeler précisément le cadre associé, même lors d’un deuxième clic. Aucun doublon. Vérifier la fenêtre réellement active après le geste.
- Alt + Maj + D détache. Alt + R depuis un cadre rattache ce seul cadre. Depuis le bureau, Alt + R rappelle tout. Proposer le choix d’écran pour chaque fenêtre, signaler le moniteur actuel et vérifier la destination au moment du déplacement. Alt + Espace ouvre le menu système Windows. Dans le navigateur, conserver Alt + M pour les systèmes qui interceptent Alt + Espace.
- **Répartir** ou Alt + M propose quatre moitiés, la pleine surface, deux tiers, un trio et quatre quarts. Alt + Z annule le placement. Alt + R réunit. L’unique premier clic sur un volet inactif l’active sans exécuter d’action métier.
- Ctrl ou Commande ajoute ou retire une ligne. Maj sélectionne la plage dans l’ordre visible. Conserver les clés stables, annoncer la sélection masquée et bloquer les opérations ambiguës. Double clic pour la fiche, clic droit pour les commandes, Échap pour fermer.
- Les fenêtres partagent la session, la révision, les filtres et les brouillons. La disposition ne transmet aucune requête métier. Une confirmation reste unique. Les sections sensibles restent seules et les droits sont relus à chaque appel. Fermer les projections dès le masquage ou la révocation. Aucune saisie, identité ou donnée métier dans les traces techniques.
- Les clics, les commandes du terminal et les appels typés utilisent les mêmes gestionnaires Rust, contrôles et reçus du produit. Le composant visuel ne donne aucun droit.

## Contrôle de conformité

Tester 0, 1, 100, 2 844 et 10 000 lignes fictives, tri, recherche, dernière ligne, sélection partielle, état vide, erreur, réponse tardive, déconnexion, donnée périmée, profil restreint, masquage et confirmation ouverte. Répéter 30 cycles de répartition et de fusion. Vérifier la révision, les clés de sélection et les appels à chaque cycle. Contrôler les fenêtres sur deux écrans physiques, avec le clavier seul et un lecteur d’écran.

Comparer les vues en clair et sombre à 1 920 × 1 080, 1 366 × 768, 1 280 × 1 024, 900 × 615 et 780 × 510 avec échelles 100, 125 et 150 %. Pour une comparaison pixel par pixel, figer aussi les données, l’heure, les polices et le moteur de rendu. Distinguer les contrôles du modèle, l’image du composant et les essais sur système réel. Ne pas compter une interaction non testée comme une réussite.

La [recette des interactions](PERSONNALISATION.md) précise les priorités clavier, le glissement dès 7 px, les réglages indépendants, les sauvegardes locales et le retour au Trio. À l’ouverture d’un profil vierge, conserver les dimensions de référence. Les préférences n’accordent aucun droit.

## Pictogrammes de fenêtre

Les équipes peuvent reprendre les tracés de la [console publique WAPTEXT](https://github.com/M4D135/WAPTEXT/blob/a12c360a040b8e2cff26dbc9a9411c5e5530057e/Rust/interface/index.html) et les dimensions de [nav.css](https://github.com/M4D135/WAPTEXT/blob/a12c360a040b8e2cff26dbc9a9411c5e5530057e/Rust/interface/nav.css). Le repère SVG mesure 24 × 24. Le trait suit la couleur du texte sur 1,75 unité avec extrémités et jonctions arrondies, sans remplissage. Les pictogrammes sont décoratifs et la commande porte le nom accessible.

| Geste | Icône | Taille affichée |
| --- | --- | --- |
| Détacher | Flèche sortant du coin supérieur droit, external | 15 × 15 px |
| Réunir les sections | Deux rectangles décalés, copy | 15 × 15 px dans un bouton de 26 × 26 px |
| Répartir | Cadre séparé verticalement, sidebar | 15 × 15 px |
| Épingler ou ouvrir les options | Étoile ou chevron dans la barre | 12 × 12 px |

Le [module Rust des icônes](src/icones.rs) expose ces tracés. Garder l’écran pour les sections qui représentent un poste.

### Reprise du bureau

Fermer la console principale avec des onglets détachés doit conserver leur position par écran. Respecter les dimensions normales et l’état agrandi. Au retour, adapter à la zone utile, y compris si un écran a été retiré ou redimensionné. La fermeture individuelle rattache l’onglet. Proposer dans Alt + P un enregistrement immédiat et une commande pour oublier et désactiver la reprise. Voir le [contrat des fenêtres](FENETRES.md#reprendre-les-fenêtres-au-lancement).
