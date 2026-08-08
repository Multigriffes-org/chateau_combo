#![allow(dead_code)]
use std::slice::{Iter, IterMut};

use crate::libs::carte::{Blason, Bourse, Carte, EmplacementCarte, EstBourse, Origine};

pub struct Cour {
    grille: [[EmplacementCarte; 5]; 5],
    emplacement_vide: u8,
    min_x: u8,
    max_x: u8,
    min_y: u8,
    max_y: u8,
}

impl Cour {
    pub fn iter_mut(&mut self) -> IterMut<'_, [EmplacementCarte; 5]> {
        self.grille.iter_mut()
    }
    pub fn iter(&mut self) -> Iter<'_, [EmplacementCarte; 5]> {
        self.grille.iter()
    }
    pub fn nouvelle_cour() -> Cour {
        Cour {
            grille: [
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
            ],
            emplacement_vide: 9,
            min_x: 0,
            max_x: 4,
            min_y: 0,
            max_y: 4,
        }
    }
    pub fn nbr_vide(&self) -> u8 {
        self.emplacement_vide
    }
    pub fn nbr_occupe(&self) -> u8 {
        9 - self.emplacement_vide
    }
    pub fn remplir_meilleur_bourse(&mut self) {
        if self.nbr_carte_bourse() != 0 {
            let mut meilleur_bourse: &mut Bourse = &mut Bourse::nouvelle_bourse(0, 0);
            let mut max_or = 0;
            for colonne in self.grille.iter_mut() {
                for emplacement in colonne {
                    if let EmplacementCarte::Occupe(carte) = emplacement {
                        if let EstBourse::Oui(bourse) = carte.est_bourse_mut() {
                            if (bourse.argent_manquant() * bourse.gain_par_or()) > max_or {
                                max_or = bourse.argent_manquant() * bourse.gain_par_or();
                                meilleur_bourse = bourse;
                            }
                        }
                    }
                }
            }
            let nbr = meilleur_bourse.argent_manquant();
            meilleur_bourse.ajouter(nbr);
        }
    }
    pub fn nbr_blason_type(&self, blason: &Blason) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    nbr += carte.nbr_blason_type(blason);
                }
            }
        }
        nbr
    }
    pub fn nbr_blason_simple(&self) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if carte.nbr_blason() == 1 {
                        nbr += 1;
                    }
                }
            }
        }
        nbr
    }
    pub fn nbr_blason_double(&self) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if carte.nbr_blason() == 2 {
                        nbr += 1;
                    }
                }
            }
        }
        nbr
    }
    pub fn nbr_carte_prix(&self, prix: u8) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if carte.prix() == prix {
                        nbr += 1;
                    }
                }
            }
        }
        nbr
    }
    pub fn nbr_carte_village(&self) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if carte.origine() == Origine::Village {
                        nbr += 1;
                    }
                }
            }
        }
        nbr
    }
    pub fn nbr_carte_chateau(&self) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if carte.origine() == Origine::Chateau {
                        nbr += 1;
                    }
                }
            }
        }
        nbr
    }
    pub fn nbr_blason_different(&self) -> u8 {
        let blasons = [
            Blason::Artisan,
            Blason::Paysan,
            Blason::Militaire,
            Blason::Noble,
            Blason::Erudit,
            Blason::Religieux,
        ];
        let mut nbr = 0;
        for blason in blasons.iter() {
            if self.nbr_blason_type(blason) > 1 {
                nbr += 1;
            }
        }
        nbr
    }
    pub fn nbr_blason_different_absent(&self) -> u8 {
        let nbr = 6 - self.nbr_blason_different();
        nbr
    }
    pub fn nbr_carte_bourse(&self) -> u8 {
        let mut nbr = 0;
        for colonne in self.grille.iter() {
            for emplacement in colonne.iter() {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if let EstBourse::Oui(_) = carte.est_bourse() {
                        nbr += 1;
                    }
                }
            }
        }
        nbr
    }

    pub fn est_vide(&self, emplacement: (u8, u8)) -> bool {
        let (x, y) = emplacement;
        match self.grille.get(x as usize) {
            None => true,
            Some(colonne) => match colonne.get(y as usize) {
                None => true,
                Some(emplacement) => match emplacement {
                    EmplacementCarte::Vide => true,
                    _ => false,
                },
            },
        }
    }
    pub fn est_occupe(&self, emplacement: (u8, u8)) -> bool {
        let (x, y) = emplacement;
        match self.grille.get(x as usize) {
            None => true,
            Some(colonne) => match colonne.get(y as usize) {
                None => true,
                Some(emplacement) => match emplacement {
                    EmplacementCarte::Vide => false,
                    _ => true,
                },
            },
        }
    }
    pub fn inserer_carte(&mut self, carte: Carte, emplacement: (u8, u8)) -> Result<bool, &str> {
        let (x, y) = emplacement;
        if self.emplacement_vide >= 9 {
            self.grille[4][4] = EmplacementCarte::Occupe(carte);
            self.emplacement_vide = self.emplacement_vide.saturating_sub(1);
            Result::Ok(true)
        } else if self.emplacement_vide == 0 {
            Result::Err("Plus de place dans la cour")
        } else if x > 4 || y > 4 {
            Result::Err("Hors de la grile 5x5")
        }
        //
        else if self.est_occupe((x, y)) {
            Result::Err("Case déjà occupée")
        }
        //
        else if self.est_vide((x.saturating_sub(1), y))
            || self.est_vide((x, y.saturating_sub(1)))
            || self.est_vide((x.saturating_add(1), y))
            || self.est_vide((x, y.saturating_add(1)))
        {
            Result::Err("Pas de case pleine adjacente")
        }
        //
        else if x > self.max_x || x < self.min_x || y > self.max_y || y < self.min_y {
            Result::Err("Hors de la grille 3x3")
        }
        //
        else {
            // Tout bon
            self.grille[x as usize][y as usize] = EmplacementCarte::Occupe(carte);
            self.emplacement_vide = self.emplacement_vide.saturating_sub(1);

            if x > 2 {
                self.min_x = x - 2
            } else if x < 2 {
                self.max_x = x + 2
            }
            if y > 2 {
                self.min_y = y - 2
            } else if y < 2 {
                self.max_y = y + 2
            }

            Result::Ok(true)
        }
    }
}

mod tests {
    #[allow(unused_imports)]
    use crate::libs::{
        carte::{Blason, Carte, EmplacementCarte, EstBourse, Origine},
        cour::Cour,
    };

    #[test]
    fn test_remplir_meilleur_bourse_si_pas_de_bourse() {
        let mut cour = Cour::nouvelle_cour();
        cour.remplir_meilleur_bourse();
    }

    #[test]
    fn test_remplir_meilleur_bourse_si_toutes_max() {
        let mut cour = Cour {
            grille: [
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Occupe(Carte::nouvelle_carte_bourse(
                        "test_bourse",
                        Origine::Chateau,
                        8,
                        Blason::Noble,
                        Blason::Vide,
                        true,
                        7,
                        2,
                    )),
                    EmplacementCarte::Occupe(Carte::nouvelle_carte(
                        "hihi",
                        Origine::Chateau,
                        5,
                        Blason::Artisan,
                        Blason::Militaire,
                        false,
                    )),
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
                [
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                    EmplacementCarte::Vide,
                ],
            ],
            emplacement_vide: 9,
            min_x: 0,
            max_x: 4,
            min_y: 0,
            max_y: 4,
        };
        cour.remplir_meilleur_bourse();
        if let EmplacementCarte::Occupe(carte) = &cour.grille[0][2] {
            if let EstBourse::Oui(bourse) = carte.est_bourse() {
                assert_eq!(bourse.argent_manquant(), 0)
            }
        }
    }
}
