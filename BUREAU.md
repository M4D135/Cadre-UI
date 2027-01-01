# Un bureau commun pour les applications Windows

Le [banc de 10 000 postes](GRILLE.md) complète les trois exemples métier.

Le produit déclare ses sections autorisées et fournit leur contenu. Cadre UI construit la navigation, les menus, les onglets et les volets. Il gère le clavier, les déplacements, les fenêtres du navigateur et les préférences locales. Le produit garde les droits, la session et toutes ses commandes métier.

| Exemple | Colonne gauche | En haut à droite | En bas à droite |
| --- | --- | --- | --- |
| [GLPI Pilot](examples/glpi.rs) | Tickets | Fiche du ticket | Suivi et noms des pièces jointes |
| [Bibliothèque](examples/bibliotheque.rs) | Catalogue | Fiche de l’ouvrage | Prêts |
| [WAPTEXT](examples/atelier.rs) | Postes | Fiche du poste | Dépôt privé |

Les exemples sont autonomes et en lecture seule. GLPI Pilot reprend le parcours de consultation du [bureau GLPI](https://github.com/M4D135/GLPI-Pilot/blob/fdad6c31d87ac7044b2bed2b5bfe4f9b9a50b245/rust/parity/BUREAU.md). Les tickets et leurs pièces sont fictifs. L’exemple WAPTEXT adapte son relevé historique aux commandes communes. Ses neuf sections conservent leurs contenus et leur présentation.

## Essayer les trois produits

Depuis la racine du dépôt, avec Rust, la cible WebAssembly et le répertoire de compilation par défaut, exécuter dans une invite de commandes Windows ou un shell Unix.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --target wasm32-unknown-unknown --features atelier --lib
cargo run --locked --features atelier --example glpi > GLPI-Pilot.html
cargo run --locked --features atelier --example bibliotheque > Bibliotheque.html
cargo run --locked --features atelier --example atelier > WAPTEXT.html
```

Ouvrir les fichiers dans un navigateur de bureau. Dans GLPI Pilot, rechercher « Lille », sélectionner le ticket 2840 et détacher la fiche par le menu de son onglet. Choisir le ticket 2837. La fiche de la fenêtre détachée suit la sélection. **Alt + R** rattache la fenêtre courante. Depuis le bureau, ce raccourci les rappelle toutes. **Répartir → Trio** rétablit trois volets. Dans une fenêtre étroite, la sélection ouvre la fiche et **Retour à la liste** retrouve le filtre.

Un premier clic sur un volet inactif l’active. **Ctrl + K** ramène au filtre dans les deux collections. **Alt + P** ouvre les réglages. Le navigateur peut limiter les nouvelles fenêtres, leur position ou le stockage. Le bureau reste utilisable quand ces fonctions sont indisponibles.

## Intégrer un produit Rust

Déclarer la bibliothèque localement. L’option atelier sert à assembler une page autonome sur la machine de génération.

```toml
[dependencies]
cadre-ui = { path = "../Cadre-UI", features = ["atelier"] }
```

Construire le module depuis le dépôt Cadre UI avec la commande WebAssembly ci-dessus. L’application peut ensuite générer ses propres vues.

```rust
use cadre_ui::{bureau, rendu::Fragment, Section};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sections = [
        Section::new("liste", "Commandes", "Ventes"),
        Section::new("detail", "Détail", "Ventes"),
        Section::new("journal", "Journal", "Suivi"),
    ];
    let page = bureau::document("ventes", "Ventes", &sections, |s| {
        let valeur = match s.id {
            "liste" => "Commandes en attente",
            "detail" => "Sélectionner une commande",
            _ => "Aucun événement",
        };
        Fragment::texte(valeur)
    }).map_err(|_| "Sections invalides")?;
    let module = "../Cadre-UI/target/wasm32-unknown-unknown/debug/cadre_ui.wasm";
    std::fs::write("ventes.html", bureau::interactif(&page, module)?)?;
    Ok(())
}
```

Pour une liste, une fiche et un historique synchronisés, remplacer le rappel de contenu par `bureau::collection` et fournir des `Dossier` comme dans [Bibliothèque](examples/bibliotheque.rs). Les deux exemples utilisent la même [vue](src/bureau/collection.rs) et les mêmes [interactions](src/atelier/grille.rs). Leur code produit ne contient aucun HTML, CSS ou JavaScript.

## Règles d’intégration

- Choisir une clé stable par produit et profil local, sans identité ni secret. Les clés des produits et des vues acceptent 1 à 80 caractères ASCII parmi lettres, chiffres, tiret et soulignement. Les identifiants DOM des vues ont le préfixe `vue-`.
- Fournir uniquement les vues déjà autorisées. Le document autonome inclut **toutes les données fournies**, même celles d’un onglet masqué. Il refuse les vues sensibles avant de demander leur contenu. Réserver les pages exportées à des données publiables dans leur intégralité.
- Employer `Fragment::texte` pour les valeurs variables, `Fragment::gabarit` pour les structures statiques maîtrisées. Réserver `interactif` aux documents et modules de confiance de la même révision. La page embarque le moteur, sans serveur.
- Les préférences sont indexées par `cadre-ui.<clé>.v1`. Elles contiennent l’organisation du bureau. Les filtres et la sélection restent en mémoire et disparaissent au rechargement. Réutiliser la clé historique `trio` uniquement pour WAPTEXT.
- `Espace::appliquer` traite les gestes. `appliquer_avec_ordre` permet de distinguer la priorité des volets de l’ordre des onglets. `Preferences::geste` transmet au même moteur les clés empruntées de la session ordinaire. Le contrôleur conserve le dernier profil pour annuler un changement de présentation.
- Les vues sensibles sont réservées au contrôleur de session du produit. Lorsqu’une telle vue devient active, le modèle rappelle les projections. L’hôte doit fermer les fenêtres correspondantes et contrôler chaque action. Voir aussi les [contrôles Windows](FENETRES.md).

## Vérifier une modification

```sh
cargo test --locked --all-targets --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --features atelier --lib -- -D warnings
cargo check --locked --target x86_64-pc-windows-msvc --all-targets --all-features
node tests/bureau.cjs .
```

Pour le dernier contrôle, régénérer les trois fichiers HTML, rendre le module Node `playwright-core` disponible et définir `CHROME` avec le chemin du navigateur Chromium à tester. Ce contrôle utilise des fichiers locaux en mode hors ligne. Il couvre notamment cinq tailles, trente cycles par produit, le retour de deux fenêtres, la réouverture du Trio et les préférences.

L’[hôte Win32](WINDOWS.md) fournit la consultation hors ligne. Chaque application raccorde ses événements métier, ses droits et la révocation de session. Valider sur Windows les fenêtres réelles, les changements d’écran, la mise à l’échelle et le lecteur d’écran avant généralisation. La [grille](GRILLE.md) virtualise les lignes affichées. Les enregistrements restent en mémoire et la collection prépare aussi toutes les fiches et les historiques. Pour de très grandes sources, paginer en amont.
