//! Génération du programme hebdomadaire.
//!
//! Principes appliqués :
//! - OMS (2020) : 150–300 min/sem d'activité modérée + renforcement ≥ 2 j/sem,
//!   équilibre en plus après 65 ans.
//! - Hypertrophie : ≥ 10 séries/muscle/semaine (Schoenfeld et al., 2017),
//!   chaque muscle ≥ 2×/semaine (Schoenfeld et al., 2016), 6–30 reps proches de
//!   l'échec (Schoenfeld et al., 2017).
//! - Force : charges lourdes, 1–6 reps, repos longs (ACSM, 2009).
//! - Perte de poids : > 250 min/sem d'activité + musculation pour préserver la
//!   masse maigre (ACSM, Donnelly et al., 2009).
//! - Endurance : distribution polarisée ~80 % facile / 20 % intense (Seiler,
//!   2010), intervalles 4×4 min (Helgerud et al., 2007).

use serde::Serialize;

use crate::models::{Equipment, Goal, Level, Profile};

#[derive(Serialize, Clone, Debug)]
pub struct Exercise {
    pub name: String,
    pub sets: String,
    pub reps: String,
    pub rest: String,
    pub notes: String,
    /// Groupe musculaire principal (voir `models::MUSCLE_GROUPS`).
    pub muscle: String,
    /// Description pas à pas de l'exécution.
    pub how_to: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Session {
    pub day: String,
    pub title: String,
    pub kind: String,
    pub duration_min: u32,
    pub warmup: String,
    pub exercises: Vec<Exercise>,
    pub cooldown: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Plan {
    pub summary: String,
    pub weekly_cardio_target: String,
    pub intensity_guide: String,
    pub sessions: Vec<Session>,
    pub progression: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    FullBodyA,
    FullBodyB,
    FullBodyC,
    Upper,
    Lower,
    Push,
    Pull,
    Legs,
    CardioEasy,
    CardioIntervals,
    CardioLong,
    MobilityBalance,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pattern {
    Squat,
    Hinge,
    Lunge,
    HipThrust,
    LegCurl,
    PushH,
    PushIncline,
    PushV,
    PullH,
    PullV,
    Lateral,
    RearDelt,
    Biceps,
    Triceps,
    Calves,
    Core,
    Carry,
    Balance,
}

fn exercise_name(p: Pattern, e: Equipment) -> &'static str {
    use Equipment::*;
    use Pattern::*;
    match (p, e) {
        (Squat, Gym) => "Squat barre (ou presse à cuisses)",
        (Squat, Dumbbells) => "Goblet squat haltère",
        (Squat, Bodyweight) => "Squat au poids du corps (tempo lent 3 s)",
        (Hinge, Gym) => "Soulevé de terre roumain barre",
        (Hinge, Dumbbells) => "Soulevé de terre roumain haltères",
        (Hinge, Bodyweight) => "Good morning / soulevé de terre sur une jambe",
        (Lunge, Gym) | (Lunge, Dumbbells) => "Fentes arrière haltères",
        (Lunge, Bodyweight) => "Squat bulgare (pied arrière sur une chaise)",
        (HipThrust, Gym) => "Hip thrust barre",
        (HipThrust, Dumbbells) => "Hip thrust haltère",
        (HipThrust, Bodyweight) => "Pont fessier (une jambe si trop facile)",
        (LegCurl, Gym) => "Leg curl machine",
        (LegCurl, Dumbbells) => "Leg curl haltère allongé",
        (LegCurl, Bodyweight) => "Leg curl glissé au sol (serviette)",
        (PushH, Gym) => "Développé couché barre",
        (PushH, Dumbbells) => "Développé couché haltères (ou au sol)",
        (PushH, Bodyweight) => "Pompes (sur les genoux ou mains surélevées si besoin)",
        (PushIncline, Gym) | (PushIncline, Dumbbells) => "Développé incliné haltères",
        (PushIncline, Bodyweight) => "Pompes pieds surélevés",
        (PushV, Gym) => "Développé militaire barre",
        (PushV, Dumbbells) => "Développé épaules haltères assis",
        (PushV, Bodyweight) => "Pompes piquées (pike push-ups)",
        (PullH, Gym) => "Rowing barre ou tirage horizontal poulie",
        (PullH, Dumbbells) => "Rowing haltère un bras",
        (PullH, Bodyweight) => "Rowing inversé sous une table solide",
        (PullV, Gym) => "Tractions ou tirage vertical poulie",
        (PullV, Dumbbells) => "Pull-over haltère",
        (PullV, Bodyweight) => "Tractions (ou négatives lentes)",
        (Lateral, Gym) | (Lateral, Dumbbells) => "Élévations latérales haltères",
        (Lateral, Bodyweight) => "Y-T-W allongé sur le ventre",
        (RearDelt, Gym) => "Face pull poulie",
        (RearDelt, Dumbbells) => "Oiseau haltères",
        (RearDelt, Bodyweight) => "Superman avec rétraction des omoplates",
        (Biceps, Gym) | (Biceps, Dumbbells) => "Curl biceps haltères",
        (Biceps, Bodyweight) => "Curl serviette isométrique / chin-ups",
        (Triceps, Gym) => "Extensions triceps poulie haute",
        (Triceps, Dumbbells) => "Extensions triceps haltère au-dessus de la tête",
        (Triceps, Bodyweight) => "Dips sur une chaise",
        (Calves, Gym) | (Calves, Dumbbells) => "Mollets debout avec charge",
        (Calves, Bodyweight) => "Mollets sur une marche, une jambe",
        (Core, _) => "Gainage planche + planche latérale",
        (Carry, Bodyweight) => "Dead bug",
        (Carry, _) => "Marche du fermier (haltères lourds)",
        (Balance, _) => "Équilibre unipodal (yeux ouverts puis fermés)",
    }
}

fn muscle(p: Pattern) -> &'static str {
    use Pattern::*;
    match p {
        PushH | PushIncline => "Pectoraux",
        PullH | PullV | RearDelt => "Dos",
        PushV | Lateral => "Épaules",
        Biceps | Triceps => "Bras",
        Squat | Lunge | LegCurl | Calves => "Jambes",
        Hinge | HipThrust => "Fessiers",
        Core | Carry | Balance => "Abdos & gainage",
    }
}

/// Consignes d'exécution, valables quel que soit le matériel.
fn how_to(p: Pattern) -> &'static str {
    use Pattern::*;
    match p {
        Squat => "Pieds largeur d'épaules, pointes légèrement ouvertes. Inspire, gaine le ventre, descends en poussant les hanches en arrière et les genoux dans l'axe des pieds jusqu'à ce que les cuisses soient au moins parallèles au sol. Dos neutre, talons au sol. Remonte en poussant dans tout le pied et expire en haut.",
        Hinge => "Debout, genoux légèrement fléchis. Pousse les hanches loin en arrière en gardant le dos plat et la charge proche des jambes, jusqu'à sentir l'étirement des ischio-jambiers (mi-tibia environ). Remonte en serrant les fessiers, sans cambrer en haut.",
        Lunge => "Grand pas (arrière ou avant), buste droit. Descends jusqu'à ce que le genou arrière frôle le sol, genou avant au-dessus de la cheville. Pousse dans le talon avant pour remonter. Fais toutes les répétitions d'un côté puis change.",
        HipThrust => "Haut du dos contre un banc (ou au sol pour le pont), pieds à plat, tibias verticaux en haut du mouvement. Rentre le menton, pousse les hanches vers le plafond en serrant fort les fessiers, marque 1 s en haut sans cambrer les lombaires, redescends contrôlé.",
        LegCurl => "Allongé, ramène les talons vers les fessiers en contractant l'arrière des cuisses, sans décoller les hanches. Marque une pause en contraction puis redescends lentement (2–3 s).",
        PushH => "Omoplates serrées et basses, pieds ancrés. Descends la charge (ou la poitrine) de façon contrôlée vers le bas des pectoraux, coudes à ~45° du buste. Pousse fort en expirant jusqu'aux bras tendus, sans décoller les fessiers. Pour les pompes : corps gainé en planche du début à la fin.",
        PushIncline => "Banc incliné à 30° environ (ou pieds surélevés pour les pompes). Même technique que le développé couché : omoplates serrées, coudes à ~45°, descente contrôlée vers le haut de la poitrine, poussée vers le plafond.",
        PushV => "Gainage abdominal et fessiers serrés pour ne pas cambrer. Pousse la charge au-dessus de la tête jusqu'aux bras tendus, la tête passe légèrement en avant en fin de mouvement. Redescends au niveau du menton de façon contrôlée.",
        PullH => "Buste penché ou appuyé, dos plat. Tire la charge vers le bas des côtes en menant avec les coudes, serre les omoplates en fin de mouvement, puis redescends en contrôlant. Évite de tirer avec l'élan du buste.",
        PullV => "Prise un peu plus large que les épaules. Abaisse d'abord les épaules (loin des oreilles), puis tire les coudes vers les hanches jusqu'à amener le menton à la barre (ou la barre au haut de la poitrine). Redescends jusqu'aux bras presque tendus.",
        Lateral => "Debout, légère flexion des coudes. Monte les bras sur les côtés jusqu'à hauteur d'épaules, comme pour verser de l'eau d'une carafe. Pas d'élan : choisis une charge légère et redescends en 2–3 s.",
        RearDelt => "Buste penché ou face à la poulie. Écarte les bras en arrière en menant avec les coudes et en serrant le haut du dos ; pense « écarter la corde » pour le face pull. Mouvement lent et contrôlé.",
        Biceps => "Coudes collés au buste, poignets neutres. Monte la charge en fléchissant les coudes sans balancer le dos, serre en haut, redescends lentement jusqu'aux bras tendus.",
        Triceps => "Garde les coudes fixes et dirigés vers l'avant (ou le plafond). Tends complètement les bras en contractant l'arrière des bras, puis reviens lentement en sentant l'étirement.",
        Calves => "Avant du pied sur une marche ou au sol. Descends le talon au maximum pour étirer, pause 1 s, puis monte le plus haut possible sur la pointe et marque 1 s en haut.",
        Core => "Planche : avant-bras sous les épaules, corps aligné des talons à la tête, fessiers et abdos serrés, respiration calme. Planche latérale : appui sur un avant-bras, hanches hautes. Arrête-toi dès que le bassin s'affaisse.",
        Carry => "Marche du fermier : une charge lourde dans chaque main, épaules basses et en arrière, marche à petits pas réguliers en restant bien droit. Dead bug (au sol) : dos plaqué, étends le bras et la jambe opposés lentement en expirant, sans décoller les lombaires.",
        Balance => "Debout sur une jambe, genou légèrement fléchi, regard fixé sur un point. Tiens 30 s puis change de jambe. Progresse : yeux fermés, surface instable, ou en tournant la tête. Toujours près d'un appui.",
    }
}

fn patterns(k: Kind) -> &'static [Pattern] {
    use Pattern::*;
    match k {
        Kind::FullBodyA => &[Squat, PushH, PullV, HipThrust, Core],
        Kind::FullBodyB => &[Hinge, PushV, PullH, Lunge, Core],
        Kind::FullBodyC => &[Lunge, PushIncline, PullH, LegCurl, Carry],
        Kind::Upper => &[PushH, PullH, PushV, PullV, Lateral, Biceps, Triceps],
        Kind::Lower => &[Squat, Hinge, Lunge, LegCurl, Calves, Core],
        Kind::Push => &[PushH, PushV, PushIncline, Lateral, Triceps],
        Kind::Pull => &[PullV, PullH, RearDelt, Biceps, Carry],
        Kind::Legs => &[Squat, Hinge, Lunge, HipThrust, Calves, Core],
        Kind::MobilityBalance => &[Balance, Squat, HipThrust, PullH, Core],
        Kind::CardioEasy | Kind::CardioIntervals | Kind::CardioLong => &[],
    }
}

fn kind_title(k: Kind) -> (&'static str, &'static str) {
    match k {
        Kind::FullBodyA => ("Full body A", "strength"),
        Kind::FullBodyB => ("Full body B", "strength"),
        Kind::FullBodyC => ("Full body C", "strength"),
        Kind::Upper => ("Haut du corps", "strength"),
        Kind::Lower => ("Bas du corps", "strength"),
        Kind::Push => ("Poussée (pecs, épaules, triceps)", "strength"),
        Kind::Pull => ("Tirage (dos, biceps)", "strength"),
        Kind::Legs => ("Jambes", "strength"),
        Kind::CardioEasy => ("Cardio endurance fondamentale (zone 2)", "cardio"),
        Kind::CardioIntervals => ("Cardio fractionné", "cardio"),
        Kind::CardioLong => ("Sortie longue", "cardio"),
        Kind::MobilityBalance => ("Mobilité, équilibre & renforcement doux", "mobility"),
    }
}

fn schedule(goal: Goal, days: u8, level: Level) -> Vec<Kind> {
    use Kind::*;
    let mut s: Vec<Kind> = match (goal, days) {
        (Goal::MuscleGain, 2) => vec![FullBodyA, FullBodyB],
        (Goal::MuscleGain, 3) => vec![FullBodyA, FullBodyB, FullBodyC],
        (Goal::MuscleGain, 4) => vec![Upper, Lower, Upper, Lower],
        (Goal::MuscleGain, 5) => vec![Upper, Lower, Push, Pull, Legs],
        (Goal::MuscleGain, _) => vec![Push, Pull, Legs, Push, Pull, Legs],

        (Goal::Strength, 2) => vec![FullBodyA, FullBodyB],
        (Goal::Strength, 3) => vec![FullBodyA, FullBodyB, FullBodyC],
        (Goal::Strength, 4) => vec![Upper, Lower, Upper, Lower],
        (Goal::Strength, 5) => vec![Upper, Lower, MobilityBalance, Upper, Lower],
        (Goal::Strength, _) => vec![Upper, Lower, CardioEasy, Upper, Lower, MobilityBalance],

        (Goal::WeightLoss, 2) => vec![FullBodyA, FullBodyB],
        (Goal::WeightLoss, 3) => vec![FullBodyA, CardioEasy, FullBodyB],
        (Goal::WeightLoss, 4) => vec![FullBodyA, CardioEasy, FullBodyB, CardioEasy],
        (Goal::WeightLoss, 5) => vec![FullBodyA, CardioEasy, FullBodyB, CardioIntervals, FullBodyC],
        (Goal::WeightLoss, _) => vec![FullBodyA, CardioEasy, FullBodyB, CardioIntervals, FullBodyC, CardioLong],

        (Goal::Fitness, 2) => vec![FullBodyA, FullBodyB],
        (Goal::Fitness, 3) => vec![FullBodyA, CardioEasy, FullBodyB],
        (Goal::Fitness, 4) => vec![FullBodyA, CardioEasy, FullBodyB, MobilityBalance],
        (Goal::Fitness, 5) => vec![FullBodyA, CardioEasy, FullBodyB, CardioIntervals, MobilityBalance],
        (Goal::Fitness, _) => vec![FullBodyA, CardioEasy, FullBodyB, CardioIntervals, FullBodyC, MobilityBalance],

        (Goal::Endurance, 2) => vec![CardioIntervals, CardioLong],
        (Goal::Endurance, 3) => vec![CardioEasy, FullBodyA, CardioLong],
        (Goal::Endurance, 4) => vec![CardioIntervals, FullBodyA, CardioEasy, CardioLong],
        (Goal::Endurance, 5) => vec![CardioIntervals, FullBodyA, CardioEasy, FullBodyB, CardioLong],
        (Goal::Endurance, _) => vec![CardioEasy, CardioIntervals, FullBodyA, CardioEasy, FullBodyB, CardioLong],

        (Goal::Mobility, 2) => vec![FullBodyA, MobilityBalance],
        (Goal::Mobility, 3) => vec![FullBodyA, MobilityBalance, FullBodyB],
        (Goal::Mobility, 4) => vec![FullBodyA, CardioEasy, FullBodyB, MobilityBalance],
        (Goal::Mobility, 5) => vec![FullBodyA, CardioEasy, FullBodyB, MobilityBalance, CardioEasy],
        (Goal::Mobility, _) => vec![FullBodyA, CardioEasy, FullBodyB, MobilityBalance, CardioEasy, MobilityBalance],
    };
    // Pas de fractionné intense pour un débutant : on construit d'abord la base aérobie.
    if level == Level::Beginner || goal == Goal::Mobility {
        for k in s.iter_mut() {
            if *k == CardioIntervals {
                *k = CardioEasy;
            }
        }
    }
    s
}

fn day_names(days: u8) -> &'static [&'static str] {
    match days {
        2 => &["Lundi", "Jeudi"],
        3 => &["Lundi", "Mercredi", "Vendredi"],
        4 => &["Lundi", "Mardi", "Jeudi", "Vendredi"],
        5 => &["Lundi", "Mardi", "Mercredi", "Vendredi", "Samedi"],
        _ => &["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi"],
    }
}

struct Scheme {
    sets: &'static str,
    reps: &'static str,
    rest: &'static str,
}

/// Séries / répétitions / repos selon l'objectif, le niveau et le rang de
/// l'exercice dans la séance (les premiers sont les mouvements principaux).
fn scheme(goal: Goal, level: Level, main_lift: bool) -> Scheme {
    let sets_base = match level {
        Level::Beginner => "2–3",
        Level::Intermediate => "3",
        Level::Advanced => "3–4",
    };
    match goal {
        Goal::Strength if main_lift => Scheme {
            sets: match level {
                Level::Beginner => "3",
                Level::Intermediate => "4",
                Level::Advanced => "5",
            },
            reps: if level == Level::Beginner { "5–6" } else { "3–5" },
            rest: "2–3 min",
        },
        Goal::Strength => Scheme { sets: sets_base, reps: "8–10", rest: "90 s" },
        Goal::MuscleGain if main_lift => Scheme { sets: sets_base, reps: "6–10", rest: "2 min" },
        Goal::MuscleGain => Scheme { sets: sets_base, reps: "10–15", rest: "60–90 s" },
        Goal::WeightLoss => Scheme { sets: sets_base, reps: "10–15", rest: "45–75 s" },
        Goal::Endurance => Scheme { sets: "2–3", reps: "12–15", rest: "60 s" },
        Goal::Mobility => Scheme { sets: "2", reps: "10–12", rest: "60–90 s" },
        Goal::Fitness => Scheme { sets: sets_base, reps: "8–12", rest: "60–90 s" },
    }
}

fn effort_note(goal: Goal, level: Level) -> &'static str {
    match (goal, level) {
        (_, Level::Beginner) => "RIR 3 : garde ~3 répétitions en réserve, priorité à la technique",
        (Goal::Mobility, _) => "Mouvement contrôlé, sans douleur",
        (Goal::Strength, _) => "RIR 1–2 sur les séries principales",
        _ => "RIR 1–3 : termine à 1–3 reps de l'échec",
    }
}

fn max_exercises(minutes: u32) -> usize {
    match minutes {
        0..=30 => 3,
        31..=45 => 4,
        46..=60 => 5,
        61..=75 => 6,
        _ => 7,
    }
}

fn cardio_session(k: Kind, p: &Profile) -> Vec<Exercise> {
    let m = p.session_minutes;
    let ex = |name: &str, sets: &str, reps: &str, rest: &str, notes: &str, how: &str| Exercise {
        name: name.into(),
        sets: sets.into(),
        reps: reps.into(),
        rest: rest.into(),
        notes: notes.into(),
        muscle: "Cardio".into(),
        how_to: how.into(),
    };
    match k {
        Kind::CardioEasy => vec![ex(
            "Marche rapide, vélo, natation, rameur ou course lente",
            "1",
            &format!("{} min continues", m.saturating_sub(10).max(20)),
            "—",
            "Zone 2 : tu peux tenir une conversation. Effort 3–4/10.",
            "Choisis une activité sans douleur. Démarre très doucement, puis stabilise une allure où tu respires plus fort mais peux encore parler en phrases complètes. Si tu as un cardiofréquencemètre, reste dans ta zone 2 (voir rapport).",
        )],
        Kind::CardioIntervals => {
            if p.level == Level::Advanced || p.goal == Goal::Endurance {
                vec![ex(
                    "Intervalles 4×4 min (protocole norvégien)",
                    "4",
                    "4 min à 85–95 % FCmax",
                    "3 min de récupération active",
                    "Très efficace pour améliorer la VO2max (Helgerud et al., 2007).",
                    "Après 10 min d'échauffement, enchaîne 4 blocs de 4 min à un effort dur mais tenable (on ne peut dire que quelques mots), séparés de 3 min de trot ou pédalage léger. Le dernier bloc doit être aussi rapide que le premier : si tu ralentis, pars moins vite.",
                )]
            } else {
                vec![ex(
                    "Intervalles courts (vélo, rameur, course)",
                    "6–8",
                    "1 min soutenu (effort 7–8/10)",
                    "2 min facile",
                    "Échauffe-toi 10 min avant. Arrête si douleur thoracique ou malaise.",
                    "Après l'échauffement, alterne 1 min à effort soutenu (respiration rapide, parler devient difficile) et 2 min très faciles. Garde la même intensité sur toutes les répétitions.",
                )]
            }
        }
        Kind::CardioLong => vec![ex(
            if p.goal == Goal::Endurance { "Sortie longue (course, vélo, natation)" } else { "Longue marche / randonnée / vélo balade" },
            "1",
            &format!("{}–{} min", m.max(45), (m as f64 * 1.5).round() as u32),
            "—",
            "Allure très facile, zone 1–2. Augmente la durée de 10 % max par semaine.",
            "Allure très facile du début à la fin : tu dois pouvoir discuter. Emporte de l'eau au-delà d'une heure et une collation au-delà de 90 min.",
        )],
        _ => vec![],
    }
}

fn strength_session(k: Kind, p: &Profile) -> Vec<Exercise> {
    let pats = patterns(k);
    let limit = max_exercises(p.session_minutes).min(pats.len());
    let mut out: Vec<Exercise> = pats
        .iter()
        .take(limit)
        .enumerate()
        .map(|(i, &pat)| {
            let main = i < 2 && !matches!(pat, Pattern::Core | Pattern::Balance | Pattern::Carry);
            let sc = scheme(p.goal, p.level, main);
            let (reps, notes) = match pat {
                Pattern::Core => ("30–45 s".to_string(), "Corps aligné, respiration contrôlée".to_string()),
                Pattern::Carry if p.equipment == Equipment::Bodyweight => ("8–10 / côté".to_string(), "Lombaires plaquées au sol".to_string()),
                Pattern::Carry => ("30–40 m".to_string(), "Épaules basses, gainage serré".to_string()),
                Pattern::Balance => ("30 s / jambe".to_string(), "Près d'un mur ou d'une chaise pour la sécurité".to_string()),
                _ => (sc.reps.to_string(), effort_note(p.goal, p.level).to_string()),
            };
            Exercise {
                name: exercise_name(pat, p.equipment).to_string(),
                sets: sc.sets.to_string(),
                reps,
                rest: sc.rest.to_string(),
                notes,
                muscle: muscle(pat).to_string(),
                how_to: how_to(pat).to_string(),
            }
        })
        .collect();

    // Après 65 ans, l'OMS recommande de l'équilibre au moins 3 j/semaine.
    if p.age >= 65 && !pats.contains(&Pattern::Balance) {
        out.push(Exercise {
            name: exercise_name(Pattern::Balance, p.equipment).into(),
            sets: "2–3".into(),
            reps: "30 s / jambe".into(),
            rest: "30 s".into(),
            notes: "Prévention des chutes (OMS 2020)".into(),
            muscle: muscle(Pattern::Balance).into(),
            how_to: how_to(Pattern::Balance).into(),
        });
    }
    out
}

pub fn generate(p: &Profile) -> Plan {
    let kinds = schedule(p.goal, p.days_per_week, p.level);
    let names = day_names(p.days_per_week);

    let sessions: Vec<Session> = kinds
        .iter()
        .zip(names.iter())
        .map(|(&k, &day)| {
            let (title, kind) = kind_title(k);
            let is_cardio = kind == "cardio";
            let exercises = if is_cardio { cardio_session(k, p) } else { strength_session(k, p) };
            let warmup = if is_cardio {
                "5–10 min d'effort progressif très léger".to_string()
            } else {
                "5 min de cardio léger + mobilité articulaire, puis 1–2 séries d'échauffement légères sur le premier exercice".to_string()
            };
            let cooldown = if is_cardio {
                "5 min de retour au calme + étirements doux des jambes".to_string()
            } else if matches!(p.goal, Goal::WeightLoss | Goal::Fitness) && p.session_minutes <= 30 {
                "Astuce : enchaîne les exercices en circuit pour gagner du temps. 5 min de retour au calme.".to_string()
            } else {
                "5 min de retour au calme, respiration et étirements légers".to_string()
            };
            let duration_min = if k == Kind::CardioLong { (p.session_minutes as f64 * 1.25).round() as u32 } else { p.session_minutes };
            Session {
                day: day.into(),
                title: title.into(),
                kind: kind.into(),
                duration_min,
                warmup,
                exercises,
                cooldown,
            }
        })
        .collect();

    let cardio_minutes: u32 = sessions.iter().filter(|s| s.kind == "cardio").map(|s| s.duration_min).sum();

    let weekly_cardio_target = match p.goal {
        Goal::WeightLoss => format!(
            "Vise 250 min ou plus d'activité modérée par semaine (ACSM). Le programme en apporte ~{cardio_minutes} min : complète avec de la marche quotidienne (objectif 7 000–10 000 pas)."
        ),
        Goal::Endurance => format!(
            "~{cardio_minutes} min de cardio structuré/semaine, dont ~80 % en intensité facile et ~20 % intense (modèle polarisé)."
        ),
        _ => format!(
            "OMS : 150–300 min d'activité modérée ou 75–150 min intense par semaine. Le programme en apporte ~{cardio_minutes} min ; la marche du quotidien compte aussi."
        ),
    };

    let summary = match p.goal {
        Goal::Fitness => "Remise en forme : renforcement de tout le corps + cardio modéré, pour améliorer condition physique, santé cardio-vasculaire et énergie au quotidien.",
        Goal::WeightLoss => "Perte de poids : musculation pour conserver le muscle, cardio pour augmenter la dépense, le tout associé à un déficit calorique modéré (c'est l'alimentation qui fait l'essentiel de la perte).",
        Goal::MuscleGain => "Prise de masse musculaire : chaque muscle travaillé au moins 2×/semaine, 10 séries ou plus par groupe musculaire et par semaine, surplus calorique léger.",
        Goal::Strength => "Force : mouvements polyarticulaires lourds en petites séries, repos longs, accessoires pour l'équilibre musculaire.",
        Goal::Endurance => "Endurance : majorité de volume en zone facile, une séance intense, et 1–2 séances de renforcement pour prévenir les blessures et améliorer l'économie de course.",
        Goal::Mobility => "Santé & mobilité : renforcement doux, équilibre et cardio modéré pour garder autonomie et articulations en bonne santé.",
    }
    .to_string();

    let mut progression = vec![
        "Double progression : quand tu atteins le haut de la fourchette de répétitions sur toutes les séries, augmente la charge de 2,5–5 % (ou passe à une variante plus difficile).".to_string(),
        "Note tes charges et répétitions à chaque séance : la surcharge progressive est le moteur principal des progrès.".to_string(),
        "Dors 7 à 9 h par nuit : le sommeil conditionne récupération, appétit et performances.".to_string(),
    ];
    match p.level {
        Level::Beginner => progression.push(
            "Les 4 premières semaines, concentre-toi sur la technique ; des courbatures légères sont normales, une douleur articulaire ne l'est pas.".into(),
        ),
        _ => progression.push(
            "Toutes les 4 à 6 semaines, fais une semaine allégée (volume réduit de ~40 %) pour récupérer.".into(),
        ),
    }
    if matches!(p.goal, Goal::Endurance | Goal::WeightLoss | Goal::Fitness) {
        progression.push("Cardio : n'augmente pas le volume hebdomadaire de plus de ~10 % d'une semaine à l'autre.".into());
    }

    let intensity_guide = "RIR = répétitions en réserve (combien de reps tu pourrais encore faire). Échelle d'effort cardio : 3–4/10 = facile (on parle), 7–8/10 = soutenu, 9/10 = très dur.".to_string();

    Plan {
        summary,
        weekly_cardio_target,
        intensity_guide,
        sessions,
        progression,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;

    fn profile(goal: Goal, days: u8, level: Level) -> Profile {
        Profile {
            name: String::new(),
            sex: Sex::Female,
            age: 40,
            height_cm: 165.0,
            weight_kg: 62.0,
            waist_cm: None,
            target_weight_kg: None,
            activity: Activity::Light,
            goal,
            level,
            days_per_week: days,
            session_minutes: 45,
            equipment: Equipment::Dumbbells,
            health_flags: vec![],
        }
    }

    #[test]
    fn every_combination_produces_matching_sessions() {
        let goals = [Goal::Fitness, Goal::WeightLoss, Goal::MuscleGain, Goal::Strength, Goal::Endurance, Goal::Mobility];
        let levels = [Level::Beginner, Level::Intermediate, Level::Advanced];
        for g in goals {
            for l in levels {
                for d in 2..=6 {
                    let plan = generate(&profile(g, d, l));
                    assert_eq!(plan.sessions.len(), d as usize, "{g:?} {l:?} {d}");
                    for s in &plan.sessions {
                        assert!(!s.exercises.is_empty(), "{g:?} {l:?} {d} {}", s.title);
                    }
                }
            }
        }
    }

    #[test]
    fn every_exercise_has_description_and_known_muscle() {
        let goals = [Goal::Fitness, Goal::WeightLoss, Goal::MuscleGain, Goal::Strength, Goal::Endurance, Goal::Mobility];
        for g in goals {
            for eq in [Equipment::Gym, Equipment::Dumbbells, Equipment::Bodyweight] {
                let mut p = profile(g, 6, Level::Advanced);
                p.equipment = eq;
                p.session_minutes = 90;
                for s in generate(&p).sessions {
                    for e in s.exercises {
                        assert!(e.how_to.len() > 40, "{}", e.name);
                        assert!(MUSCLE_GROUPS.contains(&e.muscle.as_str()), "{}", e.muscle);
                    }
                }
            }
        }
    }

    #[test]
    fn beginners_get_no_intervals() {
        let plan = generate(&profile(Goal::WeightLoss, 6, Level::Beginner));
        assert!(plan.sessions.iter().all(|s| s.title != "Cardio fractionné"));
    }

    #[test]
    fn seniors_get_balance_work() {
        let mut p = profile(Goal::Fitness, 3, Level::Beginner);
        p.age = 70;
        let plan = generate(&p);
        let a = &plan.sessions[0];
        assert!(a.exercises.iter().any(|e| e.name.contains("Équilibre")));
    }
}
