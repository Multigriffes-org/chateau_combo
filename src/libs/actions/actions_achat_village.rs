#![allow(dead_code)]
use crate::libs::{
    carte::{Blason, EmplacementCarte, EstBourse},
    other::Partie,
};

fn potier(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 2 sur chaque bourse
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

fn bergere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 1 par case vide
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour_mut().nbr_vide();
        joueur.ajouter_or(nbr);
    }
}

fn bucheron(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 1 par case occupée
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour_mut().nbr_occupe();
        joueur.ajouter_or(nbr);
    }
}

fn mandiante(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 1 par case occupée
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour_mut().nbr_occupe();
        joueur.ajouter_or(nbr);
    }
}

fn moine(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 1 clef par religieux
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour_mut().nbr_blason_type(Blason::Religieux);
        joueur.ajouter_clef(nbr);
    }
}

fn aubergiste(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 2 sur chaque bourse
    // 2 pour chaque adversaire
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
    for (key, joueur) in partie.joueurs().iter_mut() {
        if key != nom_joueur {
            joueur.ajouter_or(2);
        }
    }
}

fn cailleuse_de_pierre(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 1 reduction village
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_village();
    }
}

fn voyageuse(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    // 3 par carte à 0
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour_mut().nbr_carte_prix(0);
        joueur.ajouter_or(nbr * 3);
    }
}

fn brigand(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_carte_chateau();
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_clef(nbr);
        }
    }
}

fn forgeronne_1(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Noble);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_or(nbr);
        }
    }
}

fn forgeronne_2(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(2);
    }
}

fn vigneron(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_village();
        joueur.ajouter_or(nbr);
    }
}

fn miraculee(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_bourse();
        joueur.ajouter_clef(nbr);
    }
}

fn sorciere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Religieux);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_clef(nbr);
            nbr = joueur.cour().nbr_blason_type(Blason::Paysan);
            joueur.ajouter_or(nbr);
        }
    }
}

fn philosophe(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
    }
}

fn revolutionnaire(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_village();
        joueur.ajouter_clef(nbr);
    }
}

fn serrurier(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Artisan);
        joueur.ajouter_clef(nbr);
    }
}

fn inventeur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Erudit);
        joueur.ajouter_or(nbr);
    }
}

fn maitre_d_armes(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Militaire);
        joueur.ajouter_or(nbr);
    }
}

fn agriculteur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Paysan);
        joueur.ajouter_clef(nbr);
    }
}

fn artificier_1(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Artisan);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_or(nbr);
        }
    }
}

fn artificier_2(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(2);
    }
}

fn apiculteur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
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

fn armuriere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
        joueur.ajouter_reduction_village();
    }
}

fn espion(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Militaire);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_clef(nbr);
            nbr = joueur.cour().nbr_blason_type(Blason::Erudit);
            joueur.ajouter_or(nbr);
        }
    }
}

fn epiciere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Artisan);
        joueur.ajouter_or(nbr * 2);
    }
}

fn medecin(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let mut nbr = joueur.cour().nbr_blason_type(Blason::Paysan);
        nbr += joueur.cour().nbr_blason_type(Blason::Erudit);
        joueur.ajouter_or(nbr);
    }
}

fn sculptrice(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Religieux);
        joueur.ajouter_clef(nbr);
    }
}

// fn bourreau(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
//     if let Some(_) = partie.joueurs().get(nom_joueur) {
//         partie.marcher_chateau().
//     }
// }

fn charpentier(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_different_absent();
        joueur.ajouter_clef(nbr);
    }
}

fn pecheur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
    }
}

fn batard(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Noble);
        joueur.ajouter_clef(nbr);
    }
}

fn cure(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_carte_village();
        joueur.ajouter_or(nbr);
    }
}

fn fermiere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_village();
    }
}

fn milicien_1(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Paysan);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_or(nbr);
        }
    }
}

fn milicien_2(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(2);
    }
}

fn usurpateur(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_simple();
        joueur.ajouter_clef(nbr);
    }
}

fn boulangere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let mut nbr = joueur.cour().nbr_blason_type(Blason::Paysan);
        joueur.ajouter_or(nbr);
        nbr = joueur.cour().nbr_carte_village();
        joueur.ajouter_clef(nbr);
    }
}

fn ecuyer(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_reduction_chateau();
        joueur.ajouter_reduction_village();
    }
}

fn horlogere(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_type(Blason::Artisan);
        joueur.ajouter_or(nbr);
    }
}

fn barbare_1(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, nom_joueur_choisi: &str) {
    if nom_joueur != nom_joueur_choisi {
        let mut nbr = 0;
        if let Some(joueur_choisi) = partie.joueurs().get(nom_joueur_choisi) {
            nbr = joueur_choisi.cour().nbr_blason_type(Blason::Erudit);
        }
        if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
            joueur.ajouter_or(nbr);
        }
    }
}

fn barbare_2(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        joueur.ajouter_clef(2);
    }
}

fn mercenaire(partie: &mut Partie, _: (u8, u8), nom_joueur: &str, _: &str) {
    if let Some(joueur) = partie.joueurs().get_mut(nom_joueur) {
        let nbr = joueur.cour().nbr_blason_different();
        joueur.ajouter_or(nbr);
    }
}

fn bourreau(partie: &mut Partie, _: (u8, u8), nom_joueur: String, indice: u8) {
    let mut nbr = 0;
    if let Ok(prix_carte_defaussee) = partie.marcher_chateau().defausser_cartes_specifique(indice) {
        nbr = prix_carte_defaussee;
    }
    if let Some(joueur) = partie.joueurs().get_mut(&nom_joueur) {
        joueur.ajouter_or(nbr);
    }
}
