# Cadre UI

Cadre UI est le socle commun de nos interfaces Windows. La bibliothèque Rust gère les onglets, les volets, le placement, la sélection et les préférences. Chaque application crée ses fenêtres natives et garde la maîtrise de sa session, de ses données, de ses droits et de ses commandes.

La [grille de données](GRILLE.md) relie les colonnes déclarées par le produit à une fiche et à un lot de travail. [Parc](examples/grille.rs) la démontre avec 10 000 postes fictifs. L’[hôte Windows](WINDOWS.md) ouvre le bureau dans une fenêtre Win32 avec WebView2.

**Pour un nouveau produit**, commencer par le [bureau commun](BUREAU.md). Les exemples [GLPI Pilot](examples/glpi.rs) et [Bibliothèque](examples/bibliotheque.rs) fournissent les sections et des données fictives. Cadre UI construit le reste de l’interface et utilise le même moteur de fenêtres que [l’atelier WAPTEXT](examples/atelier.rs).

**Le Trio de WAPTEXT fixe la disposition.** La finition visuelle commune s’inspire de [GLPI Pilot `94cef062`](https://github.com/M4D135/GLPI-Pilot/commit/94cef062a299933fcb60ab0faf2906655c41c044). Chaque application garde ses fonctions et sa terminologie. Voir le [guide d’intégration](INTEGRATION.md#glpi-pilot-waptext-et-relais).

Le [Trio WAPTEXT](reference/apres-07-trio.png) à 1 920 × 1 080 px fixe l’organisation, les interactions et les pictogrammes de fenêtre. La capture ci-dessous présente la finition intégrée avec la même disposition. Voir aussi le [thème sombre](reference/trio-sombre.png), le [Trio à 1 366 px](reference/trio-1366.png) et la [fenêtre à 900 px](reference/trio-900.png).

![Trio WAPTEXT avec inventaire à gauche, fiche du poste en haut à droite et dépôt privé en bas à droite](reference/trio-finitions.png)

La colonne de navigation de 214 px et le bandeau restent communs. Les menus et les onglets occupent deux lignes distinctes. Sous la barre de commandes, la liste prend la moitié gauche sur toute la hauteur. La fiche de la ligne active et le catalogue se partagent la moitié droite à parts égales. Chaque volet a son titre et une commande pour réunir les sections. Les deux lignes d’état restent hors des volets.

Le jeu de référence comprend 2 844 postes fictifs, la ligne active PC-LAB-0007, aucun poste coché et 14 paquets. Une ligne active et un lot coché sont deux états indépendants.

Le [contrat des gestes et des dimensions](STANDARD.md) décrit le standard. Les autres captures illustrent des interactions ou des tailles de fenêtre. La [liste des empreintes](reference/SHA256.txt) permet de contrôler les fichiers.

## Utiliser le modèle

```sh
cargo run --locked --example trio > trio.html
cargo test --locked --all-targets
```

Le [guide d’intégration](INTEGRATION.md) relie les zones de la capture aux [gabarits](examples/trio/), aux [styles de WAPTEXT](style/cadre.css), au [rendu Rust](src/rendu.rs) et au [moteur des gestes](src/lib.rs). L’exemple restitue la présentation avec des données fictives. Les applications raccordent leurs propres gestionnaires et vérifient les droits à chaque action.

## Essayer les onglets et les fenêtres

Fermez la console avec les fenêtres détachées pour retrouver leurs emplacements au lancement suivant. **Alt + P** permet aussi de les enregistrer ou de désactiver la [reprise locale](FENETRES.md#reprendre-les-fenêtres-au-lancement).

Les neuf onglets peuvent rester détachés ensemble. Leur titre dans la barre rappelle la fenêtre correspondante. Dans une fenêtre, ouvrez **Répartir la fenêtre → Choisir l’écran**. **Alt + R** rattache cette fenêtre uniquement. Depuis le bureau, il les rappelle toutes.

Pour intégrer le détachement natif, consulter les [gestes et contrôles Windows](FENETRES.md).

Le [bureau interactif Rust et WebAssembly](PERSONNALISATION.md) reprend le Trio et ses neuf onglets. Glissez un titre de volet, ouvrez **Répartir** ou utilisez **Affichage** pour régler les colonnes, les dimensions, le thème et sauvegarder une disposition. Le clic droit sur un onglet permet de le détacher. La démonstration est autonome et utilise uniquement des données fictives.

## Compilation Windows x64

[GitHub Actions](https://github.com/M4D135/Cadre-UI/actions/workflows/windows.yml) exécute les tests Rust sur Windows Server 2025 à chaque envoi, sur les demandes d’intégration vers `main` et à la demande. Pour un lancement manuel, choisir la branche dans **Run workflow**.

Les fichiers produits correspondent à la révision testée. Les versions avec la fonctionnalité Cargo `hote` construisent les quatre applications MSVC, les ouvrent dans WebView2 et testent la grille et les fenêtres dans Chrome hors ligne. L’archive **Cadre-UI-Windows-x64** contient les démonstrations non signées. Extraire tous les fichiers, puis ouvrir `grille\CadreUI.exe` sur un poste équipé de WebView2. Sur les révisions antérieures à l’hôte, **Cadre-UI-Atelier** contient le bureau HTML autonome. Les archives sont disponibles sept jours après une exécution réussie.
