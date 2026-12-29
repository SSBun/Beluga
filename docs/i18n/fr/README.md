<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Icône de Beluga représentant un béluga">
  <h1>Beluga</h1>
  <p><strong>Moins de saisie, moins de commandes à retenir.</strong><br>La complétion automatique d’un IDE pour Zsh sur Mac.<br>Choisissez une branche Git, vérifiez une option ou retrouvez la commande de compilation de la semaine dernière sans quitter votre terminal.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>Télécharger pour macOS · v1.1.1</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip"><strong>Intel</strong></a> · <a href="#première-complétion">Démarrage rapide</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="README.md"><strong>Français</strong></a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Commandes Git, branches locales, scripts pnpm et aide sur les options dans Beluga"></a><br><sub>Commandes Git, branches locales, scripts pnpm et aide sur les options dans Beluga · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## Que peut faire Beluga pour vous ?

| Vous souhaitez… | Essayez ceci |
| --- | --- |
| Retrouver une option dont le nom vous échappe | Tapez `git status --` et parcourez les options pour lire leur description. |
| Revenir à une branche | Tapez `git switch ` et choisissez une branche locale du dépôt courant. |
| Exécuter un script du projet | Tapez `pnpm run ` pour afficher les scripts du fichier `package.json` du projet. |
| Accéder à un répertoire profondément imbriqué | Tapez `cd ` et sélectionnez les répertoires un à un en appuyant sur Tab à chaque niveau. |
| Retrouver une commande exécutée la semaine dernière | Appuyez sur `Ctrl+R` et filtrez les résultats par projet, par date ou par résultat d’exécution. |
| Enchaîner les commandes | Si vous lancez souvent `git commit` après `git add`, Beluga peut le suggérer à partir de votre historique local. Vous décidez quand l’exécuter. |

## Première complétion

Beluga est une application qui se loge dans la barre des menus de macOS. Ouvrez Zsh dans **Terminal.app, iTerm2, Ghostty, Kaku ou Rex** pour voir les suggestions de complétion près du curseur. Vous gardez votre invite de commande, vos couleurs et la disposition habituelle de votre terminal.

**Télécharger pour macOS** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip) · [Autres versions](https://github.com/SSBun/Beluga/releases/latest)

> **Avant l’installation** — Cette version porte une signature ad hoc et Apple ne l’a pas encore notariée. Au premier lancement, macOS peut vous demander d’autoriser manuellement l’application dans « Confidentialité et sécurité ». Lors de l’installation de l’intégration au terminal, Beluga sauvegarde le fichier `~/.zshenv` s’il existe, puis y ajoute un bloc de configuration de démarrage qu’il gère lui-même. Votre shell par défaut reste inchangé.

1. Décompressez l’archive, faites glisser `Beluga.app` dans le dossier Applications et ouvrez l’application.
2. Dans « Intégration des terminaux », repérez votre terminal et cliquez sur « Installer l’intégration ».
3. Depuis « Autorisations », ouvrez les réglages d’accessibilité de macOS et autorisez la version actuelle de Beluga. Revenez dans « Général » et vérifiez que « Complétion automatique » est activée.
4. Ouvrez un nouvel onglet Zsh et tapez `git sta`. Sélectionnez `status` et appuyez sur Tab. Si la ligne de commande affiche `git status`, tout est prêt.

<details>
<summary>Aucune suggestion ne s’affiche ou vous souhaitez supprimer l’intégration au terminal ?</summary>

Vérifiez d’abord que Beluga est en cours d’exécution et que la fenêtre active utilise Zsh dans un terminal pris en charge. Si le panneau disparaît après une mise à jour, vérifiez dans « Accessibilité » que l’autorisation correspond bien à l’application installée.

Si vous avez installé l’outil en ligne de commande depuis « Intégration des terminaux », exécutez `beluga doctor` dans un nouvel onglet pour vérifier le service, les scripts de démarrage et les autorisations. Lorsque vous supprimez l’intégration du dernier terminal, Beluga retire le bloc de configuration qu’il gère. Si vous avez modifié les fichiers de démarrage à la main, consultez d’abord les [instructions de restauration](../../终端集成.md).

</details>

### Terminaux et compatibilité

Sans préférence enregistrée, les nouvelles sessions Zsh utilisent le mode expérimental ZLE. Zsh lance directement les commandes externes. Si le panneau ne s’affiche pas ou si une extension interfère, choisissez PTY dans les réglages d’intégration du terminal et ouvrez un nouvel onglet.

## Guides et raccourcis

<details>
<summary><strong>Consulter la documentation en ligne de commande</strong></summary>

## Consulter la documentation en ligne de commande

Sélectionnez une commande pour afficher sa syntaxe à côté des suggestions. Vous pouvez activer ou désactiver cette fonction dans « Général → Documentation des commandes ». Si un argument vous est inconnu, lisez un extrait de la page `man` locale, puis copiez une commande parmi les [exemples de tldr-pages](../../内置命令示例.md) et adaptez-la à vos besoins. Le contenu dépend de la commande et des manuels disponibles sur votre Mac.

Beluga inclut les [spécifications de complétion Fig](../../内置补全规格.md) les plus courantes et des exemples. Vous pouvez consulter ce contenu hors ligne dès la première utilisation. Les suggestions dynamiques peuvent faire appel à des outils locaux qui accèdent au réseau.

### Des suggestions adaptées à chaque projet

Quand vous tapez `git `, Beluga peut afficher en priorité les commandes déjà utilisées dans le répertoire courant. Avec `git add `, il vous propose aussi des fichiers de l’espace de travail. Lorsque vous changez de projet, la palette de commandes repère les fichiers `package.json` et les fichiers de verrouillage à proximité pour afficher les scripts npm, pnpm ou Yarn correspondants.

Dans « Général », choisissez le style Classic ou Modern et passez à tout moment de l’une des dix langues de l’interface à une autre. Pour suspendre les suggestions, désactivez la complétion depuis la barre des menus.

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">Voir la démo de la saisie automatique avec npm (11 s, 1080p)</a></p>

</details>

<details>
<summary><strong>Historique intelligent et prédiction de la prochaine commande · Enregistrer une longue commande sous forme d’extrait modifiable</strong></summary>

## Reprendre là où vous en étiez

### Historique intelligent et prédiction de la prochaine commande

Vous vous souvenez seulement qu’une commande de compilation a réussi la semaine dernière ? Appuyez sur `Ctrl+R`, limitez la recherche au « Projet actuel », puis sélectionnez « 7 derniers jours » et « Réussite ». Appuyez sur `Ctrl+F` pour ajouter la commande sélectionnée aux favoris ou sur `Ctrl+T` pour en faire un extrait.

Si vous exécutez souvent `git commit` après `git add`, Beluga peut prédire la suite à partir de votre historique local, du projet et du résultat de la dernière commande. Accepter une prédiction insère la commande sans l’exécuter. Vous pouvez réinitialiser les prédictions tout en conservant l’historique.

### Palette de commandes et raccourcis clavier

| Raccourci par défaut | Action dans une session Zsh locale |
| --- | --- |
| `Ctrl+G` | Ouvrir la palette pour rechercher dans l’historique, les favoris, les prédictions, les scripts du projet, les extraits et les outils en ligne de commande enregistrés. |
| `F2` | Changer de source de suggestions dans la palette. |
| `Enter` / `Esc` | Insérer la sélection ou quitter la palette en rétablissant le texte en cours de saisie et la position du curseur. |
| `Ctrl+R` | Rechercher dans l’historique. |
| `Ctrl+X`, puis `n` | Accepter la prédiction de la prochaine commande. |

Dans « Raccourcis clavier », vous pouvez enregistrer, désactiver ou réinitialiser les raccourcis de la palette, de la recherche dans l’historique et de l’acceptation des prédictions. Les changements prennent effet à la prochaine session de terminal. Les raccourcis personnalisés déjà définis dans Zsh restent prioritaires.

### Enregistrer une longue commande sous forme d’extrait modifiable

Dans « Extraits de commandes », créez un extrait avec `glog` comme déclencheur et la ligne suivante comme modèle.

```text
git log --author="${1:nom}" --since="${2:1 week ago}" --oneline${0}
```

Tapez `glog` dans le terminal et acceptez l’extrait pour modifier directement le nom de l’auteur. Appuyez sur Tab pour passer à la période ou sur Maj+Tab pour revenir en arrière. `${0}` indique la position finale du curseur. Vous pouvez importer et exporter les extraits au format JSON ou limiter leur utilisation à un projet et à ses sous-répertoires.

</details>

<details>
<summary><strong>Complétion à distance (Expérimental)</strong></summary>

## Complétion à distance

Installez l’outil en ligne de commande `beluga` depuis « Intégration des terminaux ». Ouvrez un nouvel onglet, vérifiez que le panneau est activé dans « Complétion SSH », puis connectez-vous à un hôte Linux de confiance.

```sh
beluga ssh user@host
```

Tapez `docker lo` et choisissez `logs` parmi les suggestions. Pour afficher tous les conteneurs, tapez `docker container ls --al` et consultez la description de l’option `--all`.

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![À distance, Beluga propose load, login, logout et logs](../../images/docker.png) | ![À distance, Beluga indique que --all affiche tous les conteneurs](../../images/nested2.png) |

**Fonctionnalité expérimentale** — Les commandes et les options proviennent des spécifications intégrées. Zsh recherche les fichiers et répertoires sur l’hôte distant. Une suggestion statique ne garantit pas que l’outil est installé sur cet hôte. Seules les connexions à un niveau sont prises en charge. L’hôte distant doit autoriser la redirection de sockets Unix via SSH. Aucun service permanent n’est nécessaire et la commande `ssh` habituelle conserve son comportement. [Consulter les conditions de connexion et la portée des autorisations](../../终端集成.md#ssh-远程补全原型)

À distance, utilisez `Ctrl+N` et `Ctrl+P` pour parcourir les suggestions, Tab pour insérer la sélection et `Ctrl+G` pour fermer le panneau. Les raccourcis déjà définis dans Zsh peuvent modifier ce comportement. La désactivation de la complétion SSH ne concerne que les nouvelles connexions.

</details>

<details>
<summary><strong>Complétion personnalisée · Ajouter la complétion à un outil de votre équipe</strong></summary>

## Complétion personnalisée

### Définir des règles dans l’éditeur visuel ou en JSON

Supposons que votre équipe utilise `mycli deploy --env` pour choisir un environnement de déploiement. Enregistrez la règle suivante dans un fichier JSON, puis importez-la, vérifiez-la et activez-la dans « Extensions ». Lorsque vous tapez `mycli deploy --env pr`, Beluga vous propose `production`.

```json
{
  "name": "mycli",
  "subcommands": [{
    "name": "deploy",
    "options": [{
      "name": "--env",
      "suggestions": ["development", "staging", "production"]
    }]
  }]
}
```

Les règles importées sont désactivées par défaut. Elles ne peuvent pas exécuter de scripts arbitraires et nécessitent une autorisation distincte pour lister le contenu des répertoires. Vous pouvez aussi partir des [exemples de règles de la communauté](../../../extensions/README.md).

### Obtenir la description des arguments auprès de vos outils

- **Lire l’aide locale** — Dans « Extensions → Aide des outils de confiance », saisissez le chemin absolu du programme. Lorsque vous cliquez pour lire ou actualiser l’aide, Beluga exécute le programme avec l’option `--help` et les droits de l’utilisateur actuel. La complétion utilise ensuite les résultats enregistrés. Ajoutez uniquement des programmes de confiance.
- **Préparer des règles avec une IA** — Cliquez sur le point d’interrogation de la page des extensions pour copier la consigne de génération. Retirez les données sensibles du texte d’aide avant de le transmettre à l’assistant de votre choix, puis vérifiez et importez le JSON produit. Beluga ne transmet pas automatiquement ces données.
- **Utiliser les règles via SSH** — Par défaut, les règles personnalisées restent privées. Pour accéder aux suggestions statiques globales de `mycli` pendant cette connexion, activez la règle globale correspondante, puis exécutez `beluga ssh --extension mycli user@host`. Les règles propres au projet et les autorisations d’accès aux répertoires locaux restent sur votre Mac.

<p align="center"><img src="../../images/custom.png" width="360" alt="Dans une session SSH, Beluga propose production comme valeur de l’argument d’environnement de mycli."></p>

</details>

<details>
<summary><strong>Synchronisation entre plusieurs Mac</strong></summary>

## Synchronisation entre plusieurs Mac

Dans « Synchronisation », choisissez un dossier géré par votre service de stockage en ligne. Créez le répertoire de synchronisation sur le premier Mac, puis rejoignez-le depuis le second. Le format est chiffré par défaut. Conservez la clé de récupération à part, dans un gestionnaire de mots de passe. Votre logiciel de stockage en ligne habituel assure le transfert des fichiers.

- Vous pouvez synchroniser la langue de l’interface, le style de complétion, les réglages d’affichage de la documentation et les raccourcis clavier. Sélectionnez séparément les extraits globaux et les extensions globales pour les inclure.
- Lancez une synchronisation immédiate ou configurez la vérification du répertoire toutes les 30 secondes. En cas de conflit, choisissez la version à conserver.
- L’historique des commandes, les paramètres de portée propres aux projets et les autorisations des outils en ligne de commande de confiance restent sur chaque Mac. Réservez le JSON en clair à un répertoire privé de confiance. Toute personne disposant d’un accès en lecture peut en consulter le contenu et toute personne disposant d’un accès en écriture peut le modifier.

La synchronisation est désactivée par défaut. Le transfert via un service de stockage en ligne entre deux Mac physiques n’a pas encore été entièrement vérifié. Faites une sauvegarde avant la première utilisation. [Consulter le guide de synchronisation](../../多设备同步.md)

</details>

<details>
<summary><strong>Statistiques d’utilisation</strong></summary>

## Statistiques d’utilisation

La semaine dernière, avez-vous accepté plus souvent des commandes de l’historique ou des suggestions de chemins ? Dans « Statistiques d’utilisation », choisissez les 7 derniers jours, les 30 derniers jours ou toute la période pour consulter le nombre de complétions, le nombre de caractères que vous avez évité de taper, les jours d’activité et la répartition par source. Beluga estime le temps gagné sur la base de 4 caractères saisis par seconde.

<p align="center"><img src="../../images/usage.png" width="580" alt="Évolution quotidienne du nombre de complétions et répartition par source"><br><sub>Statistiques d’utilisation avec des données de démonstration.</sub></p>

</details>

<details>
<summary><strong>Confidentialité, autorisations et mises à jour</strong></summary>

## Confidentialité, autorisations et mises à jour

| Sujet | Fonctionnement de Beluga |
| --- | --- |
| Accessibilité | Beluga identifie le terminal actif et affiche le panneau près du point d’insertion. Si l’autorisation manque ou que Beluga ne peut pas déterminer où se trouve le curseur de saisie, les suggestions et l’insertion peuvent être limitées. |
| Historique intelligent | Lorsque l’enregistrement est activé, Beluga conserve les commandes exécutées et les répertoires de travail sur votre Mac. Vous pouvez régler la durée de conservation, désactiver le classement selon l’historique ou effacer les données. Désactiver l’enregistrement n’efface pas automatiquement les anciennes données. |
| Mode privé | Beluga suspend l’enregistrement de l’historique, les recommandations fondées sur celui-ci et les statistiques d’utilisation. Il masque aussi l’historique existant. Vos réglages précédents sont rétablis dès que vous quittez ce mode ou redémarrez l’application. Zsh peut continuer à enregistrer des commandes de son côté. |
| Statistiques d’utilisation | Activées par défaut, elles regroupent sur votre Mac les nombres de complétions et de caractères par date et par source, sans enregistrer les commandes ni les chemins. Vous pouvez les suspendre ou les effacer indépendamment de l’historique. |
| Accès au réseau | Les outils de suggestion dynamique, SSH, la recherche de mises à jour et le service de stockage choisi peuvent accéder au réseau. L’ancienne version v0.3.0 télécharge aussi les spécifications de complétion manquantes. |

Les mises à jour automatiques sont désactivées par défaut. Si vous les activez, Beluga recherche, télécharge et vérifie les mises à jour en arrière-plan, puis les installe lorsque vous quittez normalement l’application. Au prochain lancement manuel, vous utiliserez la nouvelle version. Vous pouvez aussi rechercher les mises à jour manuellement depuis la barre des menus ou la page « À propos ». [En savoir plus sur les mises à jour automatiques](../../自动更新.md)

</details>

<details>
<summary><strong>Vérifier la connexion au terminal</strong></summary>

## Vérifier la connexion au terminal

Après un redémarrage de Beluga, les assistants locaux du terminal qui prennent en charge la reconnexion tentent de rétablir la connexion. La page « Développeur » affiche les sessions, les répertoires de travail et l’état de fonctionnement. Après une mise à jour de l’assistant ou de l’intégration au shell, ouvrez un nouvel onglet. Les onglets existants ne passent pas automatiquement à la nouvelle version.

| Commande | Fonction |
| --- | --- |
| `beluga status` | Vérifie la disponibilité du service local. |
| `beluga doctor` | Vérifie l’assistant du terminal, la configuration de démarrage et les autorisations d’accessibilité. |
| `beluga doctor --fix` | Sauvegarde les scripts générés qu’il reconnaît et tente de corriger les anciens chemins d’accès à l’application. |

</details>

## Contribuer au projet

Pour une première contribution, vous pouvez proposer une règle de complétion pour un outil en ligne de commande que vous connaissez bien. Joignez un exemple de saisie, les suggestions attendues et la version de l’outil pour que chacun puisse reproduire le cas. Si vous rencontrez un problème de complétion, signalez-le sur [GitHub Issues](https://github.com/SSBun/Beluga/issues) en précisant les versions de macOS, de votre terminal et de Beluga. Avant de partager des captures d’écran ou des journaux, retirez les identifiants de compte, les clés, les chemins privés et l’historique des commandes.

<details>
<summary><strong>Exécuter Beluga à partir des sources</strong></summary>

### Exécuter Beluga à partir des sources

Installez Node.js 22, pnpm 9.11.0, Rust 1.91 ou une version ultérieure de Rust, ainsi que les outils en ligne de commande de Xcode. La première installation des dépendances nécessite une connexion Internet.

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` lance uniquement l’interface. Pour créer une version de l’application à déboguer en local, exécutez `pnpm build:app`. Avant de soumettre vos modifications, lancez `pnpm check` pour vérifier les ressources linguistiques et le code TypeScript.

[Index de la documentation](../../README.md) · [Intégration des terminaux](../../终端集成.md) · [Mises à jour automatiques](../../自动更新.md) · [Architecture et vérification](../../功能与验证.md)

</details>

## Remerciements et licences

Le moteur de complétion de Beluga est issu d’[Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Merci aux communautés de [Fig](https://github.com/withfig/autocomplete), d’[Alacritty](https://github.com/alacritty/alacritty), de [Tauri](https://github.com/tauri-apps/tauri) et de [tldr-pages](https://github.com/tldr-pages/tldr).

Le code du projet est disponible sous licence [MIT](../../../LICENSE.MIT) ou [Apache-2.0](../../../LICENSE.APACHE). Les composants et ressources de tiers sont soumis à [leurs licences respectives](../../../public/licenses/). Les exemples de tldr-pages sont sous licence [CC BY 4.0](../../../public/licenses/tldr.md). Les licences du code ne confèrent aucun droit supplémentaire de redistribution de l’illustration du béluga ni aucun droit supplémentaire sur la marque.
