# Architecture

```
musclo/
├── src/                      Interface (HTML/CSS/JS sans framework ni dépendance)
│   ├── index.html            Vues : profil, rapport, séances, stats, poids, services, réglages, bienvenue
│   ├── main.js               Logique d'interface, graphiques SVG, animations
│   └── styles.css            Thème clair/sombre, palette des graphiques
├── src-tauri/                Cœur Rust (Tauri 2)
│   ├── src/lib.rs            Commandes exposées à l'interface
│   ├── src/models.rs         Profil, pesées, séances (+ validation)
│   ├── src/health.rs         IMC, métabolisme, calories, protéines, FC
│   ├── src/program.rs        Programme hebdomadaire + description des exercices
│   ├── src/report.rs         Alertes santé, services, sources
│   ├── src/stats.rs          Statistiques, XP, niveaux, séries, badges
│   ├── src/storage.rs        Fichier JSON, synchro iCloud / dossier, fusion
│   └── tauri.conf.json       Fenêtre, bundle (dmg, msi, nsis, deb, rpm, AppImage)
├── .github/workflows/        CI (tests 3 OS) et Release (installeurs 3 OS)
└── docs/                     Cette documentation
```

## Principes

- **Les calculs sont en Rust** (testés unitairement), l'interface ne fait que de l'affichage.
  Les statistiques reçoivent la date du jour *locale* depuis l'interface, ce qui les rend déterministes et testables.
- **Aucune dépendance front-end** : les graphiques sont des SVG générés à la main, les animations utilisent la Web Animations API.
  L'app fonctionne entièrement hors ligne.
- **Un seul fichier de données** (`musclo.json`), écrit de façon atomique (fichier temporaire + renommage),
  relu avant chaque modification : c'est ce qui rend la synchro par dossier fiable.
- **Compatibilité ascendante** : les nouveaux champs sont `#[serde(default)]`, un fichier de la v0.1 s'ouvre sans perte.

## Commandes Tauri

| Commande | Rôle |
|---|---|
| `load_data` | Lit `musclo.json` |
| `save_profile`, `add_weight`, `delete_weight` | Profil et pesées |
| `save_workout`, `delete_workout` | Journal de séances (ajout ou remplacement par `id`) |
| `get_stats(today)` | Statistiques et gamification |
| `generate_report`, `health_questions` | Rapport santé + programme |
| `sync_status`, `enable_icloud_sync`, `enable_folder_sync(path)`, `disable_sync` | Synchronisation |
| `mark_welcome_seen` | Animation de bienvenue montrée sur cet ordinateur |
| `open_link(url)` | Ouvre un lien https dans le navigateur |

## Modèle de données (`musclo.json`)

```jsonc
{
  "profile": { "sex": "male", "age": 32, "height_cm": 178, "goal": "muscle_gain", ... },
  "weights": [{ "date": "2026-12-01", "weight_kg": 78.0 }],
  "workouts": [{
    "id": "uuid", "date": "2026-12-07", "title": "Bas du corps",
    "kind": "strength",            // strength | cardio | mobility
    "duration_min": 55, "rpe": 8, "distance_km": null, "notes": "",
    "exercises": [{ "name": "Squat barre", "muscle": "Jambes", "sets": 4, "reps": 6, "weight_kg": 100.0 }],
    "updated_at": 1765100000000    // ms, sert à la fusion
  }],
  "updated_at": 1765100000000      // ms, détection des changements venant d'un autre appareil
}
```

Groupes musculaires : Pectoraux, Dos, Épaules, Bras, Jambes, Fessiers, Abdos & gainage, Cardio.

## Statistiques

| Indicateur | Calcul |
|---|---|
| Volume | Σ séries × répétitions × charge |
| Radar | Séries par groupe musculaire, 28 derniers jours vs 28 précédents. Une séance de cardio sans exercice détaillé compte 1 « série » de cardio par tranche de 10 min. |
| Minutes / semaine | Semaines ISO (lundi → dimanche), 12 dernières, comparées aux 150 min de l'OMS |
| Records | Charge maximale par exercice (nom insensible à la casse) |
| Groupe le moins travaillé | Minimum des séries sur 28 jours (hors cardio), affiché dans la séance suggérée |

## Palette des graphiques

Les trois types de séance utilisent trois teintes validées pour le daltonisme (ΔE ≥ 12 entre chaque paire,
en clair comme en sombre) : musculation `#00b894` / `#00a888`, cardio `#257de0` / `#338ced`,
mobilité `#f47230` / `#e76624`. Les graphiques affichent toujours une légende ou une infobulle :
la couleur n'est jamais la seule information.

## Formules et sources scientifiques

| Calcul | Référence |
|---|---|
| IMC et catégories | OMS |
| Métabolisme de base | Mifflin-St Jeor (1990), validée par Frankenfield et al. (2005) |
| Facteurs d'activité | FAO/OMS/UNU |
| FC max | Tanaka et al. (2001) : 208 − 0,7 × âge |
| Tour de taille / taille | Ashwell et al. (2012), seuil 0,5 |
| Protéines | ISSN (Jäger 2017), Morton et al. (2018), PROT-AGE (Bauer 2013) |
| Activité physique | OMS (2020) : 150–300 min/sem modérée + renforcement ≥ 2 j |
| Hypertrophie | Schoenfeld et al. (2016, 2017) : ≥ 10 séries/muscle/sem, 2×/sem |
| Force | ACSM (2009) |
| Perte de poids | ACSM, Donnelly et al. (2009) : > 250 min/sem |
| Endurance | Seiler (2010) 80/20 ; Helgerud et al. (2007) 4×4 min |
