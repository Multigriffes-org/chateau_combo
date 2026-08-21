use crate::domains::carte::{Carte, Erreur};

pub fn cartes() -> Result<Vec<Carte>, Erreur> {
    Carte::nouvelles_from_json("src/assets/cartes_village/cartes.json")
}
pub mod actions;

#[cfg(test)]
mod tests {
    use crate::assets::cartes_village;

    #[test]
    fn test_cartes_village_chargees() {
        let cartes = cartes_village::cartes().unwrap();
        assert_eq!(cartes.len(), 39);
    }
}
