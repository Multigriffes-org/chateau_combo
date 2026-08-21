use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug)]
pub enum Erreur {
    SerdeParsError,
    UnreadableFile,
}

#[derive(PartialEq, Clone, Debug, Deserialize, Serialize)]
pub enum Origine {
    Chateau,
    Village,
}

#[derive(PartialEq, Clone, Debug, Copy, Deserialize, Serialize)]
pub enum Blason {
    Vide,
    Noble,
    Religieux,
    Erudit,
    Militaire,
    Artisan,
    Paysan,
}

//impl u8 {
//    fn default_bourse() -> u8 {
//        2
//    }
//}

#[derive(Clone, PartialEq, Deserialize, Serialize, Debug)]
pub struct Bourse {
    #[serde(default)]
    stock: u8,
    max: u8,
    #[serde(default = "Bourse::default_gain_par_or")]
    gain_par_or: u8,
}

impl Bourse {
    fn default_gain_par_or() -> u8 {
        2
    }
    pub fn nouvelle(max: u8) -> Bourse {
        Bourse {
            stock: 0,
            max,
            gain_par_or: 2,
        }
    }
    pub fn ajouter(&mut self, nbr: u8) {
        if self.stock + nbr > self.max {
            self.stock = self.max;
        } else {
            self.stock += nbr;
        }
    }
    pub fn argent_manquant(&self) -> u8 {
        self.max - self.stock
    }
    pub fn gain_par_or(&self) -> u8 {
        self.gain_par_or
    }
}

#[derive(Clone, PartialEq, Deserialize, Serialize, Debug)]
pub struct Carte {
    nom: String,
    origine: Origine,
    prix: u8,
    blason1: Blason,
    blason2: Blason,
    deplace_messager: bool,
    #[serde(default)]
    bourse: Option<Bourse>,
}

impl Carte {
    pub fn nouvelles_from_json(path: &str) -> Result<Vec<Carte>, Erreur> {
        if let Ok(contenu) = fs::read_to_string(path) {
            match serde_json::from_str(contenu.as_str()) {
                Ok(list) => Ok(list),
                Err(erreur) => {
                    eprintln!("{:?}", erreur);
                    Err(Erreur::SerdeParsError)
                }
            }
        } else {
            Err(Erreur::UnreadableFile)
        }
    }
    pub fn nouvelle(
        nom: &str,
        origine: Origine,
        prix: u8,
        blason1: Blason,
        blason2: Blason,
        deplace_messager: bool,
    ) -> Carte {
        Carte {
            nom: nom.to_string(),
            origine,
            prix,
            blason1,
            blason2,
            deplace_messager,
            bourse: None,
        }
    }
    pub fn nouvelle_avec_bourse(
        nom: &str,
        origine: Origine,
        prix: u8,
        blason1: Blason,
        blason2: Blason,
        deplace_messager: bool,
        bourse_max: u8,
    ) -> Carte {
        Carte {
            nom: nom.to_string(),
            origine,
            prix,
            blason1,
            blason2,
            deplace_messager,
            bourse: Some(Bourse::nouvelle(bourse_max)),
        }
    }
    pub fn print(&self) {
        println!(
            "Nom: {}, Coût: {}, Origine: {:?}, Blason 1: {:?}, Blason 2: {:?}, Deplace le messager: {}",
            self.nom, self.prix, self.origine, self.blason1, self.blason2, self.deplace_messager
        )
    }
    pub fn prix(&self) -> u8 {
        self.prix
    }
    pub fn origine(&self) -> Origine {
        self.origine.clone()
    }
    pub fn est_bourse_mut(&mut self) -> &mut Option<Bourse> {
        &mut self.bourse
    }
    pub fn est_bourse(&self) -> &Option<Bourse> {
        &self.bourse
    }
    pub fn nbr_blason(&self) -> u8 {
        if self.blason2 == Blason::Vide { 1 } else { 2 }
    }
    pub fn nbr_blason_type(&self, blason: Blason) -> u8 {
        let mut nbr = 0;
        if self.blason1 == blason {
            nbr += 1
        }
        if self.blason2 == blason {
            nbr += 1
        }
        nbr
    }
}

#[derive(PartialEq)]
pub enum EmplacementCarte {
    Vide,
    VillageRetourne,
    ChateauRetourne,
    Occupe(Carte),
}

#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use crate::domains::carte::{Blason, Carte, Origine};
    #[allow(unused_imports)]
    use std::fs;

    #[test]
    fn test_json() {
        let exemple_vec = Vec::from([Carte::nouvelle_avec_bourse(
            "Test",
            Origine::Chateau,
            6,
            Blason::Artisan,
            Blason::Religieux,
            true,
            8,
        )]);
        let _ = fs::write(
            "output/json/serialized_example.json",
            serde_json::to_string_pretty(&exemple_vec).unwrap(),
        );
        let deserialized_village =
            Carte::nouvelles_from_json("src/assets/cartes_village/cartes.json").unwrap();
        let deserialized_chateau =
            Carte::nouvelles_from_json("src/assets/cartes_chateau/cartes.json").unwrap();
        assert_eq!(39, deserialized_village.len());
        assert_eq!(39, deserialized_chateau.len());

        let _ = fs::write(
            "output/json/serialized_village.json",
            serde_json::to_string_pretty(&deserialized_village).unwrap(),
        );
        let _ = fs::write(
            "output/json/serialized_chateau.json",
            serde_json::to_string_pretty(&deserialized_chateau).unwrap(),
        );
    }

    #[test]
    fn test_nouvelles_from_json_fichier_introuvable() {
        let cartes = Carte::nouvelles_from_json("src/assets/introuvable.json");
        assert!(matches!(cartes, Err(crate::domains::carte::Erreur::UnreadableFile)));
    }

    #[test]
    fn test_nbr_blason_simple_et_double() {
        let simple = Carte::nouvelle(
            "simple",
            Origine::Village,
            1,
            Blason::Artisan,
            Blason::Vide,
            false,
        );
        let double = Carte::nouvelle(
            "double",
            Origine::Chateau,
            2,
            Blason::Artisan,
            Blason::Religieux,
            false,
        );

        assert_eq!(simple.nbr_blason(), 1);
        assert_eq!(double.nbr_blason(), 2);
        assert_eq!(double.nbr_blason_type(Blason::Artisan), 1);
        assert_eq!(double.nbr_blason_type(Blason::Religieux), 1);
    }

    #[test]
    fn test_bourse_ajouter_est_saturant() {
        let mut bourse = crate::domains::carte::Bourse::nouvelle(3);
        bourse.ajouter(1);
        bourse.ajouter(10);
        assert_eq!(bourse.argent_manquant(), 0);
    }
}
