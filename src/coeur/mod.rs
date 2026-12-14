//! Moteur : découverte, agent, spouleur Windows, sécurité, installation.
//! ÉBAUCHE à remplacer par l'agent « moteur » (voir docs/ARCHITECTURE.md).

#![allow(dead_code, unused_variables)]

use crate::modele::*;
use std::path::{Path, PathBuf};

/// Rôles hors interface (`--service`, `--session`, `--installer`, `--desinstaller`).
pub fn executer_role(args: &[String]) -> i32 {
    2
}

/// Implémentation réelle de `ServiceParc`.
pub struct Parc;

impl Parc {
    pub fn ouvrir() -> Result<Parc, String> {
        Err("Le moteur n'est pas encore écrit.".into())
    }
}

impl ServiceParc for Parc {
    fn abonner(&self, notificateur: Notificateur) {}
    fn accueil(&self) -> Accueil {
        Accueil::CreerParc
    }
    fn instantane(&self) -> Instantane {
        Instantane::default()
    }
    fn creer_parc(&self, nom_parc: &str) -> Result<(), String> {
        Err("non écrit".into())
    }
    fn rejoindre_parc(&self) -> Result<(), String> {
        Err("non écrit".into())
    }
    fn quitter_parc(&self) -> Result<(), String> {
        Err("non écrit".into())
    }
    fn rechercher(&self) {}
    fn relier(&self, postes: &[IdPoste], imprimante: &IdImprimante) {}
    fn delier(&self, poste: &IdPoste, imprimante: &IdImprimante) {}
    fn definir_par_defaut(&self, poste: &IdPoste, imprimante: &IdImprimante) {}
    fn ajouter_imprimante(&self, adresse: &str) {}
    fn renommer_imprimante(&self, imprimante: &IdImprimante, nom: &str) {}
    fn renommer_poste(&self, poste: &IdPoste, alias: Option<&str>) {}
    fn creer_kit(&self, dossier: &Path) -> Result<PathBuf, String> {
        Err("non écrit".into())
    }
}
