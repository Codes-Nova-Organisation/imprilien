//! Service fictif pour `--demo` : données inventées, délais simulés.
//! ÉBAUCHE à remplacer par l'agent « interface ».

#![allow(dead_code, unused_variables)]

use crate::modele::*;
use std::path::{Path, PathBuf};

pub struct Demo;

impl Demo {
    pub fn nouveau() -> Demo {
        Demo
    }
}

impl ServiceParc for Demo {
    fn abonner(&self, notificateur: Notificateur) {}
    fn accueil(&self) -> Accueil {
        Accueil::Console { nom_parc: "Démo".into() }
    }
    fn instantane(&self) -> Instantane {
        Instantane::default()
    }
    fn creer_parc(&self, nom_parc: &str) -> Result<(), String> {
        Ok(())
    }
    fn rejoindre_parc(&self) -> Result<(), String> {
        Ok(())
    }
    fn quitter_parc(&self) -> Result<(), String> {
        Ok(())
    }
    fn rechercher(&self) {}
    fn relier(&self, postes: &[IdPoste], imprimante: &IdImprimante) {}
    fn delier(&self, poste: &IdPoste, imprimante: &IdImprimante) {}
    fn definir_par_defaut(&self, poste: &IdPoste, imprimante: &IdImprimante) {}
    fn ajouter_imprimante(&self, adresse: &str) {}
    fn renommer_imprimante(&self, imprimante: &IdImprimante, nom: &str) {}
    fn renommer_poste(&self, poste: &IdPoste, alias: Option<&str>) {}
    fn creer_kit(&self, dossier: &Path) -> Result<PathBuf, String> {
        Ok(dossier.to_path_buf())
    }
}
