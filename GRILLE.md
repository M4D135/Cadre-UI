# Une grille, une fiche, un lot

Le [banc Parc](examples/grille.rs) utilise 10 000 postes fictifs. Les exemples [GLPI Pilot](examples/glpi.rs) et [Bibliothèque](examples/bibliotheque.rs) utilisent la même grille avec leurs propres fiches et historiques. Le relevé WAPTEXT garde sa grille d’origine pour comparer les interfaces.

## Lancer le banc

```sh
cargo build --locked --target wasm32-unknown-unknown --features atelier --lib
cargo run --locked --features atelier --example grille -- Parc.html
```

Ouvrir Parc.html hors ligne, ou utiliser le [programme Windows](WINDOWS.md). Les quatre générateurs acceptent un nom de fichier facultatif et la variable `CADRE_UI_WASM` pour désigner le module compilé.

## Brancher les données d’un logiciel

Le produit fournit des colonnes et des lignes. Chaque ligne a une clé technique stable de type `u64` et une cellule par colonne. La première cellule donne le nom court affiché dans le lot. La grille vérifie les dimensions et l’unicité des clés avant de produire le document.

```rust
use cadre_ui::{bureau, grille::{Colonne, Ligne}, Refus, Section};

fn page(lignes: &[Ligne]) -> Result<String, Refus> {
    let sections = [
        Section::new("stock", "Stock", "Magasin"),
        Section::new("detail", "Fiche", "Magasin"),
        Section::new("lot", "Lot", "Préparation"),
    ];
    let colonnes = [
        Colonne::texte("ref", "Référence"),
        Colonne::texte("article", "Article"),
        Colonne::entier("quantite", "Quantité"),
    ];
    let mut vues = [
        bureau::grille("articles", "Articles", &colonnes, lignes)?,
        bureau::fiche_grille("articles"),
        bureau::lot_grille("articles"),
    ].into_iter();
    bureau::document("magasin", "Magasin", &sections, |_| vues.next().unwrap())
}
```

Passer cette page à `bureau::interactif` comme dans [le guide du bureau](BUREAU.md). Les deux fragments de droite sont facultatifs. Utiliser une clé distincte pour chaque grille du document. La clé de grille et les identifiants de colonne acceptent les lettres et chiffres ASCII, le tiret et le soulignement, sur 1 à 80 caractères. Un titre peut être traduit indépendamment de sa clé.

## Contrats de la grille

| Geste | Effet |
| --- | --- |
| Clic simple | Change le courant et met à jour la fiche. |
| Case ou Ctrl + clic | Bascule la coche de cette ligne. Commande + clic est aussi accepté. |
| Maj + clic | Ajoute la plage dans l’ordre filtré et trié si l’ancre est encore visible. |
| Cocher les résultats | Ajoute tous les résultats du filtre, y compris les lignes hors écran. |
| Vider le lot | Efface les coches, y compris celles hors filtre. |
| Recherche, puis Filtres | Combine le texte libre et les critères de colonnes. Effacer retire tous les critères. |
| Clic sur un titre | Trie puis inverse le sens. Le tri est stable. Les entiers signés sont lus comme des nombres, les valeurs absentes ou invalides restent à la fin. |
| Colonnes | Masque ou réordonne les colonnes. La première reste visible. Glisser le bord droit pour modifier la largeur. |
| Flèches, Début, Fin, Page précédente ou suivante | Déplace la ligne courante dans la zone de défilement. Espace bascule la coche, Entrée ouvre la fiche d’une collection en vue étroite. |

## Données actualisées par le produit

Le [modèle Rust](src/grille.rs) fonctionne aussi sans navigateur. Construire `Grille::new(colonnes, lignes)`, puis appeler `maj(nouvelles_lignes)` sur le même objet. Les clés encore présentes gardent la sélection. Les clés supprimées disparaissent du courant, du lot et de l’ancre. Une mise à jour refusée laisse le dernier état valide intact. Le modèle réapplique les filtres et le tri.

`vue()` fournit les identifiants dans l’ordre courant. `fenetre(debut, nombre, marge)` fournit une plage d’indices de cette vue, avec une marge de 20 lignes maximum par bord. L’[affichage WebAssembly](src/atelier/grille.rs) prend une marge de cinq lignes. Les cellules hors champ restent en mémoire. Le nombre de nœuds dépend de la hauteur de la grille. Les préférences du bureau gardent les réglages de colonnes et de densité. Les filtres, les lignes et la sélection restent en mémoire pendant la session.

Les pages exportées représentent une photographie des enregistrements fournis. Le produit doit alimenter le modèle pour suivre une source vivante. Vérifier la révision, les permissions et les lignes hors filtre avant toute opération métier. Les quatre démonstrations n’exécutent aucune opération sur un parc réel.

## Contrôles automatisés

```sh
cargo test --locked --all-features --all-targets
node tests/grille.cjs .
node tests/bureau.cjs .
```

Les scénarios navigateur demandent les quatre fichiers Parc.html, GLPI-Pilot.html, Bibliotheque.html et WAPTEXT.html, le module Node `playwright-core` et la variable `CHROME` pointant sur l’exécutable Chromium. Ils fonctionnent hors ligne.
