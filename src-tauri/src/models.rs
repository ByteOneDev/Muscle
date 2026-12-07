use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Male,
    Female,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    Sedentary,
    Light,
    Moderate,
    Active,
    VeryActive,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    Fitness,
    WeightLoss,
    MuscleGain,
    Strength,
    Endurance,
    Mobility,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Beginner,
    Intermediate,
    Advanced,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Equipment {
    Gym,
    Dumbbells,
    Bodyweight,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Profile {
    #[serde(default)]
    pub name: String,
    pub sex: Sex,
    pub age: u32,
    pub height_cm: f64,
    pub weight_kg: f64,
    #[serde(default)]
    pub waist_cm: Option<f64>,
    #[serde(default)]
    pub target_weight_kg: Option<f64>,
    pub activity: Activity,
    pub goal: Goal,
    pub level: Level,
    pub days_per_week: u8,
    pub session_minutes: u32,
    pub equipment: Equipment,
    /// Réponses positives au questionnaire de santé (inspiré du PAR-Q+).
    #[serde(default)]
    pub health_flags: Vec<String>,
}

impl Profile {
    pub fn validate(&self) -> Result<(), String> {
        if !(16..=100).contains(&self.age) {
            return Err("L'âge doit être compris entre 16 et 100 ans.".into());
        }
        if !(100.0..=250.0).contains(&self.height_cm) {
            return Err("La taille doit être comprise entre 100 et 250 cm.".into());
        }
        if !(30.0..=300.0).contains(&self.weight_kg) {
            return Err("Le poids doit être compris entre 30 et 300 kg.".into());
        }
        if let Some(w) = self.waist_cm {
            if !(40.0..=250.0).contains(&w) {
                return Err("Le tour de taille doit être compris entre 40 et 250 cm.".into());
            }
        }
        if let Some(t) = self.target_weight_kg {
            if !(30.0..=300.0).contains(&t) {
                return Err("Le poids cible doit être compris entre 30 et 300 kg.".into());
            }
        }
        if !(2..=6).contains(&self.days_per_week) {
            return Err("Choisis entre 2 et 6 séances par semaine.".into());
        }
        if !(20..=120).contains(&self.session_minutes) {
            return Err("La durée de séance doit être comprise entre 20 et 120 minutes.".into());
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WeightEntry {
    /// Date ISO `AAAA-MM-JJ`.
    pub date: String,
    pub weight_kg: f64,
}

/// Type de séance : sert aux couleurs et au camembert des statistiques.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[serde(rename_all = "snake_case")]
pub enum WorkoutKind {
    Strength,
    Cardio,
    Mobility,
}

/// Groupes musculaires utilisés pour le graphique radar.
pub const MUSCLE_GROUPS: [&str; 8] = [
    "Pectoraux",
    "Dos",
    "Épaules",
    "Bras",
    "Jambes",
    "Fessiers",
    "Abdos & gainage",
    "Cardio",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ExerciseLog {
    pub name: String,
    /// Un des `MUSCLE_GROUPS`.
    pub muscle: String,
    pub sets: u32,
    pub reps: u32,
    /// Charge utilisée (facultative : poids du corps, cardio…).
    #[serde(default)]
    pub weight_kg: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WorkoutLog {
    pub id: String,
    /// Date ISO `AAAA-MM-JJ`.
    pub date: String,
    pub title: String,
    pub kind: WorkoutKind,
    pub duration_min: u32,
    /// Effort ressenti, échelle 1–10 (RPE).
    pub rpe: u8,
    #[serde(default)]
    pub distance_km: Option<f64>,
    #[serde(default)]
    pub exercises: Vec<ExerciseLog>,
    #[serde(default)]
    pub notes: String,
    /// Horodatage de dernière modification (ms) : sert à la fusion lors de la synchro.
    #[serde(default)]
    pub updated_at: i64,
}

impl WorkoutLog {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() || self.id.len() > 64 {
            return Err("Identifiant de séance invalide.".into());
        }
        if !crate::storage::is_iso_date(&self.date) {
            return Err("Date invalide (format attendu : AAAA-MM-JJ).".into());
        }
        if self.title.trim().is_empty() || self.title.chars().count() > 80 {
            return Err("Donne un titre à la séance (80 caractères max).".into());
        }
        if !(1..=600).contains(&self.duration_min) {
            return Err("La durée doit être comprise entre 1 et 600 minutes.".into());
        }
        if !(1..=10).contains(&self.rpe) {
            return Err("L'effort ressenti doit être compris entre 1 et 10.".into());
        }
        if let Some(d) = self.distance_km {
            if !(0.0..=500.0).contains(&d) {
                return Err("La distance doit être comprise entre 0 et 500 km.".into());
            }
        }
        if self.exercises.len() > 40 {
            return Err("40 exercices maximum par séance.".into());
        }
        for e in &self.exercises {
            if e.name.trim().is_empty() {
                return Err("Chaque exercice doit avoir un nom.".into());
            }
            if !MUSCLE_GROUPS.contains(&e.muscle.as_str()) {
                return Err(format!("Groupe musculaire inconnu : {}", e.muscle));
            }
            if e.sets > 50 || e.reps > 1000 {
                return Err(format!("Séries ou répétitions irréalistes pour « {} ».", e.name));
            }
            if let Some(w) = e.weight_kg {
                if !(0.0..=1000.0).contains(&w) {
                    return Err(format!("Charge invalide pour « {} ».", e.name));
                }
            }
        }
        if self.notes.chars().count() > 2000 {
            return Err("Les notes sont limitées à 2000 caractères.".into());
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct AppData {
    pub profile: Option<Profile>,
    #[serde(default)]
    pub weights: Vec<WeightEntry>,
    #[serde(default)]
    pub workouts: Vec<WorkoutLog>,
    /// Horodatage de la dernière écriture (ms) : permet de détecter qu'un autre
    /// appareil a modifié le fichier synchronisé et de départager les conflits.
    #[serde(default)]
    pub updated_at: i64,
}
