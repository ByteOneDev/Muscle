# Développement, tests et publication

## Prérequis

| Système | À installer |
|---|---|
| Tous | [Rust](https://rustup.rs) stable, Node.js ≥ 18 |
| macOS | Xcode Command Line Tools : `xcode-select --install` |
| Windows | [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) et WebView2 (déjà présent sur Windows 10/11 récents) |
| Linux (Debian/Ubuntu) | `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf` |

## Commandes

```bash
npm install        # CLI Tauri
npm run dev        # app en mode développement (rechargement de l'interface)
npm test           # tests Rust + vérification de la syntaxe JS
npm run build      # installeurs du système courant → src-tauri/target/release/bundle/
```

Sur macOS, pour un `.dmg` universel (Intel + Apple Silicon) :

```bash
rustup target add x86_64-apple-darwin aarch64-apple-darwin
npm run build -- --target universal-apple-darwin
```

## Tests

`cargo test` (dans `src-tauri/`) couvre :

- les calculs santé (IMC, métabolisme, protéines, FC) ;
- la génération du programme pour **toutes** les combinaisons objectif × niveau × jours × matériel, y compris la présence d'une description et d'un groupe musculaire valide pour chaque exercice ;
- les dates (jours, semaines ISO, dates impossibles), l'XP, les niveaux, les séries de semaines, l'objectif hebdomadaire, les badges, le radar, les records ;
- la fusion de deux fichiers (synchro), l'aller-retour disque, la lecture des anciens fichiers v0.1.

La CI GitHub (`.github/workflows/ci.yml`) les exécute sur macOS, Windows et Linux à chaque push.

## Windows et Linux : pourquoi Tauri suffit

Tauri 2 produit nativement des installeurs pour les trois systèmes : il utilise WebKit sur macOS, **WebView2**
(Edge) sur Windows et **WebKitGTK** sur Linux. Pas besoin d'Electron ; l'app reste légère.
La seule contrainte : **on compile pour un système depuis ce système**. D'où la CI : chaque release est construite
sur des machines GitHub macOS, Windows et Linux.

Formats produits (`"targets": "all"` dans `tauri.conf.json`) :

| Système | Formats |
|---|---|
| macOS | `.app`, `.dmg` |
| Windows | `.msi`, `-setup.exe` (NSIS) |
| Linux | `.deb`, `.rpm`, `.AppImage` |

## Publier une release

1. Mettre à jour la version dans `package.json`, `src-tauri/Cargo.toml` et `src-tauri/tauri.conf.json`, puis `CHANGELOG.md`.
2. Commiter, puis créer et pousser le tag :
   ```bash
   git tag v0.3.0
   git push origin main --tags
   ```
3. Le workflow **Release** construit les installeurs des 3 systèmes et les attache à la release GitHub `v0.3.0`.

Pour publier un `.dmg` construit localement : `gh release upload v0.3.0 src-tauri/target/release/bundle/dmg/*.dmg`.

### Signature (facultatif)

Sans certificat, macOS et Windows affichent un avertissement au premier lancement (voir le README).
Pour signer, ajouter aux secrets GitHub `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`,
`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` (notarisation) : `tauri-action` les utilise automatiquement.
