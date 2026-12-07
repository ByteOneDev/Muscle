//! Statistiques d'entraînement et gamification légère (XP, niveau, série, badges).
//!
//! Tout est calculé à partir de `AppData` et de la date du jour fournie par
//! l'interface (date locale de l'utilisateur), ce qui rend les calculs
//! déterministes et testables.

use std::collections::HashMap;

use serde::Serialize;

use crate::models::{AppData, WorkoutKind, WorkoutLog, MUSCLE_GROUPS};

// ---------------------------------------------------------------------------
// Dates (sans dépendance externe)
// ---------------------------------------------------------------------------

/// Nombre de jours depuis le 1970-01-01 (algorithme de H. Hinnant).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Convertit `AAAA-MM-JJ` en numéro de jour. `None` si la date est invalide.
pub fn parse_day(s: &str) -> Option<i64> {
    if !crate::storage::is_iso_date(s) {
        return None;
    }
    let y: i64 = s[0..4].parse().ok()?;
    let m: u32 = s[5..7].parse().ok()?;
    let d: u32 = s[8..10].parse().ok()?;
    let n = days_from_civil(y, m, d);
    // Rejette les dates impossibles (31 février…) qui « débordent ».
    (civil_from_days(n) == (y, m, d)).then_some(n)
}

pub fn format_day(n: i64) -> String {
    let (y, m, d) = civil_from_days(n);
    format!("{y:04}-{m:02}-{d:02}")
}

/// 0 = lundi … 6 = dimanche (le 1970-01-01 était un jeudi).
pub fn weekday(n: i64) -> usize {
    (n + 3).rem_euclid(7) as usize
}

pub fn week_start(n: i64) -> i64 {
    n - weekday(n) as i64
}

// ---------------------------------------------------------------------------
// Structures renvoyées à l'interface
// ---------------------------------------------------------------------------

#[derive(Serialize, Debug, Default)]
pub struct Totals {
    pub sessions: u32,
    pub minutes: u32,
    pub volume_kg: f64,
    pub distance_km: f64,
    pub avg_duration: f64,
    pub avg_rpe: f64,
    pub weigh_ins: u32,
}

#[derive(Serialize, Debug)]
pub struct Slice {
    pub key: String,
    pub label: String,
    pub minutes: u32,
    pub sessions: u32,
}

#[derive(Serialize, Debug)]
pub struct Axis {
    pub label: String,
    /// Séries sur les 28 derniers jours.
    pub current: u32,
    /// Séries sur les 28 jours précédents (comparaison).
    pub previous: u32,
}

#[derive(Serialize, Debug)]
pub struct WeekBar {
    pub week_start: String,
    pub minutes: u32,
    pub sessions: u32,
}

#[derive(Serialize, Debug)]
pub struct DayCell {
    pub date: String,
    pub minutes: u32,
    pub future: bool,
}

#[derive(Serialize, Debug)]
pub struct SessionPoint {
    pub date: String,
    pub title: String,
    pub duration_min: u32,
    pub rpe: u8,
}

#[derive(Serialize, Debug, Clone)]
pub struct Record {
    pub exercise: String,
    pub weight_kg: f64,
    pub reps: u32,
    pub date: String,
}

#[derive(Serialize, Debug)]
pub struct Badge {
    pub id: &'static str,
    pub icon: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub earned: bool,
}

#[derive(Serialize, Debug)]
pub struct Game {
    pub xp: u32,
    pub level: u32,
    /// XP au début du niveau courant et au niveau suivant.
    pub level_floor: u32,
    pub level_ceil: u32,
    pub streak_weeks: u32,
    pub best_streak_weeks: u32,
    pub week_sessions: u32,
    pub week_goal: u32,
    pub badges: Vec<Badge>,
}

#[derive(Serialize, Debug)]
pub struct Stats {
    pub today: String,
    pub totals: Totals,
    pub by_kind: Vec<Slice>,
    pub muscles: Vec<Axis>,
    pub weekly: Vec<WeekBar>,
    pub weekday_sessions: [u32; 7],
    pub calendar: Vec<DayCell>,
    pub recent: Vec<SessionPoint>,
    pub records: Vec<Record>,
    pub least_trained: Option<String>,
    pub game: Game,
}

// ---------------------------------------------------------------------------
// Gamification
// ---------------------------------------------------------------------------

pub const XP_PER_WEIGH_IN: u32 = 5;
pub const XP_WEEK_GOAL_BONUS: u32 = 50;

/// XP d'une séance : 20 de base + 1 point par tranche de 2 minutes (plafonné à 2 h).
pub fn workout_xp(w: &WorkoutLog) -> u32 {
    20 + w.duration_min.min(120) / 2
}

/// XP total nécessaire pour atteindre le niveau `level` (niveau 1 = 0 XP).
/// Paliers : 100, 300, 600, 1000… (chaque niveau demande 100 XP de plus que le précédent).
pub fn xp_for_level(level: u32) -> u32 {
    let n = level.saturating_sub(1);
    50 * n * (n + 1)
}

pub fn level_for_xp(xp: u32) -> u32 {
    let mut level = 1;
    while xp_for_level(level + 1) <= xp {
        level += 1;
    }
    level
}

fn kind_key(k: WorkoutKind) -> (&'static str, &'static str) {
    match k {
        WorkoutKind::Strength => ("strength", "Musculation"),
        WorkoutKind::Cardio => ("cardio", "Cardio"),
        WorkoutKind::Mobility => ("mobility", "Mobilité"),
    }
}

/// Séries consécutives de semaines (ISO, lundi) contenant au moins une séance.
/// Renvoie (série en cours, meilleure série). La série en cours reste active
/// tant que la semaine précédente est remplie, même si la semaine actuelle ne l'est pas encore.
fn streaks(weeks_with_sessions: &[i64], this_week: i64) -> (u32, u32) {
    let mut weeks: Vec<i64> = weeks_with_sessions.to_vec();
    weeks.sort_unstable();
    weeks.dedup();
    let mut best = 0;
    let mut run = 0;
    let mut prev: Option<i64> = None;
    for &w in &weeks {
        run = if prev == Some(w - 7) { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(w);
    }
    let has = |w: i64| weeks.binary_search(&w).is_ok();
    let mut current = 0;
    let mut w = if has(this_week) { this_week } else { this_week - 7 };
    while has(w) {
        current += 1;
        w -= 7;
    }
    (current, best)
}

// ---------------------------------------------------------------------------
// Calcul principal
// ---------------------------------------------------------------------------

pub fn compute(data: &AppData, today: &str) -> Result<Stats, String> {
    let today_n = parse_day(today).ok_or("Date du jour invalide.")?;
    let this_week = week_start(today_n);

    // Séances valides et passées/présentes, triées par date.
    let mut workouts: Vec<(i64, &WorkoutLog)> = data
        .workouts
        .iter()
        .filter_map(|w| parse_day(&w.date).map(|d| (d, w)))
        .collect();
    workouts.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.id.cmp(&b.1.id)));

    // --- Totaux ---
    let mut t = Totals { weigh_ins: data.weights.len() as u32, ..Default::default() };
    let mut rpe_sum = 0u32;
    for (_, w) in &workouts {
        t.sessions += 1;
        t.minutes += w.duration_min;
        t.distance_km += w.distance_km.unwrap_or(0.0);
        rpe_sum += w.rpe as u32;
        for e in &w.exercises {
            t.volume_kg += e.sets as f64 * e.reps as f64 * e.weight_kg.unwrap_or(0.0);
        }
    }
    if t.sessions > 0 {
        t.avg_duration = t.minutes as f64 / t.sessions as f64;
        t.avg_rpe = rpe_sum as f64 / t.sessions as f64;
    }

    // --- Répartition par type (camembert) ---
    let by_kind = [WorkoutKind::Strength, WorkoutKind::Cardio, WorkoutKind::Mobility]
        .into_iter()
        .map(|k| {
            let (key, label) = kind_key(k);
            let list = workouts.iter().filter(|(_, w)| w.kind == k);
            Slice {
                key: key.into(),
                label: label.into(),
                minutes: list.clone().map(|(_, w)| w.duration_min).sum(),
                sessions: list.count() as u32,
            }
        })
        .collect();

    // --- Radar des groupes musculaires (28 j vs 28 j précédents) ---
    let mut cur: HashMap<&str, u32> = HashMap::new();
    let mut prev: HashMap<&str, u32> = HashMap::new();
    for (d, w) in &workouts {
        let age = today_n - d;
        let bucket = match age {
            0..=27 => &mut cur,
            28..=55 => &mut prev,
            _ => continue,
        };
        if w.kind == WorkoutKind::Cardio && w.exercises.is_empty() {
            // Une séance de cardio sans détail compte pour 1 « série » de cardio par tranche de 10 min.
            *bucket.entry("Cardio").or_default() += (w.duration_min / 10).max(1);
        }
        for e in &w.exercises {
            if let Some(g) = MUSCLE_GROUPS.iter().find(|g| **g == e.muscle) {
                let sets = if *g == "Cardio" { e.sets.max(1) } else { e.sets };
                *bucket.entry(g).or_default() += sets;
            }
        }
    }
    let muscles: Vec<Axis> = MUSCLE_GROUPS
        .iter()
        .map(|g| Axis {
            label: g.to_string(),
            current: *cur.get(g).unwrap_or(&0),
            previous: *prev.get(g).unwrap_or(&0),
        })
        .collect();
    let least_trained = if cur.values().any(|v| *v > 0) {
        muscles
            .iter()
            .filter(|a| a.label != "Cardio")
            .min_by_key(|a| a.current)
            .map(|a| a.label.clone())
    } else {
        None
    };

    // --- Minutes par semaine (12 dernières semaines, histogramme) ---
    let weekly: Vec<WeekBar> = (0..12)
        .rev()
        .map(|i| {
            let ws = this_week - 7 * i;
            let list = workouts.iter().filter(|(d, _)| week_start(*d) == ws);
            WeekBar {
                week_start: format_day(ws),
                minutes: list.clone().map(|(_, w)| w.duration_min).sum(),
                sessions: list.count() as u32,
            }
        })
        .collect();

    // --- Jours de la semaine ---
    let mut weekday_sessions = [0u32; 7];
    for (d, _) in &workouts {
        weekday_sessions[weekday(*d)] += 1;
    }

    // --- Calendrier de régularité : 12 semaines complètes (lundi → dimanche) ---
    let cal_start = this_week - 7 * 11;
    let mut per_day: HashMap<i64, u32> = HashMap::new();
    for (d, w) in &workouts {
        *per_day.entry(*d).or_default() += w.duration_min;
    }
    let calendar = (cal_start..cal_start + 84)
        .map(|d| DayCell {
            date: format_day(d),
            minutes: *per_day.get(&d).unwrap_or(&0),
            future: d > today_n,
        })
        .collect();

    // --- 20 dernières séances (courbe durée / effort) ---
    let recent = workouts
        .iter()
        .rev()
        .take(20)
        .rev()
        .map(|(_, w)| SessionPoint {
            date: w.date.clone(),
            title: w.title.clone(),
            duration_min: w.duration_min,
            rpe: w.rpe,
        })
        .collect();

    // --- Records personnels (charge max par exercice) ---
    let mut best: HashMap<String, Record> = HashMap::new();
    let mut improvements = 0u32;
    for (_, w) in &workouts {
        for e in &w.exercises {
            let Some(kg) = e.weight_kg.filter(|k| *k > 0.0 && e.reps > 0) else { continue };
            let key = e.name.trim().to_lowercase();
            match best.get(&key) {
                Some(r) if kg <= r.weight_kg => {}
                existing => {
                    if existing.is_some() {
                        improvements += 1;
                    }
                    best.insert(
                        key,
                        Record { exercise: e.name.trim().to_string(), weight_kg: kg, reps: e.reps, date: w.date.clone() },
                    );
                }
            }
        }
    }
    let mut records: Vec<Record> = best.into_values().collect();
    records.sort_by(|a, b| b.date.cmp(&a.date).then(a.exercise.cmp(&b.exercise)));
    records.truncate(10);

    // --- Gamification ---
    let week_goal = data.profile.as_ref().map(|p| p.days_per_week as u32).unwrap_or(3);
    let mut sessions_per_week: HashMap<i64, u32> = HashMap::new();
    for (d, _) in &workouts {
        *sessions_per_week.entry(week_start(*d)).or_default() += 1;
    }
    let goal_weeks = sessions_per_week.values().filter(|n| **n >= week_goal).count() as u32;
    let xp = workouts.iter().map(|(_, w)| workout_xp(w)).sum::<u32>()
        + XP_PER_WEIGH_IN * t.weigh_ins
        + XP_WEEK_GOAL_BONUS * goal_weeks;
    let level = level_for_xp(xp);
    let weeks: Vec<i64> = sessions_per_week.keys().copied().collect();
    let (streak_weeks, best_streak_weeks) = streaks(&weeks, this_week);
    let hours = t.minutes / 60;
    let kinds_done = [WorkoutKind::Strength, WorkoutKind::Cardio, WorkoutKind::Mobility]
        .iter()
        .all(|k| workouts.iter().any(|(_, w)| w.kind == *k));

    let badge = |id, icon, label, description, earned| Badge { id, icon, label, description, earned };
    let badges = vec![
        badge("first", "🌱", "Premier pas", "Enregistrer une première séance", t.sessions >= 1),
        badge("s10", "🔟", "Régulier", "10 séances enregistrées", t.sessions >= 10),
        badge("s50", "🏅", "Assidu", "50 séances enregistrées", t.sessions >= 50),
        badge("s100", "🏆", "Centurion", "100 séances enregistrées", t.sessions >= 100),
        badge("h10", "⏱️", "10 heures", "10 heures d'entraînement cumulées", hours >= 10),
        badge("h50", "⌛", "50 heures", "50 heures d'entraînement cumulées", hours >= 50),
        badge("streak4", "🔥", "Un mois tenu", "4 semaines d'affilée avec au moins une séance", best_streak_weeks >= 4),
        badge("streak12", "💎", "Trimestre solide", "12 semaines d'affilée avec au moins une séance", best_streak_weeks >= 12),
        badge("pr", "📈", "Record battu", "Dépasser sa charge maximale sur un exercice", improvements >= 1),
        badge("all", "🧭", "Polyvalent", "Faire de la musculation, du cardio et de la mobilité", kinds_done),
        badge("weigh10", "⚖️", "Suivi sérieux", "10 pesées enregistrées", t.weigh_ins >= 10),
    ];

    Ok(Stats {
        today: format_day(today_n),
        totals: t,
        by_kind,
        muscles,
        weekly,
        weekday_sessions,
        calendar,
        recent,
        records,
        least_trained,
        game: Game {
            xp,
            level,
            level_floor: xp_for_level(level),
            level_ceil: xp_for_level(level + 1),
            streak_weeks,
            best_streak_weeks,
            week_sessions: *sessions_per_week.get(&this_week).unwrap_or(&0),
            week_goal,
            badges,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ExerciseLog, WeightEntry};

    fn w(id: &str, date: &str, kind: WorkoutKind, min: u32, ex: Vec<ExerciseLog>) -> WorkoutLog {
        WorkoutLog {
            id: id.into(),
            date: date.into(),
            title: "Séance".into(),
            kind,
            duration_min: min,
            rpe: 6,
            distance_km: None,
            exercises: ex,
            notes: String::new(),
            updated_at: 0,
        }
    }

    fn ex(name: &str, muscle: &str, sets: u32, reps: u32, kg: Option<f64>) -> ExerciseLog {
        ExerciseLog { name: name.into(), muscle: muscle.into(), sets, reps, weight_kg: kg }
    }

    #[test]
    fn date_roundtrip_and_weekday() {
        for s in ["1970-01-01", "2000-02-29", "2026-12-07", "2024-12-31"] {
            assert_eq!(format_day(parse_day(s).unwrap()), s);
        }
        assert_eq!(weekday(parse_day("2026-12-07").unwrap()), 0); // lundi
        assert_eq!(weekday(parse_day("2026-12-13").unwrap()), 6); // dimanche
        assert_eq!(parse_day("2026-02-30"), None);
        assert_eq!(week_start(parse_day("2026-12-10").unwrap()), parse_day("2026-12-07").unwrap());
    }

    #[test]
    fn levels() {
        assert_eq!(xp_for_level(1), 0);
        assert_eq!(xp_for_level(2), 100);
        assert_eq!(xp_for_level(3), 300);
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(99), 1);
        assert_eq!(level_for_xp(100), 2);
        assert_eq!(level_for_xp(1000), 5);
    }

    #[test]
    fn empty_data_is_fine() {
        let s = compute(&AppData::default(), "2026-12-07").unwrap();
        assert_eq!(s.totals.sessions, 0);
        assert_eq!(s.game.level, 1);
        assert_eq!(s.calendar.len(), 84);
        assert_eq!(s.weekly.len(), 12);
        assert!(s.least_trained.is_none());
        assert!(s.game.badges.iter().all(|b| !b.earned));
    }

    #[test]
    fn totals_volume_records_and_badges() {
        let data = AppData {
            workouts: vec![
                w("a", "2026-11-23", WorkoutKind::Strength, 60, vec![ex("Squat", "Jambes", 3, 10, Some(60.0))]),
                w("b", "2026-11-30", WorkoutKind::Strength, 50, vec![ex("squat ", "Jambes", 3, 8, Some(70.0))]),
                w("c", "2026-12-07", WorkoutKind::Cardio, 30, vec![]),
                w("d", "2026-12-08", WorkoutKind::Mobility, 20, vec![]),
            ],
            weights: vec![WeightEntry { date: "2026-12-01".into(), weight_kg: 70.0 }],
            ..Default::default()
        };
        let s = compute(&data, "2026-12-08").unwrap();
        assert_eq!(s.totals.sessions, 4);
        assert_eq!(s.totals.minutes, 160);
        assert!((s.totals.volume_kg - (1800.0 + 1680.0)).abs() < 1e-9);
        assert_eq!(s.records.len(), 1);
        assert_eq!(s.records[0].weight_kg, 70.0);
        let earned = |id: &str| s.game.badges.iter().find(|b| b.id == id).unwrap().earned;
        assert!(earned("first") && earned("pr") && earned("all"));
        assert!(!earned("s10"));
        // 3 semaines consécutives : 23/11, 30/11, 07/12.
        assert_eq!(s.game.streak_weeks, 3);
        assert_eq!(s.game.week_sessions, 2);
        // XP : (20+30)+(20+25)+(20+15)+(20+10) + 5 (pesée) ; objectif 3/sem jamais atteint.
        assert_eq!(s.game.xp, 50 + 45 + 35 + 30 + 5);
        // Camembert
        let strength = s.by_kind.iter().find(|k| k.key == "strength").unwrap();
        assert_eq!((strength.minutes, strength.sessions), (110, 2));
        // Radar : 6 séries de jambes dans les 28 derniers jours, cardio compté.
        let legs = s.muscles.iter().find(|a| a.label == "Jambes").unwrap();
        assert_eq!(legs.current, 6);
        assert_eq!(s.muscles.iter().find(|a| a.label == "Cardio").unwrap().current, 3);
        assert_eq!(s.least_trained.as_deref(), Some("Pectoraux"));
    }

    #[test]
    fn streak_survives_until_week_is_over() {
        let ws = |d: &str| week_start(parse_day(d).unwrap());
        let weeks = vec![ws("2026-11-16"), ws("2026-11-23"), ws("2026-11-30")];
        // On est le mardi 8/12, pas encore de séance cette semaine : la série continue.
        assert_eq!(streaks(&weeks, ws("2026-12-08")), (3, 3));
        // Une semaine entière manquée : série cassée.
        assert_eq!(streaks(&weeks, ws("2026-12-15")), (0, 3));
    }

    #[test]
    fn week_goal_bonus() {
        let mut data = AppData::default();
        for (i, d) in ["2026-12-07", "2026-12-08", "2026-12-09"].iter().enumerate() {
            data.workouts.push(w(&i.to_string(), d, WorkoutKind::Cardio, 40, vec![]));
        }
        let s = compute(&data, "2026-12-09").unwrap();
        assert_eq!(s.game.xp, 3 * 40 + XP_WEEK_GOAL_BONUS);
        assert_eq!(s.game.week_sessions, 3);
    }
}
