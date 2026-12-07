# Musclo

Application de bureau **macOS · Windows · Linux** pour s'entraîner intelligemment :
programme d'entraînement personnalisé et expliqué, journal de séances, statistiques
visuelles, suivi du poids, rapport santé, et synchronisation iCloud entre ordinateurs.

Construite avec [Tauri 2](https://tauri.app) (cœur en Rust + interface HTML/CSS/JS sans framework) :
l'app est légère (~10 Mo), rapide, et **tes données restent chez toi**.

> Les recommandations sont indicatives et ne remplacent pas un avis médical.

---

## Fonctionnalités

| Onglet | Ce que tu y trouves |
|---|---|
| 👤 **Mon profil** | Taille, poids, âge, objectif (forme, perte de poids, masse, force, endurance, mobilité), niveau, matériel, questionnaire santé (inspiré du PAR-Q+). |
| 📋 **Mon rapport** | IMC, besoins caloriques et protéiques, hydratation, zones cardiaques, alertes santé, et un **programme hebdomadaire** où **chaque exercice est expliqué** (« Comment faire ? ») avec le muscle ciblé. Imprimable / exportable en PDF. |
| 🏋️ **Mes séances** | Journal d'entraînement : date, type, **durée**, **effort ressenti** (1–10), distance, exercices (séries × reps × charge), notes. Une **séance suggérée** issue du programme se pré-remplit en un clic. |
| 📊 **Stats** | Graphique **radar** (équilibre musculaire), **histogrammes** (minutes par semaine vs OMS, jours d'entraînement), **camembert** (répartition musculation / cardio / mobilité), **courbe** des durées, **calendrier de régularité**, **records personnels**. Tout se construit au fil des séances, avec une animation à l'ouverture. |
| ⚖️ **Suivi du poids** | Pesées, courbe avec zone de poids santé et objectif. |
| 🏥 **Santé & services** | Assurance maladie, prévention, sport santé, numéros d'urgence, mis en avant selon ton profil. |
| ⚙️ **Réglages** | **Synchronisation iCloud Drive** (ou tout dossier synchronisé), animation de bienvenue. |

**Gamification légère** (volontairement discrète) : XP et niveau, série de semaines actives,
objectif hebdomadaire, 11 badges. Une petite notification « +42 XP » après chaque séance, rien de plus.

**Premier lancement** : une courte animation de bienvenue présente l'app (rejouable dans Réglages).

## Installation

Télécharge l'installeur de ton système dans la page **Releases** du dépôt :

| Système | Fichier |
|---|---|
| macOS (Apple Silicon & Intel) | `Musclo_x.y.z_universal.dmg` (ou `_aarch64.dmg`) |
| Windows 10/11 | `Musclo_x.y.z_x64-setup.exe` ou `.msi` |
| Linux | `.AppImage` (toutes distributions), `.deb` (Debian/Ubuntu), `.rpm` (Fedora) |

> **macOS** : l'app n'est pas signée par un compte développeur Apple. Au premier lancement,
> fais **clic droit → Ouvrir**, ou exécute `xattr -dr com.apple.quarantine /Applications/Musclo.app`.
>
> **Windows** : SmartScreen peut afficher « Windows a protégé votre ordinateur » → *Informations complémentaires* → *Exécuter quand même*.

## Démarrage rapide (développement)

Prérequis : [Rust](https://rustup.rs) stable, Node.js ≥ 18, et sous Linux les paquets WebKitGTK
(voir [docs/DEVELOPPEMENT.md](docs/DEVELOPPEMENT.md)).

```bash
npm install          # installe la CLI Tauri
npm run dev          # lance l'app en mode développement
npm test             # tests Rust (calculs, stats, XP, synchro)
npm run build        # installeur pour le système courant (src-tauri/target/release/bundle)
```

## Documentation

- [Guide d'utilisation](docs/GUIDE.md) : pas à pas, pour les utilisateurs
- [Synchronisation iCloud & multi-ordinateurs](docs/SYNCHRONISATION.md)
- [Architecture & formules scientifiques](docs/ARCHITECTURE.md)
- [Développement, tests et publication d'une release](docs/DEVELOPPEMENT.md)
- [Historique des versions](CHANGELOG.md)

## Données & vie privée

Tout est stocké dans un unique fichier `musclo.json` :

| Système | Emplacement par défaut |
|---|---|
| macOS | `~/Library/Application Support/fr.musclo.app/` |
| Windows | `%APPDATA%\fr.musclo.app\` |
| Linux | `~/.local/share/fr.musclo.app/` |

Avec la synchro activée, il est placé dans `iCloud Drive/Musclo/` (ou le dossier choisi).
Aucune donnée n'est envoyée à un serveur Musclo : c'est iCloud (ou ton outil de synchro) qui transporte le fichier.
