//! Persistance : un fichier JSON `musclo.json`.
//!
//! - Par défaut, il est rangé dans le dossier de données de l'app (local).
//! - Si la synchronisation est activée, il est rangé dans un dossier synchronisé :
//!   iCloud Drive (macOS, ou Windows avec « iCloud pour Windows ») ou n'importe quel
//!   dossier choisi (Dropbox, OneDrive, Nextcloud, Syncthing…). C'est le client de
//!   synchronisation du système qui transporte le fichier d'un ordinateur à l'autre :
//!   aucune donnée ne passe par un serveur de Musclo.
//!
//! Les réglages propres à cet ordinateur (dossier de synchro, écran d'accueil déjà vu)
//! restent dans `settings.json`, jamais synchronisé.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::models::AppData;

pub const DATA_FILE: &str = "musclo.json";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// Dossier synchronisé contenant `musclo.json` (None = stockage local).
    #[serde(default)]
    pub sync_dir: Option<String>,
    /// L'animation de bienvenue a déjà été montrée sur cet ordinateur.
    #[serde(default)]
    pub welcome_seen: bool,
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Réglages locaux
// ---------------------------------------------------------------------------

fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

pub fn local_data_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(DATA_FILE))
}

pub fn load_settings(app: &AppHandle) -> Result<Settings, String> {
    let path = config_dir(app)?.join("settings.json");
    if !path.exists() {
        return Ok(Settings::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    // Des réglages corrompus ne doivent jamais bloquer l'app : on repart des valeurs par défaut.
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

pub fn save_settings(app: &AppHandle, s: &Settings) -> Result<(), String> {
    let path = config_dir(app)?.join("settings.json");
    write_atomic(&path, &serde_json::to_string_pretty(s).map_err(|e| e.to_string())?)
}

/// Chemin du fichier de données actuellement utilisé.
pub fn data_path(app: &AppHandle) -> Result<PathBuf, String> {
    match load_settings(app)?.sync_dir {
        // Si le dossier synchronisé a disparu (iCloud déconnecté, disque absent…), on refuse
        // plutôt que de repartir d'un fichier vide qui écraserait les données au prochain enregistrement.
        Some(dir) if !Path::new(&dir).is_dir() => Err(format!(
            "Dossier de synchronisation introuvable : {dir}. Vérifie iCloud Drive (ou le dossier choisi) ou désactive la synchro dans Réglages."
        )),
        Some(dir) => Ok(PathBuf::from(dir).join(DATA_FILE)),
        None => local_data_path(app),
    }
}

// ---------------------------------------------------------------------------
// Lecture / écriture
// ---------------------------------------------------------------------------

fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Impossible de créer {} : {e}", parent.display()))?;
    }
    // Écriture atomique : fichier temporaire puis renommage.
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, contents).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// iCloud remplace parfois un fichier non téléchargé par `.musclo.json.icloud`.
fn icloud_placeholder(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    let p = path.with_file_name(format!(".{name}.icloud"));
    p.exists().then_some(p)
}

pub fn load_from(path: &Path) -> Result<AppData, String> {
    if !path.exists() {
        if icloud_placeholder(path).is_some() {
            #[cfg(target_os = "macos")]
            let _ = std::process::Command::new("brctl").arg("download").arg(path).spawn();
            return Err("Le fichier Musclo est en cours de téléchargement depuis iCloud. Réessaie dans quelques secondes.".into());
        }
        return Ok(AppData::default());
    }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("Fichier de données illisible ({}) : {e}", path.display()))
}

pub fn save_to(path: &Path, data: &mut AppData) -> Result<(), String> {
    data.updated_at = now_ms().max(data.updated_at + 1);
    write_atomic(path, &serde_json::to_string_pretty(data).map_err(|e| e.to_string())?)
}

pub fn load(app: &AppHandle) -> Result<AppData, String> {
    load_from(&data_path(app)?)
}

pub fn save(app: &AppHandle, data: &mut AppData) -> Result<(), String> {
    save_to(&data_path(app)?, data)
}

// ---------------------------------------------------------------------------
// Synchronisation
// ---------------------------------------------------------------------------

/// Dossier « Musclo » dans iCloud Drive, si iCloud Drive est présent sur cet ordinateur.
pub fn icloud_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)?;
    let candidates: &[&str] = if cfg!(target_os = "macos") {
        &["Library/Mobile Documents/com~apple~CloudDocs"]
    } else if cfg!(target_os = "windows") {
        &["iCloudDrive", "iCloud Drive"]
    } else {
        &[]
    };
    candidates.iter().map(|c| home.join(c)).find(|p| p.is_dir()).map(|p| p.join("Musclo"))
}

/// Fusionne deux jeux de données (activation de la synchro sur un 2e ordinateur).
///
/// - Séances : union par identifiant ; en cas de doublon, la plus récemment modifiée gagne.
/// - Pesées : union par date ; en cas de doublon, celle du fichier le plus récent gagne.
/// - Profil : celui du fichier le plus récent (ou le seul présent).
pub fn merge(a: AppData, b: AppData) -> AppData {
    let (newer, older) = if a.updated_at >= b.updated_at { (a, b) } else { (b, a) };

    let mut weights = BTreeMap::new();
    for w in older.weights.into_iter().chain(newer.weights) {
        weights.insert(w.date.clone(), w);
    }

    let mut workouts: BTreeMap<String, crate::models::WorkoutLog> = BTreeMap::new();
    for w in older.workouts.into_iter().chain(newer.workouts) {
        match workouts.get(&w.id) {
            Some(existing) if existing.updated_at > w.updated_at => {}
            _ => {
                workouts.insert(w.id.clone(), w);
            }
        }
    }
    let mut workouts: Vec<_> = workouts.into_values().collect();
    workouts.sort_by(|x, y| x.date.cmp(&y.date).then(x.id.cmp(&y.id)));

    let weights: Vec<_> = weights.into_values().collect();
    let mut profile = newer.profile.or(older.profile);
    if let (Some(p), Some(last)) = (profile.as_mut(), weights.last()) {
        p.weight_kg = last.weight_kg;
    }
    AppData { profile, weights, workouts, updated_at: newer.updated_at.max(older.updated_at) }
}

/// Active la synchronisation vers `dir` : fusionne les données locales et celles
/// déjà présentes dans le dossier, écrit le résultat dans le dossier et mémorise le choix.
pub fn enable_sync(app: &AppHandle, dir: PathBuf) -> Result<AppData, String> {
    let current = load(app)?;
    let remote_path = dir.join(DATA_FILE);
    let remote = load_from(&remote_path)?;
    let mut merged = merge(current, remote);
    save_to(&remote_path, &mut merged)?;
    let mut s = load_settings(app)?;
    s.sync_dir = Some(dir.to_string_lossy().into_owned());
    save_settings(app, &s)?;
    Ok(merged)
}

/// Désactive la synchro : copie les données actuelles en local (le fichier du dossier
/// synchronisé n'est pas supprimé, les autres ordinateurs continuent de l'utiliser).
pub fn disable_sync(app: &AppHandle) -> Result<AppData, String> {
    let mut data = load(app)?;
    save_to(&local_data_path(app)?, &mut data)?;
    let mut s = load_settings(app)?;
    s.sync_dir = None;
    save_settings(app, &s)?;
    Ok(data)
}

pub fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
        && matches!(s[5..7].parse::<u8>(), Ok(1..=12))
        && matches!(s[8..10].parse::<u8>(), Ok(1..=31))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{WeightEntry, WorkoutKind, WorkoutLog};

    #[test]
    fn iso_dates() {
        assert!(is_iso_date("2026-12-07"));
        assert!(!is_iso_date("2026-13-07"));
        assert!(!is_iso_date("07/12/2026"));
        assert!(!is_iso_date("2026-1-07"));
    }

    fn workout(id: &str, updated_at: i64, title: &str) -> WorkoutLog {
        WorkoutLog {
            id: id.into(),
            date: "2026-12-01".into(),
            title: title.into(),
            kind: WorkoutKind::Strength,
            duration_min: 45,
            rpe: 7,
            distance_km: None,
            exercises: vec![],
            notes: String::new(),
            updated_at,
        }
    }

    #[test]
    fn merge_unions_and_prefers_newest() {
        let mac_a = AppData {
            weights: vec![WeightEntry { date: "2026-12-01".into(), weight_kg: 80.0 }],
            workouts: vec![workout("x", 10, "ancien"), workout("y", 5, "seulement A")],
            updated_at: 100,
            ..Default::default()
        };
        let mac_b = AppData {
            weights: vec![
                WeightEntry { date: "2026-12-01".into(), weight_kg: 79.0 },
                WeightEntry { date: "2026-12-03".into(), weight_kg: 78.5 },
            ],
            workouts: vec![workout("x", 20, "modifié"), workout("z", 1, "seulement B")],
            updated_at: 200,
            ..Default::default()
        };
        let m = merge(mac_a, mac_b);
        assert_eq!(m.workouts.len(), 3);
        assert_eq!(m.workouts.iter().find(|w| w.id == "x").unwrap().title, "modifié");
        assert_eq!(m.weights.len(), 2);
        assert_eq!(m.weights[0].weight_kg, 79.0); // fichier B plus récent
        assert_eq!(m.updated_at, 200);
    }

    #[test]
    fn save_and_load_roundtrip_in_folder() {
        let dir = std::env::temp_dir().join(format!("musclo-test-{}", now_ms()));
        let path = dir.join(DATA_FILE);
        let mut data = AppData { workouts: vec![workout("a", 1, "t")], ..Default::default() };
        save_to(&path, &mut data).unwrap();
        assert!(data.updated_at > 0);
        let back = load_from(&path).unwrap();
        assert_eq!(back.workouts, data.workouts);
        assert_eq!(back.updated_at, data.updated_at);
        // Fichier absent => données vides
        assert!(load_from(&dir.join("absent.json")).unwrap().workouts.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn old_files_without_workouts_still_load() {
        let raw = r#"{"profile":null,"weights":[{"date":"2026-12-01","weight_kg":70.0}]}"#;
        let d: AppData = serde_json::from_str(raw).unwrap();
        assert!(d.workouts.is_empty());
        assert_eq!(d.updated_at, 0);
    }
}
