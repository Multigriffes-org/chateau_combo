use crate::domains::carte::{Carte, Erreur};

pub fn cartes() -> Result<Vec<Carte>, Erreur> {
    Carte::nouvelles_from_json("src/assets/cartes_village/cartes.json")
}
pub mod actions;
