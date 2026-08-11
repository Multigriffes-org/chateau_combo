#![allow(dead_code)]
use crate::objets::{
    carte::{Blason, EmplacementCarte, EstBourse},
    other::Partie,
};

fn baron(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
        joueur.ajouter_reduction_village();
    }
}

fn chanceliere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Erudit);
        joueur.ajouter_clef(nbr);
    }
}

fn scribe(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Religieux);
        joueur.ajouter_or(nbr);
    }
}

fn veilleur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Militaire);
        joueur.ajouter_clef(nbr);
    }
}

fn astronome(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
    }
}

fn capitaine(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_village();
    }
}

fn son_altesse(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    for (key, joueur) in partie.joueurs().iter_mut() {
        if key != nom_joueur {
            joueur.ajouter_or(1);
        }
    }
}

fn juge(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(2);
    }
}

fn banquiere_1(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        for colonne in joueur.cour_mut().iter_mut() {
            for emplacement in colonne.iter_mut() {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if let EstBourse::Oui(bourse) = carte.est_bourse_mut() {
                        bourse.ajouter(2);
                    }
                }
            }
        }
    }
}

fn banquiere_2(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(3);
    }
}

fn garde_royal(partie: &mut Partie, _: (u8, u8), _: &str, _: &str) {
    for joueur in partie.joueurs().values_mut() {
        joueur.ajouter_clef(1);
    }
}

fn professeur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_different();
        joueur.ajouter_or(nbr);
    }
}

fn nonne(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_chateau();
        joueur.ajouter_or(nbr);
    }
}

fn mere_superieure(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(4);
    }
}

fn mecene(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    for (key, joueur) in partie.joueurs().iter_mut() {
        if key != nom_joueur {
            joueur.ajouter_or(2);
        }
    }
}

fn sa_saintete(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(3);
    }
    for (key, joueur) in partie.joueurs().iter_mut() {
        if key != nom_joueur {
            joueur.ajouter_clef(1);
        }
    }
}

fn preteur_sur_gages(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_prix(2);
        joueur.ajouter_or(nbr);
    }
}

fn pelerin(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_village();
    }
}

fn alchimiste(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
        joueur.ajouter_reduction_village();
    }
}

fn bouffon(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Noble);
        joueur.ajouter_or(nbr * 2);
    }
}

fn souffleur_de_verre(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let mut nbr = joueur.cour().nbr_blason_type(Blason::Religieux);
        nbr += joueur.cour().nbr_blason_type(Blason::Artisan);
        joueur.ajouter_or(nbr);
    }
}

fn officier(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let mut nbr = joueur.cour().nbr_blason_type(Blason::Noble);
        nbr += joueur.cour().nbr_blason_type(Blason::Militaire);
        joueur.ajouter_or(nbr);
    }
}

fn generale(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_different();
        joueur.ajouter_clef(nbr);
    }
}

fn chevaleresse(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_chateau();
        joueur.ajouter_or(nbr);
    }
}

fn aumonier(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_simple();
        joueur.ajouter_or(nbr);
    }
}

fn architecte(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_village();
    }
}

fn devot(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_vide();
        joueur.ajouter_or(nbr);
    }
}

fn princesse(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
    }
}

fn orfevre(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_double();
        joueur.ajouter_clef(nbr);
    }
}

fn doyenne(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        for colonne in joueur.cour_mut().iter_mut() {
            for emplacement in colonne.iter_mut() {
                if let EmplacementCarte::Occupe(carte) = emplacement {
                    if let EstBourse::Oui(bourse) = carte.est_bourse_mut() {
                        bourse.ajouter(2);
                    }
                }
            }
        }
    }
}

fn duchesse(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(2);
    }
}

fn prince(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Noble);
        joueur.ajouter_or(nbr);
    }
}

fn cardinale(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_chateau();
        joueur.ajouter_clef(nbr);
    }
}

fn templier(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Religieux);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_or(nbr);
            nbr = joueur.cour().nbr_blason_type(Blason::Militaire);
            joueur.ajouter_clef(nbr);
        }
    }
}

fn sa_majeste_la_reine(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Noble);
        joueur.ajouter_clef(nbr);
    }
}

fn chatelaine(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
    }
}

fn apothicaire(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
    }
}

fn intendant(partie: &mut Partie, _: (u8, u8), nom_joueur: String, _: String) {
    if let Some(joueur) = partie.joueurs().get_mut(&nom_joueur) {
        joueur.cour_mut().remplir_meilleur_bourse();
        joueur.cour_mut().remplir_meilleur_bourse();
    }
}

fn fossoyeur(partie: &mut Partie, _: (u8, u8), nom_joueur: String, indice: u8) {
    let mut nbr = 0;
    if let Ok(prix_carte_defaussee) = partie.marcher_village().defausser_cartes_specifique(indice) {
        nbr = prix_carte_defaussee;
    }
    if let Some(joueur) = partie.joueurs().get_mut(&nom_joueur) {
        joueur.ajouter_or(nbr);
    }
}

fn maitre_de_guilde(partie: &mut Partie, _: (u8, u8), nom_joueur: String, indice: u8) {
    let mut nbr = 0;
    if let Ok(prix_carte_defaussee) = partie.marcher_village().defausser_cartes_specifique(indice) {
        nbr = prix_carte_defaussee;
    }
    if let Some(joueur) = partie.joueurs().get_mut(&nom_joueur) {
        joueur.ajouter_clef(nbr);
    }
}
