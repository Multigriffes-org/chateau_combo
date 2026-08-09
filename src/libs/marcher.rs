#![allow(dead_code)]
use fastrand;

use crate::libs::carte::{Carte, EmplacementCarte};

pub struct Marcher {
    pioche: Pioche,
    defausse: Defausse,
    contenu: [EmplacementCarte; 3],
    disponible: bool,
}

impl Marcher {
    pub fn nouveau_marcher(contenu_pioche: Vec<Carte>) -> Marcher {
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
    pub fn disponible(&self) -> bool {
        self.disponible
    }
    pub fn acheter(&mut self, indice: u8) -> Result<Carte, &str> {
        match self.contenu.get(indice as usize) {
            Some(emplacement) => {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    let carte_acheter = carte.clone();
                    self.contenu[indice as usize] = EmplacementCarte::Vide;
                    self.reaprovisionner();
                    Result::Ok(carte_acheter)
                } else {
                    Err("Il n'y a pas de carte")
                }
            }
            None => Err("Indice trop grand"),
        }
    }

    pub fn defausser_cartes(&mut self) {}

    fn reaprovisionner(&mut self) {
        for i in 0..3 {
            if self.contenu[i] == EmplacementCarte::Vide {
                match self.pioche.tirer() {
                    Result::Ok(carte) => self.contenu[i] = EmplacementCarte::Occupe(carte),
                    Result::Err(_) => {
                        self.disponible = false;
                    }
                }
            }
        }
    }

    fn recuperation_defausse(&mut self) {}

    pub fn prix(&self) -> Result<[u8; 3], &str> {
        if let [
            EmplacementCarte::Occupe(carte1),
            EmplacementCarte::Occupe(carte2),
            EmplacementCarte::Occupe(carte3),
        ] = &self.contenu
        {
            Result::Ok([carte1.prix(), carte2.prix(), carte3.prix()])
        } else {
            Result::Err("Le marcher n'est pas plein")
        }
    }

    pub fn print(&self) {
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

pub struct Pioche {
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
    fn tirer(&mut self) -> Result<Carte, &str> {
        if self.contenu.len() < 1 {
            Result::Err("Pioche vide")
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
}
