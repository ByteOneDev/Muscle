use serde::Serialize;

use crate::health::{self, Metrics};
use crate::models::{Goal, Profile};
use crate::program::{self, Plan};

#[derive(Serialize, Clone, Debug)]
pub struct Alert {
    /// `info`, `warn` ou `danger`.
    pub level: String,
    pub text: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Service {
    pub category: String,
    pub name: String,
    pub description: String,
    pub url: Option<String>,
    pub phone: Option<String>,
    /// Raison pour laquelle ce service est mis en avant pour ce profil.
    pub recommended_because: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Source {
    pub label: String,
    pub detail: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Report {
    pub metrics: Metrics,
    pub plan: Plan,
    pub alerts: Vec<Alert>,
    pub services: Vec<Service>,
    pub sources: Vec<Source>,
}

/// Libellés des questions de santé (inspirées du questionnaire PAR-Q+).
pub const HEALTH_QUESTIONS: &[(&str, &str)] = &[
    ("heart", "Un médecin t'a déjà dit que tu avais un problème cardiaque ou de l'hypertension"),
    ("chest_pain", "Tu ressens des douleurs dans la poitrine au repos ou à l'effort"),
    ("dizziness", "Tu as eu des pertes d'équilibre ou de connaissance liées à des vertiges (12 derniers mois)"),
    ("chronic", "Tu as une maladie chronique (diabète, asthme, cancer, BPCO…)"),
    ("joints", "Tu as un problème d'os, d'articulation ou de dos qui pourrait s'aggraver à l'effort"),
    ("medication", "Tu prends des médicaments pour une maladie chronique"),
    ("pregnancy", "Tu es enceinte ou as accouché il y a moins de 6 mois"),
];

fn alerts(p: &Profile, m: &Metrics) -> Vec<Alert> {
    let mut a = Vec::new();
    let mut push = |level: &str, text: String| a.push(Alert { level: level.into(), text });

    if !p.health_flags.is_empty() {
        let items: Vec<&str> = HEALTH_QUESTIONS
            .iter()
            .filter(|(k, _)| p.health_flags.iter().any(|f| f == k))
            .map(|(_, label)| *label)
            .collect();
        push(
            "danger",
            format!(
                "Tu as répondu « oui » à {} question(s) du questionnaire santé. Consulte ton médecin avant de commencer ou d'intensifier ton activité. Il peut te prescrire une activité physique adaptée (« sport sur ordonnance »).{}",
                items.len(),
                if p.health_flags.iter().any(|f| f == "chest_pain") {
                    " Douleur thoracique : ne fais pas d'effort intense avant un avis médical ; en cas de douleur intense ou persistante, appelle le 15."
                } else {
                    ""
                }
            ),
        );
    }
    if m.bmi < 18.5 {
        push("warn", "Ton IMC indique une insuffisance pondérale. Un avis médical ou diététique est conseillé, surtout si tu as perdu du poids sans le vouloir.".into());
        if p.goal == Goal::WeightLoss {
            push("danger", "L'objectif « perte de poids » n'est pas adapté à ton IMC actuel : le rapport te propose un apport de maintien.".into());
        }
    }
    if m.bmi >= 35.0 {
        push("warn", "Avec un IMC ≥ 35, un accompagnement par ton médecin traitant est recommandé. Privilégie les activités sans impact (vélo, natation, marche aquatique) pour protéger tes articulations.".into());
    }
    if let Some(t) = p.target_weight_kg {
        if t < m.healthy_weight_min {
            push("warn", format!("Ton poids cible ({t:.1} kg) est sous la zone de poids santé pour ta taille ({:.1}–{:.1} kg).", m.healthy_weight_min, m.healthy_weight_max));
        }
    }
    if p.age < 18 {
        push("info", "Moins de 18 ans : l'OMS recommande 60 min d'activité par jour. La musculation est sûre si elle est encadrée et que la technique prime sur la charge.".into());
    }
    if p.age >= 65 {
        push("info", "Après 65 ans, l'équilibre et le renforcement réduisent fortement le risque de chute : des exercices d'équilibre ont été ajoutés aux séances.".into());
    }
    if p.health_flags.iter().any(|f| f == "pregnancy") {
        push("info", "Grossesse : l'activité modérée est bénéfique (150 min/sem), mais évite les exercices sur le dos après le 1er trimestre, les sports à risque de chute et demande l'avis de ta sage-femme ou de ton médecin.".into());
    }
    if m.waist_level.as_deref() == Some("danger") {
        push("warn", "Ton tour de taille indique un excès de graisse abdominale, associé à un risque accru de diabète et de maladies cardio-vasculaires.".into());
    }
    push("info", "Ce rapport est indicatif et ne remplace pas un avis médical. Les formules donnent des estimations : ajuste les calories selon l'évolution réelle de ton poids sur 2 à 3 semaines.".into());
    a
}

fn service(category: &str, name: &str, description: &str, url: Option<&str>, phone: Option<&str>, because: Option<String>) -> Service {
    Service {
        category: category.into(),
        name: name.into(),
        description: description.into(),
        url: url.map(Into::into),
        phone: phone.map(Into::into),
        recommended_because: because,
    }
}

fn services(p: &Profile, m: &Metrics) -> Vec<Service> {
    let has_flags = !p.health_flags.is_empty();
    let apa_reason = if has_flags {
        Some("Tu as signalé un problème de santé : ton médecin peut te prescrire une activité physique adaptée.".to_string())
    } else if m.bmi >= 30.0 {
        Some("L'obésité fait partie des situations pouvant donner droit à une prescription d'activité physique adaptée.".to_string())
    } else if p.age >= 65 {
        Some("Après 65 ans, les Maisons Sport-Santé proposent des programmes encadrés adaptés.".to_string())
    } else {
        None
    };
    let bilan_reason = match p.age {
        18..=25 | 45..=50 | 60..=65 | 70..=75 => Some(format!(
            "À {} ans, tu fais partie des tranches d'âge éligibles au bilan prévention pris en charge à 100 %.",
            p.age
        )),
        _ => None,
    };
    let doctor_reason = if has_flags || m.bmi >= 35.0 || m.bmi < 18.5 {
        Some("Un avis médical est recommandé avant de démarrer ton programme.".to_string())
    } else {
        None
    };
    let diet_reason = if m.bmi >= 30.0 || m.bmi < 18.5 {
        Some("Un accompagnement nutritionnel peut t'aider à atteindre ton objectif en sécurité.".to_string())
    } else {
        None
    };

    vec![
        service("Assurance maladie", "Compte ameli", "Remboursements, attestation de droits, carte Vitale, messagerie avec ta CPAM, déclaration du médecin traitant.", Some("https://www.ameli.fr"), Some("3646"), None),
        service("Assurance maladie", "Mon espace santé", "Ton carnet de santé numérique : documents médicaux, vaccinations, messagerie sécurisée avec tes soignants.", Some("https://www.monespacesante.fr"), None, None),
        service("Prévention", "Mon bilan prévention", "Rendez-vous de prévention gratuit avec un professionnel de santé à 18–25, 45–50, 60–65 et 70–75 ans.", Some("https://www.ameli.fr/assure/sante/mon-bilan-prevention"), None, bilan_reason),
        service("Sport santé", "Sport sur ordonnance (activité physique adaptée)", "Ton médecin peut prescrire une activité physique adaptée en cas d'affection de longue durée, maladie chronique, obésité ou perte d'autonomie.", Some("https://www.ameli.fr"), None, apa_reason.clone()),
        service("Sport santé", "Maisons Sport-Santé", "Structures labellisées qui accompagnent gratuitement ou à faible coût la reprise d'une activité physique, notamment pour les personnes éloignées du sport.", Some("https://www.sports.gouv.fr"), None, apa_reason),
        service("Professionnels de santé", "Annuaire santé ameli", "Trouve un médecin, un kinésithérapeute ou un diététicien près de chez toi, avec tarifs et secteur de conventionnement.", Some("https://annuairesante.ameli.fr"), None, doctor_reason.clone()),
        service("Professionnels de santé", "Prise de rendez-vous en ligne", "Réserve une consultation (médecin traitant, médecin du sport, diététicien, kiné).", Some("https://www.doctolib.fr"), None, doctor_reason),
        service("Nutrition", "Manger Bouger (Santé publique France)", "Repères officiels sur l'alimentation et l'activité physique, recettes et conseils pratiques.", Some("https://www.mangerbouger.fr"), None, diet_reason),
        service("Mutuelle", "Complémentaire santé solidaire (C2S)", "Complémentaire santé gratuite ou à moins d'1 €/jour selon tes ressources. Pense aussi à vérifier ce que ta mutuelle rembourse (diététicien, ostéopathe, sport…).", Some("https://www.ameli.fr/assure/droits-demarches/difficultes-acces-droits-soins/complementaire-sante"), None, None),
        service("Urgences", "SAMU", "Urgence médicale vitale (douleur thoracique, malaise, perte de connaissance).", None, Some("15"), None),
        service("Urgences", "Numéro d'urgence européen", "Valable dans toute l'Union européenne, y compris depuis un mobile sans réseau de ton opérateur.", None, Some("112"), None),
        service("Urgences", "Médecin de garde", "Pour un besoin de soins non vital le soir, le week-end ou les jours fériés.", None, Some("116 117"), None),
        service("Urgences", "Urgences par SMS", "Pour les personnes sourdes, malentendantes ou ne pouvant pas parler.", None, Some("114"), None),
        service("Urgences", "Prévention du suicide", "Écoute professionnelle 24 h/24, gratuite.", None, Some("3114"), None),
    ]
}

fn sources() -> Vec<Source> {
    let s = |label: &str, detail: &str| Source { label: label.into(), detail: detail.into() };
    vec![
        s("OMS (2020)", "Lignes directrices sur l'activité physique et la sédentarité."),
        s("Mifflin et al. (1990)", "Équation du métabolisme de base, Am J Clin Nutr."),
        s("ACSM (2009)", "Position stand : progression models in resistance training ; Donnelly et al. : physical activity for weight loss."),
        s("Schoenfeld et al. (2016, 2017)", "Fréquence et volume d'entraînement pour l'hypertrophie, méta-analyses."),
        s("Morton et al. (2018)", "Méta-analyse : apport protéique et gains de masse maigre, Br J Sports Med."),
        s("Jäger et al. (2017)", "ISSN position stand : protéines et exercice."),
        s("Helms et al. (2014)", "Protéines en période de déficit calorique chez les sportifs."),
        s("Garthe et al. (2011)", "Vitesse de perte de poids et préservation de la masse maigre."),
        s("Tanaka et al. (2001)", "Fréquence cardiaque maximale prédite selon l'âge."),
        s("Helgerud et al. (2007)", "Intervalles 4×4 min et VO2max."),
        s("Seiler (2010)", "Distribution de l'intensité chez les athlètes d'endurance."),
        s("Ashwell et al. (2012)", "Rapport tour de taille / taille et risque cardio-métabolique."),
        s("Bauer et al. (2013)", "PROT-AGE : besoins protéiques après 65 ans."),
        s("PAR-Q+ (2023)", "Questionnaire de préparation à l'activité physique."),
    ]
}

pub fn build(p: &Profile) -> Report {
    let metrics = health::compute(p);
    let plan = program::generate(p);
    Report {
        alerts: alerts(p, &metrics),
        services: services(p, &metrics),
        sources: sources(),
        metrics,
        plan,
    }
}
