//! ImpriLien : relier les postes aux imprimantes, sans rien de technique à l'écran.
//!
//! Un seul exécutable, plusieurs rôles selon l'argument :
//! - aucun        : l'application (accueil, puis gestion du parc) ;
//! - `--demo`     : l'application avec des données fictives (démonstration, captures) ;
//! - `--service`  : l'agent, lancé par Windows comme service (compte SYSTEM) ;
//! - `--session`  : l'assistant de session, lancé à l'ouverture de session de chaque
//!                  utilisateur (connexions aux imprimantes partagées, imprimante par défaut) ;
//! - `--installer …` / `--desinstaller` : relancés par le moteur avec élévation (UAC).

#![windows_subsystem = "windows"]

mod coeur;
mod interface;
mod modele;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("--demo") => interface::lancer(std::sync::Arc::new(interface::demo::Demo::nouveau())),
        Some(_) => coeur::executer_role(&args),
        None => match coeur::Parc::ouvrir() {
            Ok(parc) => interface::lancer(std::sync::Arc::new(parc)),
            Err(texte) => {
                interface::erreur_fatale(&texte);
                1
            }
        },
    };
    std::process::exit(code);
}
