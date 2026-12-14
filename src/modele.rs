//! Contrat entre le moteur (`coeur`) et l'interface (`interface`).
//!
//! L'interface ne connaît QUE ce fichier : elle affiche un `Instantane` et appelle les
//! méthodes de `ServiceParc`. Tout le technique (réseau, spouleur Windows, pilotes,
//! partages, droits) reste dans `coeur`. Les textes destinés à l'utilisateur
//! (`Message::texte`, `EtatLien::Echec`, etc.) sont déjà rédigés en français simple
//! par le moteur : l'interface les affiche tels quels.
//!
//! Règle : les méthodes de `ServiceParc` rendent la main tout de suite (le travail part
//! dans un fil du moteur), SAUF `creer_parc` et `rejoindre_parc`, qui bloquent quelques
//! secondes (élévation UAC puis installation) : l'interface les appelle depuis un fil.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Identifiant stable d'un poste (GUID machine Windows, `MachineGuid`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdPoste(pub String);

/// Identifiant stable d'une imprimante dans le parc (calculé par le moteur :
/// `ip:192.168.1.20` pour une imprimante réseau, `poste:<IdPoste>:<nom Windows>` pour
/// une imprimante branchée sur un poste).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdImprimante(pub String);

/// Ce que l'application doit montrer au lancement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Accueil {
    /// Aucun parc sur ce poste et aucun kit à côté de l'exécutable :
    /// « Créer le parc d'imprimantes de votre entreprise ».
    CreerParc,
    /// Un kit (clé du parc) est posé à côté de l'exécutable et ce poste n'est pas
    /// encore relié : « Relier ce poste au parc « nom_parc » ».
    RejoindreParc { nom_parc: String },
    /// Ce poste est un simple poste relié : écran « C'est fait, ce poste est relié »,
    /// avec un lien discret « Ouvrir la gestion du parc ».
    PosteRelie { nom_parc: String },
    /// Ce poste gère le parc : écran principal (postes ↔ imprimantes).
    Console { nom_parc: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtatPoste {
    /// L'agent répond.
    EnLigne,
    /// Connu mais ne répond plus (éteint, hors réseau).
    HorsLigne,
    /// Première recherche pas encore terminée.
    Inconnu,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poste {
    pub id: IdPoste,
    /// Nom de l'ordinateur (ex. « COMPTA-2 »).
    pub nom: String,
    /// Nom choisi par l'utilisateur (ex. « Bureau de Samia »), prioritaire à l'affichage.
    pub alias: Option<String>,
    /// Version lisible : « Windows 7 », « Windows 10 », « Windows 11 ».
    pub systeme: String,
    /// Adresse IPv4 lisible, pour l'info-bulle seulement.
    pub adresse: String,
    pub etat: EtatPoste,
    /// Vrai pour l'ordinateur sur lequel tourne cette interface.
    pub est_ce_poste: bool,
}

impl Poste {
    pub fn nom_affiche(&self) -> &str {
        self.alias.as_deref().unwrap_or(&self.nom)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenreImprimante {
    /// Imprimante réseau (câble ou Wi-Fi) trouvée sur le réseau.
    Reseau { adresse: String },
    /// Imprimante branchée (USB) sur un poste du parc.
    BrancheeSurPoste { poste: IdPoste },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EtatImprimante {
    Prete,
    Occupee,
    HorsLigne,
    /// Texte court et simple : « Plus de papier », « Bourrage », « Couvercle ouvert »…
    Probleme(String),
    Inconnu,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imprimante {
    pub id: IdImprimante,
    /// Nom affiché (modifiable par l'utilisateur via `renommer_imprimante`).
    pub nom: String,
    /// Modèle lu sur l'appareil, ex. « HP LaserJet Pro M404 » (peut être vide).
    pub modele: String,
    pub genre: GenreImprimante,
    pub etat: EtatImprimante,
    /// Couleur ou noir et blanc, si connu.
    pub couleur: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrigineLien {
    /// L'imprimante est physiquement branchée sur ce poste : lien permanent, non supprimable.
    Branchee,
    /// Déjà installée sur le poste avant ImpriLien (trouvée lors de la recherche).
    Existante,
    /// Créée par ImpriLien.
    Creee,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EtatLien {
    /// Installation ou retrait en cours sur le poste.
    EnCours,
    /// Prêt : le poste peut imprimer.
    Fait,
    /// Le poste est éteint : sera appliqué à son prochain démarrage.
    EnAttente,
    /// Échec, avec une phrase simple qui dit quoi faire.
    Echec(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lien {
    pub poste: IdPoste,
    pub imprimante: IdImprimante,
    pub par_defaut: bool,
    pub origine: OrigineLien,
    pub etat: EtatLien,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Niveau {
    Info,
    Succes,
    Avertissement,
    Erreur,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub quand: SystemTime,
    pub niveau: Niveau,
    /// Phrase complète en français simple, ex.
    /// « L'imprimante « Accueil » est prête sur le poste COMPTA-2. »
    pub texte: String,
}

/// Photographie de l'état du parc, prise par l'interface à chaque notification.
#[derive(Clone, Debug, Default)]
pub struct Instantane {
    pub nom_parc: String,
    pub postes: Vec<Poste>,
    pub imprimantes: Vec<Imprimante>,
    pub liens: Vec<Lien>,
    /// Une recherche (postes + imprimantes) est en cours.
    pub recherche_en_cours: bool,
    /// Messages récents, du plus ancien au plus récent (au plus 200).
    pub messages: Vec<Message>,
}

/// Fonction appelée par le moteur, depuis n'importe quel fil, quand l'instantané a
/// changé. L'interface y poste un message à sa fenêtre puis relit `instantane()`.
pub type Notificateur = Box<dyn Fn() + Send + Sync + 'static>;

/// Ce que l'interface peut demander. Implémenté par `coeur::Parc` (réel) et par
/// `interface::demo::Demo` (données fictives, lancé avec `--demo`).
pub trait ServiceParc: Send + Sync {
    /// Enregistre la fonction de notification (appelée une fois au démarrage de l'interface).
    fn abonner(&self, notificateur: Notificateur);

    /// Écran à afficher au lancement.
    fn accueil(&self) -> Accueil;

    /// État courant (copie).
    fn instantane(&self) -> Instantane;

    /// BLOQUANT. Crée le parc sur ce poste (demande l'autorisation administrateur,
    /// installe l'agent, génère la clé). `nom_parc` = nom de l'entreprise.
    fn creer_parc(&self, nom_parc: &str) -> Result<(), String>;

    /// BLOQUANT. Relie ce poste au parc du kit posé à côté de l'exécutable.
    fn rejoindre_parc(&self) -> Result<(), String>;

    /// Retire ce poste du parc (désinstalle l'agent ; les imprimantes restent installées).
    fn quitter_parc(&self) -> Result<(), String>;

    /// Lance une recherche des postes et des imprimantes (sans effet si déjà en cours).
    fn rechercher(&self);

    /// Relie un ou plusieurs postes à une imprimante.
    fn relier(&self, postes: &[IdPoste], imprimante: &IdImprimante);

    /// Retire l'imprimante du poste (impossible pour un lien `Branchee`).
    fn delier(&self, poste: &IdPoste, imprimante: &IdImprimante);

    /// Fait de cette imprimante celle utilisée par défaut sur ce poste.
    fn definir_par_defaut(&self, poste: &IdPoste, imprimante: &IdImprimante);

    /// Ajoute une imprimante réseau par son adresse (ex. « 192.168.1.20 ») quand la
    /// recherche ne l'a pas trouvée.
    fn ajouter_imprimante(&self, adresse: &str);

    fn renommer_imprimante(&self, imprimante: &IdImprimante, nom: &str);

    /// `None` remet le nom de l'ordinateur.
    fn renommer_poste(&self, poste: &IdPoste, alias: Option<&str>);

    /// Prépare dans `dossier` (clé USB ou dossier partagé) un sous-dossier
    /// « ImpriLien - Ajouter un poste » contenant l'exécutable et la clé du parc.
    /// Retourne le chemin du sous-dossier créé.
    fn creer_kit(&self, dossier: &Path) -> Result<PathBuf, String>;
}
