use crate::domains::cour::Cour;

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
    pub fn nouveau(nom: String) -> Joueur {
        let cour = Cour::nouvelle_cour();
        Joueur {
            nom,
            clef: 2,
            or: 15,
            points: 0,
            cour,
            reduction_chateau: 0,
            reduction_village: 0,
        }
    }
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

#[cfg(test)]
mod tests {
    use super::Joueur;

    #[test]
    fn nouveau_initialise_les_ressources_par_defaut() {
        let joueur = Joueur::nouveau("alice".to_string());

        assert_eq!(joueur.nom, "alice");
        assert_eq!(joueur.clef, 2);
        assert_eq!(joueur.or, 15);
        assert_eq!(joueur.points, 0);
        assert_eq!(joueur.reduction_chateau, 0);
        assert_eq!(joueur.reduction_village, 0);
    }

    #[test]
    fn enlever_or_est_saturant() {
        let mut joueur = Joueur::nouveau("alice".to_string());

        joueur.enlever_or(40);

        assert_eq!(joueur.or, 0);
    }

    #[test]
    fn enlever_clef_est_saturant() {
        let mut joueur = Joueur::nouveau("alice".to_string());

        joueur.enlever_clef(40);

        assert_eq!(joueur.clef, 0);
    }
}
