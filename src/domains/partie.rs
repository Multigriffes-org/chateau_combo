use std::collections::HashMap;

use crate::domains::joueur::Joueur;
use crate::domains::marcher::Marcher;

pub struct Partie {
    nbr_joueurs: u8,
    joueurs: HashMap<String, Joueur>,
    marcher_village: Marcher,
    marcher_chateau: Marcher,
}

pub enum Erreur {
    NotEnoughPlayer,
}

impl Partie {
    pub fn nouvelle(nom_joueurs: &Vec<String>) -> Result<Partie, Erreur> {
        let nbr_joueurs = nom_joueurs.len() as u8;
        if nbr_joueurs < 2 {
            Err(Erreur::NotEnoughPlayer)
        } else {
            let carte_village = crate::assets::cartes_village::cartes().unwrap();
            let carte_chateau = crate::assets::cartes_chateau::cartes().unwrap();
            let mut joueurs = HashMap::new();
            for nom in nom_joueurs {
                joueurs.insert(nom.clone(), Joueur::nouveau(nom.clone()));
            }
            Ok(Partie {
                nbr_joueurs,
                joueurs,
                marcher_village: Marcher::nouveau(carte_village),
                marcher_chateau: Marcher::nouveau(carte_chateau),
            })
        }
    }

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
