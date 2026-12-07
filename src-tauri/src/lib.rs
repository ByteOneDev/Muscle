mod health;
mod models;
mod program;
mod report;
mod stats;
mod storage;

use std::path::PathBuf;

use models::{AppData, Profile, WeightEntry, WorkoutLog};
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

// ---------------------------------------------------------------------------
// Profil & pesées
// ---------------------------------------------------------------------------

#[tauri::command]
fn load_data(app: AppHandle) -> Result<AppData, String> {
    storage::load(&app)
}

#[tauri::command]
fn save_profile(app: AppHandle, profile: Profile) -> Result<AppData, String> {
    profile.validate()?;
    let mut data = storage::load(&app)?;
    data.profile = Some(profile);
    storage::save(&app, &mut data)?;
    Ok(data)
}

#[tauri::command]
fn add_weight(app: AppHandle, date: String, weight_kg: f64) -> Result<AppData, String> {
    if !storage::is_iso_date(&date) {
        return Err("Date invalide (format attendu : AAAA-MM-JJ).".into());
    }
    if !(30.0..=300.0).contains(&weight_kg) {
        return Err("Le poids doit être compris entre 30 et 300 kg.".into());
    }
    let mut data = storage::load(&app)?;
    data.weights.retain(|w| w.date != date);
    data.weights.push(WeightEntry { date, weight_kg });
    data.weights.sort_by(|a, b| a.date.cmp(&b.date));
    // Le profil suit toujours la dernière pesée.
    if let (Some(profile), Some(last)) = (data.profile.as_mut(), data.weights.last()) {
        profile.weight_kg = last.weight_kg;
    }
    storage::save(&app, &mut data)?;
    Ok(data)
}

#[tauri::command]
fn delete_weight(app: AppHandle, date: String) -> Result<AppData, String> {
    let mut data = storage::load(&app)?;
    data.weights.retain(|w| w.date != date);
    storage::save(&app, &mut data)?;
    Ok(data)
}

// ---------------------------------------------------------------------------
// Journal de séances & statistiques
// ---------------------------------------------------------------------------

/// Ajoute une séance, ou remplace celle qui a le même identifiant.
#[tauri::command]
fn save_workout(app: AppHandle, mut workout: WorkoutLog) -> Result<AppData, String> {
    workout.title = workout.title.trim().to_string();
    workout.validate()?;
    workout.updated_at = storage::now_ms();
    let mut data = storage::load(&app)?;
    data.workouts.retain(|w| w.id != workout.id);
    data.workouts.push(workout);
    data.workouts.sort_by(|a, b| a.date.cmp(&b.date).then(a.id.cmp(&b.id)));
    storage::save(&app, &mut data)?;
    Ok(data)
}

#[tauri::command]
fn delete_workout(app: AppHandle, id: String) -> Result<AppData, String> {
    let mut data = storage::load(&app)?;
    data.workouts.retain(|w| w.id != id);
    storage::save(&app, &mut data)?;
    Ok(data)
}

#[tauri::command]
fn get_stats(app: AppHandle, today: String) -> Result<stats::Stats, String> {
    stats::compute(&storage::load(&app)?, &today)
}

// ---------------------------------------------------------------------------
// Rapport
// ---------------------------------------------------------------------------

#[tauri::command]
fn generate_report(profile: Profile) -> Result<report::Report, String> {
    profile.validate()?;
    Ok(report::build(&profile))
}

#[tauri::command]
fn health_questions() -> Vec<(String, String)> {
    report::HEALTH_QUESTIONS
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[tauri::command]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Seuls les liens https sont autorisés.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Réglages & synchronisation
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct SyncStatus {
    /// `local`, `icloud` ou `folder`.
    mode: &'static str,
    data_path: String,
    icloud_available: bool,
    icloud_path: Option<String>,
    welcome_seen: bool,
    os: &'static str,
}

#[tauri::command]
fn sync_status(app: AppHandle) -> Result<SyncStatus, String> {
    let settings = storage::load_settings(&app)?;
    let icloud = storage::icloud_dir();
    let mode = match (&settings.sync_dir, &icloud) {
        (None, _) => "local",
        (Some(d), Some(i)) if std::path::Path::new(d) == i.as_path() => "icloud",
        (Some(_), _) => "folder",
    };
    let data_path = match &settings.sync_dir {
        Some(d) => PathBuf::from(d).join(storage::DATA_FILE),
        None => storage::local_data_path(&app)?,
    };
    Ok(SyncStatus {
        mode,
        data_path: data_path.to_string_lossy().into_owned(),
        icloud_available: icloud.is_some(),
        icloud_path: icloud.map(|p| p.to_string_lossy().into_owned()),
        welcome_seen: settings.welcome_seen,
        os: std::env::consts::OS,
    })
}

#[tauri::command]
fn enable_icloud_sync(app: AppHandle) -> Result<AppData, String> {
    let dir = storage::icloud_dir().ok_or("iCloud Drive n'a pas été trouvé sur cet ordinateur.")?;
    storage::enable_sync(&app, dir)
}

#[tauri::command]
fn enable_folder_sync(app: AppHandle, path: String) -> Result<AppData, String> {
    let dir = PathBuf::from(&path);
    if !dir.is_absolute() || !dir.is_dir() {
        return Err("Choisis un dossier existant.".into());
    }
    storage::enable_sync(&app, dir)
}

#[tauri::command]
fn disable_sync(app: AppHandle) -> Result<AppData, String> {
    storage::disable_sync(&app)
}

#[tauri::command]
fn mark_welcome_seen(app: AppHandle) -> Result<(), String> {
    let mut s = storage::load_settings(&app)?;
    s.welcome_seen = true;
    storage::save_settings(&app, &s)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            load_data,
            save_profile,
            add_weight,
            delete_weight,
            save_workout,
            delete_workout,
            get_stats,
            generate_report,
            health_questions,
            open_link,
            sync_status,
            enable_icloud_sync,
            enable_folder_sync,
            disable_sync,
            mark_welcome_seen
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Musclo");
}
