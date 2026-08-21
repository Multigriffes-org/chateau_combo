use crate::domains::carte::{Carte, Erreur};

pub fn cartes() -> Result<Vec<Carte>, Erreur> {
    Carte::nouvelles_from_json("src/assets/cartes_chateau/cartes.json")
}
pub mod actions;

#[cfg(test)]
mod tests {
    use crate::assets::cartes_chateau;

    #[test]
    fn test_cartes_chateau_chargees() {
        let cartes = cartes_chateau::cartes().unwrap();
        assert_eq!(cartes.len(), 39);
    }
}
