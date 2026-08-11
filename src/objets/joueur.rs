#![allow(dead_code)]

use crate::objets::cour::Cour;

pub struct Joueur {
    nom: String,
    clef: u8,
    or: u8,
    points: u8,
    cour: Cour,
    reduction_chateau: u8,
    reduction_village: u8,
}

impl Joueur {
    pub fn cour_mut(&mut self) -> &mut Cour {
        &mut self.cour
    }
    pub fn cour(&self) -> &Cour {
        &self.cour
    }
    pub fn ajouter_or(&mut self, nbr: u8) {
        self.or += nbr;
    }
    pub fn enlever_or(&mut self, nbr: u8) {
        self.or = self.or.saturating_sub(nbr);
    }
    pub fn ajouter_clef(&mut self, nbr: u8) {
        self.clef += nbr;
    }
    pub fn enlever_clef(&mut self, nbr: u8) {
        self.clef = self.clef.saturating_sub(nbr);
    }
    pub fn ajouter_reduction_chateau(&mut self) {
        self.reduction_chateau += 1
    }
    pub fn ajouter_reduction_village(&mut self) {
        self.reduction_village += 1
    }
}
