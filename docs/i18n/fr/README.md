<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>Complétion contextuelle du terminal pour macOS.</strong></p>
  <p>Consultez des suggestions de commandes, options, chemins et historique dans un panneau distinct avec votre zsh local.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">Télécharger</a></strong> · <a href="../../终端集成.md">Guide du terminal</a> · <a href="https://github.com/SSBun/Beluga/issues">Signaler un problème</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="README.md"><strong>Français</strong></a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>L’application et les README sont disponibles en dix langues. Les guides détaillés sont actuellement en chinois simplifié.</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Réglages de Beluga 0.2.5 : langue et commandes de complétion">
</p>

*Vrais réglages de 0.2.5, capturés le 2026-12-10. Cette image ne valide ni l’insertion dans le terminal ni une mise à niveau A → B.*

## Téléchargement et premier lancement

La [dernière version](https://github.com/SSBun/Beluga/releases/latest) propose **0.3.0**, build macOS **8**, en ZIP pour `aarch64` (Apple Silicon) et `x86_64` (Intel). Décompressez le ZIP et copiez `Beluga.app` dans Applications.

**Signature ad-hoc, sans notarisation Apple.** Aucun certificat Apple développeur payant n’est nécessaire. Au premier lancement, vous devrez peut-être autoriser l’application dans Réglages Système → Confidentialité et sécurité. L’autorisation d’accessibilité peut devoir être renouvelée après une mise à jour. La version 0.2.0 n’a ni clé ni endpoint de mise à jour : installez une version récente manuellement une fois.

1. Ouvrez Beluga et installez la prise en charge de votre terminal dans les intégrations de terminaux.
2. Depuis les autorisations, ouvrez les réglages d’accessibilité macOS et autorisez vous-même l’application actuelle. L’affichage dans le Finder permet de la retrouver si une ancienne entrée reste présente.
3. Activez la complétion automatique dans Général. Ouvrez un nouvel onglet ou une fenêtre zsh locale et saisissez une commande. Les shells existants ne se reconnectent pas automatiquement.

L’installation sauvegarde `~/.zshenv`, ajoute un bloc géré par Beluga en tête du fichier et écrit des scripts de démarrage dans le dossier de données. Le shell par défaut n’est pas modifié. Supprimer la dernière intégration retire uniquement ce bloc. La récupération et la protection des modifications manuelles sont décrites dans le [guide du terminal](../../../docs/终端集成.md).

## Fonctions

Trouvez vos commandes plus facilement et tapez moins.

- **Trouvez quoi saisir ensuite**. Des suggestions de commandes et d’options apparaissent pendant la saisie.
- **Comprenez avant de choisir**. Lisez de courtes descriptions des commandes et options dans le panneau de suggestions.
- **Évitez de taper les chemins en entier**. Choisissez les fichiers et dossiers correspondants dans la liste de suggestions.
- **Gardez votre terminal habituel**. Utilisez zsh en local dans Terminal.app, iTerm2, Ghostty ou Rex.
- **Adaptez Beluga à vos habitudes**. Choisissez Classic ou Modern et l’une des dix langues d’interface. Activez ou désactivez la complétion depuis la barre des menus.

[Téléchargez Beluga](https://github.com/SSBun/Beluga/releases/latest) et essayez-le lors de votre prochaine session de terminal.

## Mises à jour et commandes courantes

La recherche de mises à jour dans la barre des menus ou la page À propos ouvre Tauri Updater. Les notes sont en texte brut. Le téléchargement propose progression, annulation et nouvel essai ; après vérification de la signature, l’installation attend votre choix de redémarrer et mettre à jour. La recherche automatique s’effectue par défaut environ 30 secondes après le démarrage puis toutes les 24 heures, et peut être désactivée. Aucune fenêtre ne s’ouvre en l’absence de mise à jour ou en cas d’erreur en arrière-plan. Les erreurs réseau ou de manifeste sont signalées sans prétendre que la version est à jour.

Le [manifeste fixe](https://github.com/SSBun/Beluga/releases/latest/download/latest.json) et la clé publique enregistrée vérifient l’archive et sa version signée. Cette signature est distincte de la notarisation Apple. Le redémarrage interrompt la complétion : ouvrez ensuite une nouvelle session terminal. Voir [mises à jour et publications](../../../docs/自动更新.md).

Installez la commande `beluga` depuis les intégrations, puis ouvrez une nouvelle session zsh :

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` vérifie le service local ; `doctor` contrôle le helper, le démarrage du shell et l’accessibilité. `doctor --fix` sauvegarde les scripts reconnus comme générés par l’application avant de corriger les anciens chemins ; les autres problèmes nécessitent une intervention manuelle. La commande se trouve dans `~/.local/bin/beluga`, dont le répertoire est ajouté au `PATH` de zsh. Le code de sortie est 0 en cas de succès, 1 en cas de problème. La sortie est en anglais ; la redirection ou `NO_COLOR` désactive les couleurs.

| Données locales | Chemin |
| --- | --- |
| Réglages | `~/Library/Application Support/Beluga/settings.json` |
| État d’exécution | `~/Library/Application Support/Beluga/state.json` |
| Historique des commandes de l’application | `~/Library/Application Support/Beluga/history.sqlite` |
| Spécifications de complétion | Intégrées à Beluga et mises à jour avec l’application |

L’identifiant du bundle est `com.ssbun.beluga` et le helper terminal est `beluga-term`.

## Périmètre et vérification

Les réglages et l’historique des sessions restent sur ce Mac. Les [spécifications Fig](../../../public/licenses/fig-autocomplete.txt) se chargent hors ligne dès la première utilisation. Les suggestions dynamiques peuvent appeler des outils locaux qui accèdent au réseau. N’utilisez que des spécifications personnalisées fiables.

Beluga est en développement actif. L’intégration native couvre macOS, zsh local et les quatre terminaux cités. La version minimale de macOS n’a pas été vérifiée indépendamment. Rex couvre uniquement les sessions de la machine exécutant Beluga. SSH, tmux, screen, les autres shells, Linux et Windows ne font pas partie de ce chemin natif. Le chat IA, la connexion au compte AWS, la télémétrie et l’ancienne extension InputMethodKit n’ont pas été portés dans cette application.

L’absence d’autorisation, un focus ambigu, une commande en cours ou une position indisponible peuvent limiter l’affichage et l’insertion. Un état installé ou connecté ne valide pas le positionnement, la sélection et l’insertion dans tous les terminaux.

La [CI de 0.2.5](https://github.com/SSBun/Beluga/actions/runs/48502918542) et la [publication automatisée](https://github.com/SSBun/Beluga/actions/runs/48502926904) ont réussi sur les deux architectures dès le premier essai. Les archives publiques, sommes de contrôle, signatures, versions et architectures des bundles ont été vérifiées. Les réglages de 0.2.5 ont aussi été réellement ouverts pour la capture. L’interaction complète des candidats, l’installation/redémarrage A → B, la conservation des réglages et des droits d’accessibilité restent non vérifiés. Cette modification documentaire n’exécute pas de tests unitaires ni la suite de tests du projet. Voir [preuves fonctionnelles](../../../docs/功能与验证.md), [vérification des terminaux](../../../docs/终端集成.md) et [limites de publication](../../../docs/自动更新.md).

## Compilation et contribution

Il faut macOS, Node.js 22, pnpm `9.11.0`, Rust `1.91` ou ultérieur, Xcode Command Line Tools et un accès réseau. Les builds ordinaires utilisent les icônes enregistrées ; leur régénération nécessite aussi Xcode `actool` et la [procédure de marque](../../../assets/branding/README.md).

Depuis la racine du dépôt :

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` compile les dépendances du workspace et le frontend. Compilez `beluga-term` avant le développement natif. `pnpm dev` seul ne lance que le frontend. Pour créer un bundle debug local :

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

Le helper est inclus dans `Contents/Resources/bin/`. La signature locale est ad-hoc par défaut ; `BELUGA_SIGNING_IDENTITY` sélectionne un certificat personnel existant, sans notariser ni publier l’application. `pnpm check` vérifie TypeScript ; `pnpm build` ne remplace pas la compilation native ou les contrôles d’interaction. Les pushes de sources exécutent la CI ; les nouveaux tags de version déclenchent la publication après contrôle de version et du CHANGELOG.

Signalez les problèmes reproductibles via [GitHub Issues](https://github.com/SSBun/Beluga/issues) avec les versions de l’application, macOS et du terminal, l’état de signature et d’autorisations, les étapes, le résultat attendu et le résultat observé. Retirez chemins privés, comptes, clés et historique. Conservez les mentions de copyright d’origine lors des contributions.

## Documentation et licences

- [Index documentaire](../../../docs/README.md) : configuration, dépannage et développement.
- [Intégrations de terminaux](../../../docs/终端集成.md) : connexion, récupération et vérification.
- [Fonctions et architecture](../../../docs/功能与验证.md) : périmètre et preuves.
- [Mises à jour](../../../docs/自动更新.md), [CHANGELOG](../../../CHANGELOG.md), [sources de marque](../../../assets/branding/README.md).

Le moteur provient d’[Amazon Q Developer CLI v1.6.0, commit 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Le projet conserve [MIT](../../../LICENSE.MIT), [Apache-2.0](../../../LICENSE.APACHE) et les mentions originales ; chaque composant suit ses conditions. `alacritty_terminal` conserve Apache-2.0. Beluga ne reprend pas la marque AWS. L’illustration de baleine fournie par l’utilisateur n’accorde aucun droit distinct de redistribution ou de marque ; les licences du code n’accordent pas de droits de marque supplémentaires. La [couverture sociale](../../../assets/branding/social-preview.png) dispose d’une [source SVG modifiable](../../../assets/branding/social-preview.svg).
