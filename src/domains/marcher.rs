use fastrand;

use crate::domains::carte::{Carte, EmplacementCarte};

#[derive(PartialEq, Debug)]
pub enum Erreur {
    NoCard,
    OutOfRange,
    NonFullMarket,
}

pub struct Marcher {
    pioche: Pioche,
    defausse: Defausse,
    contenu: [EmplacementCarte; 3],
    disponible: bool,
}

impl Marcher {
    pub fn nouveau(contenu_pioche: Vec<Carte>) -> Marcher {
        let pioche = Pioche::nouvelle(contenu_pioche);
        let mut marcher = Marcher {
            pioche,
            defausse: Defausse::nouvelle(),
            contenu: [
                EmplacementCarte::Vide,
                EmplacementCarte::Vide,
                EmplacementCarte::Vide,
            ],
            disponible: true,
        };
        marcher.reaprovisionner();
        marcher
    }
    fn disponible(&self) -> bool {
        self.disponible
    }
    fn acheter(&mut self, indice: u8) -> Result<Carte, Erreur> {
        match self.contenu.get_mut(indice as usize) {
            Some(emplacement) => {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    let carte_acheter = carte.clone();
                    *emplacement = EmplacementCarte::Vide;
                    self.reaprovisionner();
                    Result::Ok(carte_acheter)
                } else {
                    Err(Erreur::NoCard)
                }
            }
            None => Err(Erreur::OutOfRange),
        }
    }

    pub fn defausser_cartes_specifique(&mut self, indice: u8) -> Result<u8, Erreur> {
        match self.contenu.get_mut(indice as usize) {
            Some(emplacement) => {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    let prix = carte.prix();
                    self.defausse.defausser(carte.clone());
                    *emplacement = EmplacementCarte::Vide;
                    self.reaprovisionner();
                    Ok(prix)
                } else {
                    Err(Erreur::NoCard)
                }
            }
            None => Err(Erreur::OutOfRange),
        }
    }

    pub fn defausser_tout(&mut self) {
        for emplacement in self.contenu.iter_mut() {
            if let EmplacementCarte::Occupe(carte) = emplacement {
                self.defausse.defausser(carte.clone());
                *emplacement = EmplacementCarte::Vide;
            }
        }
        self.reaprovisionner();
    }

    fn reaprovisionner(&mut self) {
        for emplacement in self.contenu.iter_mut() {
            if *emplacement == EmplacementCarte::Vide {
                match self.pioche.tirer() {
                    Result::Ok(carte) => *emplacement = EmplacementCarte::Occupe(carte),
                    Result::Err(_) => {
                        self.disponible = false;
                    }
                }
            }
        }
    }

    fn prix(&self) -> Result<[u8; 3], Erreur> {
        if let [
            EmplacementCarte::Occupe(carte1),
            EmplacementCarte::Occupe(carte2),
            EmplacementCarte::Occupe(carte3),
        ] = &self.contenu
        {
            Result::Ok([carte1.prix(), carte2.prix(), carte3.prix()])
        } else {
            Result::Err(Erreur::NonFullMarket)
        }
    }

    fn print(&self) {
        for emplacement in self.contenu.iter() {
            match emplacement {
                EmplacementCarte::VillageRetourne => println!("Carte village retournée"),
                EmplacementCarte::ChateauRetourne => println!("Carte chateau retournée"),
                EmplacementCarte::Vide => println!("Emplacement vide"),
                EmplacementCarte::Occupe(carte) => carte.print(),
            }
        }
    }
}

struct Pioche {
    taille_initiale: usize,
    contenu: Vec<Carte>,
}

impl Pioche {
    fn nouvelle(contenu: Vec<Carte>) -> Pioche {
        let taille = contenu.len();
        Pioche {
            taille_initiale: taille,
            contenu,
        }
    }
    fn taille(&self) -> usize {
        self.contenu.len()
    }
    fn tirer(&mut self) -> Result<Carte, Erreur> {
        if self.contenu.len() < 1 {
            Result::Err(Erreur::NoCard)
        } else {
            let random_number = fastrand::usize(..self.contenu.len());
            Result::Ok(self.contenu.swap_remove(random_number))
        }
    }
}

struct Defausse {
    contenu: Vec<Carte>,
}

impl Defausse {
    fn nouvelle() -> Defausse {
        Defausse {
            contenu: Vec::new(),
        }
    }
    fn taille(&self) -> usize {
        self.contenu.len()
    }
    fn recuperer(&mut self) -> Vec<Carte> {
        let temp = self.contenu.clone();
        self.contenu = Vec::new();
        temp
    }
    fn defausser(&mut self, carte: Carte) {
        self.contenu.push(carte);
    }
}

#[cfg(test)]
mod tests {
    use crate::domains::carte::{Blason, Carte, EmplacementCarte, Origine};
    use crate::domains::marcher::{Defausse, Erreur, Marcher, Pioche};

    fn carte_test(prix: u8) -> Carte {
        Carte::nouvelle(
            "test",
            Origine::Village,
            prix,
            Blason::Artisan,
            Blason::Vide,
            false,
        )
    }

    #[test]
    fn test_nouveau_marche_vide_devient_indisponible() {
        let marcher = Marcher::nouveau(Vec::new());
        assert!(!marcher.disponible());
    }

    #[test]
    fn test_prix_retourne_erreur_si_marche_non_complet() {
        let marcher = Marcher::nouveau(vec![carte_test(3)]);
        assert_eq!(marcher.prix(), Err(Erreur::NonFullMarket));
    }

    #[test]
    fn test_defausser_cartes_specifique_retourne_prix() {
        let carte = carte_test(4);
        let mut marcher = Marcher {
            pioche: Pioche::nouvelle(Vec::new()),
            defausse: Defausse::nouvelle(),
            contenu: [
                EmplacementCarte::Occupe(carte.clone()),
                EmplacementCarte::Vide,
                EmplacementCarte::Vide,
            ],
            disponible: true,
        };

        let prix = marcher.defausser_cartes_specifique(0);

        assert_eq!(prix, Ok(4));
        assert_eq!(marcher.defausse.taille(), 1);
        assert_eq!(marcher.contenu[0], EmplacementCarte::Vide);
    }

    #[test]
    fn test_defausser_cartes_specifique_hors_limite() {
        let mut marcher = Marcher::nouveau(vec![carte_test(2), carte_test(3), carte_test(4)]);
        let resultat = marcher.defausser_cartes_specifique(3);
        assert_eq!(resultat, Err(Erreur::OutOfRange));
    }
}
