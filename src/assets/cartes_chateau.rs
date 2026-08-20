use crate::domains::carte::Carte;

pub fn cartes() -> Result<Vec<Carte>, &'static str> {
    Carte::nouvelles_from_json("src/assets/cartes_chateau/cartes.json")
}
pub mod actions;
