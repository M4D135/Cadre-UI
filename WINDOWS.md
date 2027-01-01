# Ouvrir Cadre UI dans une application Windows

La fonctionnalité Cargo `hote` fournit une fenêtre Win32 et un contrôle WebView2 par vue détachée. Le code de l’hôte est dans [src/hote.rs](src/hote.rs). L’application utilise le même bureau Rust et WebAssembly qu’en mode autonome. Elle garde sa session, ses autorisations et ses opérations métier.

## Tester un paquet déjà construit

Décompresser l’archive sur un poste Windows x64 disposant du [runtime Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Les exécutables MSVC de GitHub Actions nécessitent également le [redistribuable Visual C++ x64](https://learn.microsoft.com/fr-fr/cpp/windows/latest-supported-vc-redist?view=msvc-170). Ouvrir `CadreUI.exe` dans le dossier du produit. Garder `bureau.html` et, pour la compilation GNU, `WebView2Loader.dll` à côté du programme. Chaque exécutable de démonstration vérifie l’empreinte de sa propre page. Une page modifiée ou échangée entre deux applications exige une nouvelle compilation. Ce contrôle de cohérence ne remplace pas la signature du logiciel.

L’option `--controle` ouvre la fenêtre, vérifie dans WebView2 la présence d’un onglet, du volet actif et de son contenu après démarrage, puis ferme l’application. Le code de sortie est 0 en cas de succès, 1 si l’application détecte une erreur. Tester séparément les interactions et les écrans physiques.

```powershell
$essai = Start-Process -FilePath .\CadreUI.exe -ArgumentList '--controle' -Wait -PassThru
$essai.ExitCode
```

## Construire avec MSVC sur Windows

Utiliser Rust stable x64 MSVC avec les outils de compilation Visual C++, le SDK Windows et le répertoire Cargo par défaut. Depuis la racine du dépôt, lancer les commandes suivantes.

```powershell
rustup target add wasm32-unknown-unknown
.\windows\Construire.ps1 -Exemple grille -Verifier
.\windows\Construire.ps1 -Exemple glpi -Verifier
```

Les autres choix sont `bibliotheque` et `atelier`. Les fichiers se trouvent dans `target/portable/<exemple>`. La version MSVC de la liaison WebView2 utilise le chargeur statique. Le runtime de WebView2 reste requis.

## Compilation et tests sur GitHub

La [CI Windows x64](https://github.com/M4D135/Cadre-UI/actions/workflows/windows.yml) s’exécute après un envoi sur une branche, lors des demandes d’intégration vers `main` et sur déclenchement manuel. Elle utilise une machine Windows Server 2025 de GitHub, avec les droits de lecture du dépôt.

1. Exécuter les tests Rust avec toutes les fonctionnalités et les versions du fichier `Cargo.lock`.
2. Produire le moteur WebAssembly et les quatre exécutables x64 MSVC depuis [Construire.ps1](windows/Construire.ps1).
3. Lancer chaque application en mode `--controle` dans WebView2. Vérifier également que l’exécutable du parc refuse la page de GLPI Pilot.
4. Exécuter dans Chrome hors ligne les [scénarios de la grille](tests/grille.cjs) et les [scénarios du bureau](tests/bureau.cjs) sur les pages des paquets.

Après réussite, télécharger l’archive **Cadre-UI-Windows-x64** en bas de l’exécution. Elle est conservée sept jours. Ce sont des démonstrations non signées. Extraire tous les fichiers, puis ouvrir `grille\CadreUI.exe` ou `glpi\CadreUI.exe`. Le moteur WebView2 doit être installé.

Les tests Chrome exercent les interactions. Le contrôle dans l’hôte Win32 couvre le chargement du bureau. Les essais sur plusieurs écrans physiques restent à effectuer sur le poste cible.

## Depuis une autre application Rust

```toml
[dependencies]
cadre-ui = { path = "../Cadre-UI", features = ["hote"] }
```

```rust
#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = include_str!("../bureau.html").to_owned();
    cadre_ui::hote::ouvrir("ventes", "Ventes", html)?;
    Ok(())
}
```

Générer le fichier à la construction du produit avec le [bureau commun](BUREAU.md), ou fournir en mémoire un document de confiance. La clé de profil est stable, distincte par produit et profil, sans nom personnel. L’appel bloque le thread principal jusqu’à la fermeture du bureau. Utiliser un thread STA et laisser la boucle de messages à l’hôte. Le mode de test utilise `cadre_ui::hote::verifier`.

## Périmètre du composant

- Le [chargement local](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/working-with-local-content) repose sur `WebResourceRequested`. L’hôte répond en mémoire à l’URL interne du bureau, sans port ni service HTTP. Il refuse les autres ressources interceptées. Les objets hôtes, le canal de commandes WebView, les téléchargements et les permissions sont désactivés.
- Les fenêtres demandées par l’utilisateur s’ouvrent dans le [même environnement WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2newwindowrequestedeventargs). Les données restent dans le document principal. La croix d’une fenêtre secondaire demande le rattachement au bureau. La fermeture de la fenêtre principale ferme ses fenêtres associées.
- La fenêtre suit les changements de taille, de position, de focus et de DPI. Les préférences du navigateur sont stockées dans le profil du produit sous `%LOCALAPPDATA%/CadreUI`.
- Les démonstrations sont locales et en lecture seule. La page embarque les données. Ne pas y intégrer de contenu confidentiel ni de jeton. L’hôte ne fournit aucun connecteur GLPI ou WAPT.

## Recette sur le poste cible

1. Vérifier le lancement et l’arrêt puis exécuter `--controle`. Confirmer le changement de thème après redémarrage.
2. Détacher une fiche par son menu. Filtrer la liste et changer de ligne deux fois. Fermer la fiche avec la croix, puis contrôler la saisie et son focus dans la fenêtre principale.
3. Détacher deux sections. Vérifier Alt + R depuis chaque fenêtre, puis rétablir le Trio. Contrôler que chaque titre figure une seule fois.
4. Traverser deux écrans à 100 %, 125 % et 150 %. Vérifier les séparateurs, la taille du texte et le retour depuis une fenêtre réduite. Refaire le parcours au clavier et avec le Narrateur Windows.
