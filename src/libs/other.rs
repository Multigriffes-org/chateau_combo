#![allow(dead_code)]
use std::collections::HashMap;

use crate::libs::{joueur::Joueur, marcher::Marcher};

pub struct Partie {
    nbr_joueurs: u8,
    joueurs: HashMap<String, Joueur>,
    marcher_village: Marcher,
    marcher_chateau: Marcher,
}

impl Partie {
    pub fn joueurs(&mut self) -> &mut HashMap<String, Joueur> {
        &mut self.joueurs
    }
    pub fn nbr_joueurs(&self) -> u8 {
        self.nbr_joueurs
    }
    pub fn marcher_village(&mut self) -> &mut Marcher {
        &mut self.marcher_village
    }
    pub fn marcher_chateau(&mut self) -> &mut Marcher {
        &mut self.marcher_chateau
    }
}
