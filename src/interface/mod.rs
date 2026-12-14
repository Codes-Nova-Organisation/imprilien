//! Interface : fenêtre Win32 dessinée avec GDI+ (fonctionne sur Windows 7 → 11,
//! y compris en bureau à distance, sans carte graphique ni OpenGL).
//! ÉBAUCHE à remplacer par l'agent « interface » (voir docs/ARCHITECTURE.md).

#![allow(dead_code, unused_variables)]

pub mod demo;

use crate::modele::ServiceParc;
use std::sync::Arc;

/// Ouvre la fenêtre et tourne jusqu'à sa fermeture. Retourne le code de sortie.
pub fn lancer(service: Arc<dyn ServiceParc>) -> i32 {
    0
}

/// Affiche une erreur bloquante en français simple (boîte de message).
pub fn erreur_fatale(texte: &str) {}
