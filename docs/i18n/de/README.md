<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>Kontextbezogene Terminalvervollständigung für macOS.</strong></p>
  <p>Zeigt in einer eigenen Kandidatenliste Vorschläge für Befehle, Optionen, Pfade und Verlauf in einer lokalen zsh an.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">Herunterladen</a></strong> · <a href="../../终端集成.md">Terminal-Anleitung</a> · <a href="https://github.com/SSBun/Beluga/issues">Problem melden</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="README.md"><strong>Deutsch</strong></a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>App und READMEs sind in zehn Sprachen verfügbar. Die Fachanleitungen sind derzeit auf vereinfachtem Chinesisch.</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Beluga 0.2.5: Sprachauswahl und Vervollständigungseinstellungen">
</p>

*Echte Einstellungen von 0.2.5, aufgenommen am 2026-12-10. Das Bild belegt weder das Einfügen im Terminal noch ein A → B-Upgrade.*

## Download und erste Schritte

Die [neueste Veröffentlichung](https://github.com/SSBun/Beluga/releases/latest) enthält **0.3.0**, macOS-Build **8**, als ZIP für `aarch64` (Apple Silicon) und `x86_64` (Intel). Entpacken Sie die ZIP-Datei und kopieren Sie `Beluga.app` nach Applications.

**Ad-hoc signiert, nicht von Apple notarisiert.** Ein kostenpflichtiges Apple-Entwicklerzertifikat ist nicht erforderlich. Beim ersten Start müssen Sie die App gegebenenfalls unter Systemeinstellungen → Datenschutz & Sicherheit erlauben. Nach Updates können Bedienungshilfen erneut freigegeben werden müssen. Version 0.2.0 enthält weder Update-Schlüssel noch endpoint; installieren Sie einmal manuell eine neuere Version.

1. Öffnen Sie Beluga und installieren Sie auf der Seite für Terminalintegrationen die Unterstützung für Ihr Terminal.
2. Öffnen Sie auf der Berechtigungsseite die macOS-Bedienungshilfen und erlauben Sie selbst die aktuelle App. Über die Anzeige im Finder finden Sie diese auch bei einem veralteten Eintrag.
3. Aktivieren Sie die automatische Vervollständigung unter Allgemein. Öffnen Sie einen neuen lokalen zsh-Tab oder ein Fenster und geben Sie einen Befehl ein. Bestehende Shells verbinden sich nicht automatisch neu.

Die Installation sichert `~/.zshenv`, fügt oben einen von Beluga verwalteten Block ein und schreibt Startskripte in das App-Datenverzeichnis. Die Standardshell bleibt unverändert. Beim Entfernen der letzten Terminalintegration wird nur dieser Block entfernt. Wiederherstellung und Schutz manueller Änderungen beschreibt die [Terminal-Anleitung](../../../docs/终端集成.md).

## Funktionen

Finden Sie Befehle leichter und tippen Sie weniger.

- **Sehen, was als Nächstes passt**. Beim Tippen erscheinen Vorschläge für Befehle und Optionen.
- **Vor der Auswahl verstehen**. Lesen Sie kurze Erklärungen zu Befehlen und Optionen direkt im Vorschlagsfenster.
- **Lange Pfade nicht ausschreiben**. Wählen Sie passende Dateien und Ordner aus der Vorschlagsliste, statt jeden Namen vollständig einzugeben.
- **Beim gewohnten Terminal bleiben**. Nutzen Sie lokales zsh in Terminal.app, iTerm2, Ghostty oder Rex.
- **Nach Ihren Wünschen einstellen**. Wählen Sie Classic oder Modern und eine von zehn Oberflächensprachen. Die Vervollständigung lässt sich in der Menüleiste ein- und ausschalten.

[Beluga herunterladen](https://github.com/SSBun/Beluga/releases/latest) und in Ihrer nächsten Terminalsitzung ausprobieren.

## Updates und häufige Befehle

Die Updatesuche in der Menüleiste oder auf der Infoseite öffnet den Tauri-Updater. Hinweise erscheinen als einfacher Text. Downloads unterstützen Fortschritt, Abbruch und Wiederholung. Auch nach erfolgreicher Signaturprüfung erfolgt die Installation erst nach Ihrer Auswahl zum Neustart und Aktualisieren. Automatische Prüfungen laufen standardmäßig etwa 30 Sekunden nach dem Start und alle 24 Stunden; sie lassen sich deaktivieren. Kein Update oder ein Hintergrundfehler öffnet kein Fenster. Netzwerk- und Manifestfehler werden gemeldet, nicht als aktuelle Version dargestellt.

Das feste [Update-Manifest](https://github.com/SSBun/Beluga/releases/latest/download/latest.json) und der hinterlegte öffentliche Schlüssel prüfen Archiv und signierte Version. Diese Signatur ist von der Apple-Notarisierung getrennt. Ein Neustart unterbricht die Vervollständigung; öffnen Sie danach eine neue Terminalsitzung. Siehe [Updates und Veröffentlichungen](../../../docs/自动更新.md).

Installieren Sie den Befehl `beluga` über die Terminalintegrationen und öffnen Sie eine neue zsh-Sitzung:

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` prüft den lokalen Dienst, `doctor` Hilfsprogramm, Shell-Start und Bedienungshilfen. `doctor --fix` sichert erkannte generierte Skripte und repariert alte App-Pfade; andere Probleme erfordern manuelle Schritte. Der Befehl liegt unter `~/.local/bin/beluga`; das Verzeichnis wird dem zsh-`PATH` hinzugefügt. Erfolg liefert Status 0, ein Problem Status 1. Die Ausgabe ist englisch; Umleitung oder `NO_COLOR` deaktiviert Farben.

| Lokale Daten | Pfad |
| --- | --- |
| Einstellungen | `~/Library/Application Support/Beluga/settings.json` |
| Laufzeitstatus | `~/Library/Application Support/Beluga/state.json` |
| Befehlsverlauf der App | `~/Library/Application Support/Beluga/history.sqlite` |
| Ergänzungsspezifikationen | In Beluga enthalten, mit der App aktualisiert |

Die Bundle-ID lautet `com.ssbun.beluga`, das Terminal-Hilfsprogramm `beluga-term`.

## Umfang und Prüfung

Einstellungen und Sitzungsverlauf bleiben lokal. [Fig-Spezifikationen](../../../public/licenses/fig-autocomplete.txt) sind ab dem ersten Start offline verfügbar. Dynamische Vorschläge können lokale Programme mit Netzwerkzugriff aufrufen. Verwenden Sie nur vertrauenswürdige eigene Spezifikationen.

Beluga wird aktiv entwickelt. Die native Integration umfasst macOS, lokale zsh und die vier genannten Terminals. Die minimale macOS-Version wurde nicht unabhängig geprüft. Rex wird nur auf dem Rechner mit laufendem Beluga unterstützt. SSH, tmux, screen, andere Shells, Linux und Windows gehören nicht zu diesem nativen Pfad. KI-Chat, AWS-Kontoanmeldung, Telemetrie und die alte InputMethodKit-Erweiterung wurden nicht übernommen.

Fehlende Bedienungshilfen, unklarer Fokus, laufende Befehle oder eine nicht verfügbare Position können Anzeige und Einfügen begrenzen. Installiert oder verbunden bedeutet nicht, dass Positionierung, Auswahl und Einfügen in jedem Terminal geprüft sind.

[CI von 0.2.5](https://github.com/SSBun/Beluga/actions/runs/48502918542) und [Veröffentlichung](https://github.com/SSBun/Beluga/actions/runs/48502926904) waren auf beiden Architekturen im ersten Lauf erfolgreich. Öffentliche Archive, Prüfsummen, Updatesignaturen, Bundle-Versionen und Architekturen wurden geprüft. Für das Bild wurde zudem das Einstellungsfenster von 0.2.5 geöffnet. Vollständige Kandidateninteraktion, A → B-Installation und Neustart, Einstellungserhalt und fortbestehende Bedienungshilfen sind noch nicht geprüft. Diese Dokumentationsänderung führt keine Unit- oder Projekttestsuite aus. Siehe [Funktionsnachweise](../../../docs/功能与验证.md), [Terminalprüfung](../../../docs/终端集成.md) und [Veröffentlichungsgrenzen](../../../docs/自动更新.md).

## Bauen und beitragen

Erforderlich sind macOS, Node.js 22, pnpm `9.11.0`, Rust ab `1.91`, Xcode Command Line Tools und Netzwerkzugriff. Normale Builds verwenden die gespeicherten Symbole. Deren Neuerstellung erfordert zusätzlich Xcode `actool` und den [Markenablauf](../../../assets/branding/README.md).

Im Stammverzeichnis des Repositorys:

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` baut Workspace-Abhängigkeiten und Frontend. Bauen Sie `beluga-term` vor der nativen Entwicklung. `pnpm dev` allein startet nur das Frontend. Lokale debug-App erstellen:

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

Das Hilfsprogramm liegt im Bundle unter `Contents/Resources/bin/`. Lokal wird standardmäßig ad-hoc signiert; `BELUGA_SIGNING_IDENTITY` wählt ein vorhandenes persönliches Zertifikat, notarisiert oder veröffentlicht aber nichts. `pnpm check` prüft TypeScript; `pnpm build` ersetzt keinen nativen Build oder Interaktionstest. Quellcode-Pushes starten CI, neue Versionstags nach Versions- und CHANGELOG-Prüfung die Veröffentlichung.

Melden Sie reproduzierbare Probleme über [GitHub Issues](https://github.com/SSBun/Beluga/issues), einschließlich App-, macOS- und Terminalversion, Signatur- und Berechtigungsstatus, Schritten sowie erwartetem und tatsächlichem Ergebnis. Entfernen Sie private Pfade, Konten, Schlüssel und Verlauf. Bewahren Sie bei Beiträgen die ursprünglichen Urheberrechtshinweise.

## Dokumentation und Lizenzen

- [Dokumentationsindex](../../../docs/README.md): Einrichtung, Fehlersuche und Entwicklung.
- [Terminalintegrationen](../../../docs/终端集成.md): Verbindung, Wiederherstellung und Prüfung.
- [Funktionen und Architektur](../../../docs/功能与验证.md): Implementierung und Nachweise.
- [Updates](../../../docs/自动更新.md), [CHANGELOG](../../../CHANGELOG.md), [Markenquellen](../../../assets/branding/README.md).

Die Engine stammt aus [Amazon Q Developer CLI v1.6.0, Commit 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). [MIT](../../../LICENSE.MIT), [Apache-2.0](../../../LICENSE.APACHE) und ursprüngliche Hinweise bleiben erhalten; jede Komponente unterliegt ihren jeweiligen Bedingungen. `alacritty_terminal` behält Apache-2.0. AWS-Marken werden nicht verwendet. Für das vom Nutzer bereitgestellte Walmotiv gibt es keine separate Weiterverbreitungs- oder Markenerlaubnis; Codelizenzen gewähren keine zusätzlichen Markenrechte. Das [Vorschaubild](../../../assets/branding/social-preview.png) hat eine [bearbeitbare SVG-Quelle](../../../assets/branding/social-preview.svg).
