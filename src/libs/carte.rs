#![allow(dead_code)]
#[derive(PartialEq, Clone, Debug)]
pub enum Origine {
    Chateau,
    Village,
}

#[derive(PartialEq, Clone, Debug, Copy)]
pub enum Blason {
    Vide,
    Noble,
    Religieux,
    Erudit,
    Militaire,
    Artisan,
    Paysan,
}

#[derive(Clone, PartialEq)]
pub struct Bourse {
    stock: u8,
    max: u8,
    gain_par_or: u8,
}

impl Bourse {
    pub fn nouvelle_bourse(max: u8, gain_par_or: u8) -> Bourse {
        Bourse {
            stock: 0,
            max,
            gain_par_or,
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

#[derive(Clone, PartialEq)]
pub enum EstBourse {
    Non,
    Oui(Bourse),
}

#[derive(Clone, PartialEq)]
pub struct Carte {
    nom: String,
    origine: Origine,
    prix: u8,
    blason1: Blason,
    blason2: Blason,
    deplace_messager: bool,
    bourse: EstBourse,
}

impl Carte {
    pub fn nouvelle_carte(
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
            bourse: EstBourse::Non,
        }
    }
    pub fn nouvelle_carte_bourse(
        nom: &str,
        origine: Origine,
        prix: u8,
        blason1: Blason,
        blason2: Blason,
        deplace_messager: bool,
        bourse_max: u8,
        bourse_gain_par_or: u8,
    ) -> Carte {
        Carte {
            nom: nom.to_string(),
            origine,
            prix,
            blason1,
            blason2,
            deplace_messager,
            bourse: EstBourse::Oui(Bourse::nouvelle_bourse(bourse_max, bourse_gain_par_or)),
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
    pub fn est_bourse_mut(&mut self) -> &mut EstBourse {
        &mut self.bourse
    }
    pub fn est_bourse(&self) -> &EstBourse {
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
