use fastrand;

use crate::domains::carte::{Carte, EmplacementCarte};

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
        let pioche = Pioche::nouvelle_pioche(contenu_pioche);
        let mut marcher = Marcher {
            pioche,
            defausse: Defausse::nouvelle_defausse(),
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

    fn defausser_tout(&mut self) {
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
    fn nouvelle_pioche(contenu: Vec<Carte>) -> Pioche {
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
    fn nouvelle_defausse() -> Defausse {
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
