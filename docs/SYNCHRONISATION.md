# Synchronisation iCloud et multi-ordinateurs

## Principe

Musclo enregistre **toutes** les données (profil, pesées, séances) dans un seul fichier `musclo.json`.
Synchroniser revient à placer ce fichier dans un dossier que ton système synchronise déjà :

- **iCloud Drive** → `iCloud Drive/Musclo/musclo.json`
- ou n'importe quel dossier synchronisé : Dropbox, OneDrive, Google Drive, Nextcloud, Syncthing…

Musclo n'a **aucun serveur** : c'est iCloud (ou ton outil) qui transporte le fichier.
Les réglages propres à chaque ordinateur (`settings.json` : dossier choisi, animation déjà vue) ne sont pas synchronisés.

## Activer la synchro iCloud (Mac → Mac)

1. Vérifie qu'**iCloud Drive** est activé : *Réglages Système → [ton nom] → iCloud → iCloud Drive*.
2. Sur le **premier Mac** : Musclo → **⚙️ Réglages** → **☁️ Synchroniser avec iCloud Drive**.
   Tes données sont copiées dans `iCloud Drive/Musclo/`.
3. Attends qu'iCloud ait envoyé le fichier (quelques secondes à quelques minutes).
4. Sur le **deuxième Mac** : installe Musclo, puis **Réglages → Synchroniser avec iCloud Drive**.
   Les données des deux Mac sont **fusionnées** (rien n'est perdu), puis les deux utilisent le même fichier.

La barre latérale affiche **☁️ Synchro iCloud active**.

### Windows

Installe [iCloud pour Windows](https://support.apple.com/fr-fr/103232) et active iCloud Drive.
Musclo détecte automatiquement le dossier `iCloudDrive` de ton profil utilisateur.

### Linux

iCloud n'existe pas sous Linux. Utilise un dossier synchronisé (Nextcloud, Syncthing, Dropbox, rclone…) :
**Réglages → Ou un autre dossier synchronisé**, colle le chemin complet du dossier, puis **Utiliser ce dossier**.
Tu peux mélanger : un Mac sur iCloud et un PC Linux qui synchronise ce même dossier iCloud via rclone, par exemple.

## Comment les données sont fusionnées

À l'activation (et seulement à ce moment-là), les données locales et celles du dossier sont fusionnées :

| Donnée | Règle |
|---|---|
| Séances | Union par identifiant unique ; si la même séance existe des deux côtés, la version **modifiée le plus récemment** gagne. |
| Pesées | Union par date ; en cas de doublon, la pesée du fichier le plus récent gagne. |
| Profil | Celui du fichier le plus récent. |

Ensuite, chaque action relit le fichier, applique la modification et le réenregistre (écriture atomique),
ce qui limite les conflits. L'app **recharge automatiquement** les données quand tu reviens sur sa fenêtre
(et toutes les 30 s quand elle est visible) si un autre ordinateur les a modifiées.

## Bonnes pratiques et limites

- Évite de modifier les données **en même temps** sur deux ordinateurs hors ligne : la dernière écriture synchronisée l'emporte pour le fichier entier.
- Si macOS a « optimisé le stockage » et retiré le fichier du disque, Musclo demande son téléchargement et affiche un message ; réessaie quelques secondes plus tard.
- Si le dossier synchronisé devient introuvable (iCloud déconnecté, disque débranché), Musclo **refuse** de démarrer sur un fichier vide pour ne rien écraser : reconnecte iCloud ou choisis **Revenir au stockage local**.
- **Revenir au stockage local** copie les données actuelles sur l'ordinateur ; le fichier dans iCloud n'est pas supprimé.

## Sauvegarde

Le fichier `musclo.json` est du JSON lisible. Pour une sauvegarde, copie-le simplement (voir son chemin dans Réglages).
