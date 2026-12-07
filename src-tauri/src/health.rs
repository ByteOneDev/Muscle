//! Indicateurs de santé et besoins nutritionnels.
//!
//! Formules utilisées :
//! - IMC et catégories : OMS.
//! - Métabolisme de base : Mifflin-St Jeor (1990), la plus précise chez l'adulte
//!   selon la revue de Frankenfield et al. (2005).
//! - Facteurs d'activité : FAO/OMS/UNU.
//! - Fréquence cardiaque max : Tanaka et al. (2001), 208 − 0,7 × âge.
//! - Rapport tour de taille / taille : Ashwell et al. (2012), seuil 0,5.
//! - Protéines : ISSN (Jäger 2017), Morton et al. (2018), PROT-AGE (Bauer 2013).

use serde::Serialize;

use crate::models::{Activity, Goal, Profile, Sex};

#[derive(Serialize, Clone, Debug)]
pub struct Metrics {
    pub bmi: f64,
    pub bmi_label: String,
    /// `ok`, `warn` ou `danger` : utilisé pour la couleur dans l'interface.
    pub bmi_level: String,
    pub healthy_weight_min: f64,
    pub healthy_weight_max: f64,
    pub bmr_kcal: f64,
    pub tdee_kcal: f64,
    pub target_kcal: f64,
    pub kcal_note: String,
    pub protein_g_min: f64,
    pub protein_g_max: f64,
    pub protein_note: String,
    pub water_l: f64,
    pub max_hr: u32,
    pub zone2_min: u32,
    pub zone2_max: u32,
    pub waist_to_height: Option<f64>,
    pub waist_note: Option<String>,
    pub waist_level: Option<String>,
    pub weekly_change_kg_min: Option<f64>,
    pub weekly_change_kg_max: Option<f64>,
    pub weeks_to_target_min: Option<u32>,
    pub weeks_to_target_max: Option<u32>,
}

pub fn bmi(weight_kg: f64, height_cm: f64) -> f64 {
    let h = height_cm / 100.0;
    weight_kg / (h * h)
}

pub fn bmi_category(bmi: f64) -> (&'static str, &'static str) {
    match bmi {
        b if b < 16.0 => ("Maigreur sévère", "danger"),
        b if b < 18.5 => ("Insuffisance pondérale", "warn"),
        b if b < 25.0 => ("Corpulence normale", "ok"),
        b if b < 30.0 => ("Surpoids", "warn"),
        b if b < 35.0 => ("Obésité modérée (classe I)", "danger"),
        b if b < 40.0 => ("Obésité sévère (classe II)", "danger"),
        _ => ("Obésité massive (classe III)", "danger"),
    }
}

/// Mifflin-St Jeor : 10 × poids + 6,25 × taille − 5 × âge + 5 (homme) / − 161 (femme).
pub fn bmr(sex: Sex, weight_kg: f64, height_cm: f64, age: u32) -> f64 {
    let base = 10.0 * weight_kg + 6.25 * height_cm - 5.0 * age as f64;
    match sex {
        Sex::Male => base + 5.0,
        Sex::Female => base - 161.0,
    }
}

pub fn activity_factor(a: Activity) -> f64 {
    match a {
        Activity::Sedentary => 1.2,
        Activity::Light => 1.375,
        Activity::Moderate => 1.55,
        Activity::Active => 1.725,
        Activity::VeryActive => 1.9,
    }
}

pub fn max_heart_rate(age: u32) -> f64 {
    208.0 - 0.7 * age as f64
}

fn round_to(v: f64, step: f64) -> f64 {
    (v / step).round() * step
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn compute(p: &Profile) -> Metrics {
    let bmi_v = bmi(p.weight_kg, p.height_cm);
    let (bmi_label, bmi_level) = bmi_category(bmi_v);
    let h2 = (p.height_cm / 100.0).powi(2);

    let bmr_v = bmr(p.sex, p.weight_kg, p.height_cm, p.age);
    let tdee = bmr_v * activity_factor(p.activity);

    // Plancher calorique couramment recommandé sans suivi médical (NIH).
    let kcal_floor = match p.sex {
        Sex::Male => 1500.0_f64,
        Sex::Female => 1200.0,
    };

    let underweight = bmi_v < 18.5;
    let (target, kcal_note) = match p.goal {
        Goal::WeightLoss if underweight => (
            tdee,
            "Ton IMC est déjà bas : pas de déficit calorique recommandé. Maintien conseillé, parles-en à un médecin.".to_string(),
        ),
        Goal::WeightLoss => {
            // Le plancher ne doit jamais dépasser la dépense elle-même.
            let t = (tdee * 0.80).max(kcal_floor.min(tdee));
            (
                t,
                "Déficit modéré d'environ 20 % : permet de perdre 0,5 à 1 % du poids par semaine en préservant la masse musculaire (Garthe et al., 2011).".to_string(),
            )
        }
        Goal::MuscleGain => (
            tdee * 1.10,
            "Léger surplus (~10 %) : suffisant pour construire du muscle en limitant la prise de gras (Iraki et al., 2019).".to_string(),
        ),
        Goal::Strength => (
            tdee * 1.05,
            "Maintien ou très léger surplus pour soutenir la récupération et la progression en force.".to_string(),
        ),
        _ => (
            tdee,
            "Apport équivalent à ta dépense : objectif de maintien du poids.".to_string(),
        ),
    };

    // Chez les personnes en obésité, on calcule les protéines sur un poids de
    // référence (IMC 25) pour ne pas surestimer les besoins.
    let protein_ref_weight = if bmi_v >= 30.0 { 25.0 * h2 } else { p.weight_kg };
    let (pmin, pmax, protein_note) = match p.goal {
        Goal::WeightLoss => (1.6, 2.2, "En déficit, un apport élevé limite la perte de muscle (Helms et al., 2014)."),
        Goal::MuscleGain => (1.6, 2.2, "Au-delà de ~1,6 g/kg, le gain supplémentaire devient faible (méta-analyse Morton et al., 2018)."),
        Goal::Strength => (1.6, 2.0, "Fourchette de la position de l'ISSN pour les sportifs de force (Jäger et al., 2017)."),
        Goal::Endurance => (1.2, 1.6, "Recommandation ACSM / Academy of Nutrition and Dietetics (2016) pour l'endurance."),
        Goal::Mobility if p.age >= 65 => (1.0, 1.2, "Après 65 ans, au moins 1,0 à 1,2 g/kg pour limiter la sarcopénie (PROT-AGE, Bauer et al., 2013)."),
        _ => (1.2, 1.6, "Fourchette conseillée pour un adulte actif qui s'entraîne régulièrement (ISSN)."),
    };
    let protein_note = if bmi_v >= 30.0 {
        format!("{protein_note} Calcul basé sur un poids de référence de {:.0} kg (IMC 25).", protein_ref_weight)
    } else {
        protein_note.to_string()
    };

    let max_hr = max_heart_rate(p.age);

    let (waist_to_height, waist_note, waist_level) = match p.waist_cm {
        Some(w) => {
            let ratio = w / p.height_cm;
            let (high, very_high) = match p.sex {
                Sex::Male => (94.0, 102.0),
                Sex::Female => (80.0, 88.0),
            };
            let (note, level) = if ratio >= 0.6 || w >= very_high {
                ("Risque cardio-métabolique élevé (graisse abdominale). Un bilan médical est recommandé.", "danger")
            } else if ratio >= 0.5 || w >= high {
                ("Risque cardio-métabolique augmenté : l'objectif est un tour de taille inférieur à la moitié de ta taille.", "warn")
            } else {
                ("Tour de taille dans la zone saine (rapport < 0,5).", "ok")
            };
            (Some((ratio * 100.0).round() / 100.0), Some(note.to_string()), Some(level.to_string()))
        }
        None => (None, None, None),
    };

    // Rythme d'évolution du poids recommandé et estimation de la durée.
    let rate = match p.goal {
        Goal::WeightLoss if !underweight => Some((-0.01, -0.005)),
        Goal::MuscleGain => Some((0.0025, 0.005)),
        _ => None,
    };
    let (wc_min, wc_max, weeks_min, weeks_max) = match rate {
        Some((a, b)) => {
            let fast = a * p.weight_kg;
            let slow = b * p.weight_kg;
            let weeks = p.target_weight_kg.and_then(|t| {
                let diff = t - p.weight_kg;
                if diff.abs() < 0.1 || diff.signum() != fast.signum() {
                    return None;
                }
                Some(((diff / fast).ceil() as u32, (diff / slow).ceil() as u32))
            });
            (
                Some(round1(fast.min(slow))),
                Some(round1(fast.max(slow))),
                weeks.map(|w| w.0.min(w.1)),
                weeks.map(|w| w.0.max(w.1)),
            )
        }
        None => (None, None, None, None),
    };

    Metrics {
        bmi: round1(bmi_v),
        bmi_label: bmi_label.into(),
        bmi_level: bmi_level.into(),
        healthy_weight_min: round1(18.5 * h2),
        healthy_weight_max: round1(24.9 * h2),
        bmr_kcal: round_to(bmr_v, 10.0),
        tdee_kcal: round_to(tdee, 10.0),
        target_kcal: round_to(target, 10.0),
        kcal_note,
        protein_g_min: round_to(pmin * protein_ref_weight, 5.0),
        protein_g_max: round_to(pmax * protein_ref_weight, 5.0),
        protein_note,
        // ~35 ml/kg/jour (boissons + aliments), à ajuster selon chaleur et sudation.
        water_l: round1(p.weight_kg * 0.035),
        max_hr: max_hr.round() as u32,
        zone2_min: (max_hr * 0.60).round() as u32,
        zone2_max: (max_hr * 0.70).round() as u32,
        waist_to_height,
        waist_note,
        waist_level,
        weekly_change_kg_min: wc_min,
        weekly_change_kg_max: wc_max,
        weeks_to_target_min: weeks_min,
        weeks_to_target_max: weeks_max,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;

    fn profile() -> Profile {
        Profile {
            name: String::new(),
            sex: Sex::Male,
            age: 30,
            height_cm: 180.0,
            weight_kg: 80.0,
            waist_cm: Some(85.0),
            target_weight_kg: Some(75.0),
            activity: Activity::Moderate,
            goal: Goal::WeightLoss,
            level: Level::Beginner,
            days_per_week: 3,
            session_minutes: 60,
            equipment: Equipment::Gym,
            health_flags: vec![],
        }
    }

    #[test]
    fn bmi_is_correct() {
        assert!((bmi(80.0, 180.0) - 24.69).abs() < 0.01);
        assert_eq!(bmi_category(24.69).1, "ok");
        assert_eq!(bmi_category(31.0).1, "danger");
    }

    #[test]
    fn mifflin_st_jeor() {
        // 10*80 + 6.25*180 - 5*30 + 5 = 1780
        assert_eq!(bmr(Sex::Male, 80.0, 180.0, 30), 1780.0);
        assert_eq!(bmr(Sex::Female, 80.0, 180.0, 30), 1614.0);
    }

    #[test]
    fn weight_loss_metrics() {
        let m = compute(&profile());
        assert_eq!(m.tdee_kcal, 2760.0); // 1780 * 1.55 = 2759
        assert_eq!(m.target_kcal, 2210.0); // * 0.8
        assert_eq!(m.weekly_change_kg_min, Some(-0.8));
        assert_eq!(m.weekly_change_kg_max, Some(-0.4));
        assert_eq!(m.weeks_to_target_min, Some(7));
        assert_eq!(m.weeks_to_target_max, Some(13));
        assert_eq!(m.waist_level.as_deref(), Some("ok"));
    }

    #[test]
    fn underweight_gets_no_deficit() {
        let mut p = profile();
        p.weight_kg = 55.0;
        let m = compute(&p);
        assert_eq!(m.target_kcal, m.tdee_kcal);
        assert!(m.weeks_to_target_min.is_none());
    }

    #[test]
    fn calorie_floor_applies() {
        let mut p = profile();
        p.sex = Sex::Female;
        p.age = 70;
        p.height_cm = 150.0;
        p.weight_kg = 50.0;
        p.activity = Activity::Sedentary;
        let m = compute(&p);
        assert!(m.target_kcal <= m.tdee_kcal);
        assert!(m.target_kcal > 0.8 * m.tdee_kcal);
    }
}
