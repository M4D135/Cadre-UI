//! Tickets fictifs. Aucun accès à une instance GLPI.
use cadre_ui::{
    bureau::{collection, interactif, Dossier},
    Section,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sections = [
        Section::new("tickets", "Tickets", "Assistance"),
        Section::new("fiche", "Fiche du ticket", "Assistance"),
        Section::new("suivi", "Suivi et pièces", "Assistance"),
    ];
    let tickets = [
        (
            "#2841",
            "Imprimante inaccessible au 2ᵉ étage",
            "En cours",
            "Accueil",
            "Lyon",
            "Haute",
            "La file d’impression reste bloquée pour les trois postes de l’accueil.",
            "Le technicien vérifie le raccordement au réseau.",
            "Un test local a confirmé que l’imprimante fonctionne.",
        ),
        (
            "#2840",
            "Création d’un accès au dossier partagé",
            "En attente",
            "Comptabilité",
            "Lille",
            "Normale",
            "Accès en lecture au dossier des factures pour une nouvelle arrivée.",
            "Validation du responsable demandée.",
            "Le périmètre des dossiers est confirmé.",
        ),
        (
            "#2839",
            "Écran externe non détecté",
            "Nouveau",
            "Études",
            "Lyon",
            "Normale",
            "Le deuxième écran est éteint depuis le changement de station d’accueil.",
            "Affectation à l’équipe de proximité.",
            "Le câble vidéo a été remplacé sans effet.",
        ),
        (
            "#2838",
            "Micro coupé dans la salle Atlas",
            "En cours",
            "Formation",
            "Nantes",
            "Haute",
            "Le micro de table reste muet pendant les visioconférences.",
            "Essai prévu avec un autre boîtier.",
            "Le signal audio est présent sur le portable.",
        ),
        (
            "#2837",
            "Mise à jour du logiciel de dessin",
            "Planifié",
            "Études",
            "Lille",
            "Basse",
            "La nouvelle version du logiciel est demandée sur deux postes.",
            "Intervention prévue après la fermeture.",
            "Les deux postes ont été identifiés.",
        ),
        (
            "#2836",
            "Synchronisation de l’agenda",
            "Résolu",
            "Direction",
            "Nantes",
            "Normale",
            "Les rendez-vous apparaissaient en double sur le téléphone.",
            "La synchronisation est rétablie.",
            "Un seul calendrier est désormais sélectionné.",
        ),
        (
            "#2835",
            "Remplacement du lecteur de badges",
            "En attente",
            "Accueil",
            "Nantes",
            "Normale",
            "Le lecteur de l’entrée secondaire est intermittent.",
            "La pièce est en commande.",
            "Le matériel a été testé sur un second poste.",
        ),
        (
            "#2834",
            "Connexion Wi-Fi instable",
            "En cours",
            "Logistique",
            "Lyon",
            "Haute",
            "Les terminaux perdent leur connexion au quai de livraison.",
            "Une mesure de couverture est lancée.",
            "La zone concernée a été localisée.",
        ),
        (
            "#2833",
            "Clavier de remplacement",
            "Résolu",
            "Formation",
            "Lille",
            "Basse",
            "Plusieurs touches du clavier de prêt sont bloquées.",
            "Le matériel a été remplacé.",
            "Une unité de réserve a été trouvée.",
        ),
        (
            "#2832",
            "Inventaire des postes partagés",
            "Planifié",
            "Logistique",
            "Nantes",
            "Normale",
            "Vérification des postes disponibles dans les ateliers.",
            "Un créneau a été réservé.",
            "La liste des ateliers est validée.",
        ),
    ];
    let champs = tickets.map(|(_, _, _, service, site, priorite, _, _, _)| {
        [("Service", service), ("Site", site), ("Priorité", priorite)]
    });
    let historique = tickets.map(|(_, _, _, _, _, _, _, dernier, precedent)| {
        [
            ("10 h 35", dernier),
            ("09 h 50", precedent),
            ("09 h 12", "Demande enregistrée sur le portail."),
        ]
    });
    let lignes: Vec<_> = tickets
        .iter()
        .enumerate()
        .map(|(i, &(cle, titre, etat, _, _, _, resume, _, _))| Dossier {
            cle,
            titre,
            etat,
            resume,
            pieces: match i {
                0 => &["test-impression.pdf"],
                2 => &["écran-externe.png"],
                _ => &[],
            },
            champs: &champs[i],
            historique: &historique[i],
        })
        .collect();
    let page = collection("glpi-pilot", "GLPI Pilot", &sections, &lignes)
        .map_err(|_| "Configuration GLPI incorrecte")?;
    print!(
        "{}",
        interactif(&page, "target/wasm32-unknown-unknown/debug/cadre_ui.wasm")?
    );
    Ok(())
}
