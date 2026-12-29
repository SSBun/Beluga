<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Belugawal">
  <h1>Beluga</h1>
  <p><strong>Weniger tippen. Weniger Befehle auswendig lernen.</strong><br>Autovervollständigung wie in einer IDE für Zsh auf dem Mac.<br>Wählen Sie einen Git-Branch, lesen Sie nach, was eine Option bewirkt, oder finden Sie den Build-Befehl von letzter Woche direkt im Terminal.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>Für macOS herunterladen · v1.1.1</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip"><strong>Intel</strong></a> · <a href="#erste-vervollständigung">Schnellstart</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="README.md"><strong>Deutsch</strong></a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Git-Befehle, lokale Branches, pnpm-Skripte und Hilfe zu Optionen in Beluga"></a><br><sub>Git-Befehle, lokale Branches, pnpm-Skripte und Hilfe zu Optionen in Beluga · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## Was erleichtert Beluga im Alltag?

| Ziel | So geht’s |
| --- | --- |
| Eine Option finden | Geben Sie `git status --` ein und lesen Sie die Beschreibungen der einzelnen Optionen. |
| Den Branch wechseln | Geben Sie `git switch ` ein und wählen Sie einen lokalen Branch dieses Repositorys aus. |
| Ein Projektskript ausführen | Geben Sie `pnpm run ` ein, um die Skripte aus der `package.json` des Projekts zu sehen. |
| In ein verschachteltes Verzeichnis wechseln | Geben Sie `cd ` ein und vervollständigen Sie den Pfad mit der Tabulatortaste Ordner für Ordner. |
| Einen Befehl aus der letzten Woche finden | Drücken Sie `Ctrl+R` und filtern Sie nach Projekt, Datum oder Exit-Status. |
| Befehle wiederholen | Wenn Sie nach `git add` oft `git commit` ausführen, kann Beluga diesen Befehl aus dem lokalen Verlauf vorschlagen. Sie entscheiden, wann er ausgeführt wird. |

## Erste Vervollständigung

Beluga ist eine App für die macOS-Menüleiste. In lokalen Zsh-Sitzungen in **Terminal.app, iTerm2, Ghostty, Kaku und Rex** zeigt Beluga Vorschläge neben dem Cursor an. Ihre Eingabeaufforderung, die Farben und das Layout Ihres Terminals bleiben erhalten.

**Für macOS herunterladen** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip) · [Weitere Versionen](https://github.com/SSBun/Beluga/releases/latest)

> **Vor der Installation** — Beluga ist ad hoc signiert und wurde von Apple nicht notarisiert. Beim ersten Start müssen Sie die App eventuell unter „Datenschutz & Sicherheit“ zulassen. Die Terminalintegration sichert Ihre vorhandene Datei `~/.zshenv` und fügt einen von Beluga verwalteten Block für den Shell-Start ein. Ihre Standardshell bleibt unverändert.

1. Entpacken Sie die ZIP-Datei, verschieben Sie `Beluga.app` in den Ordner „Programme“ und öffnen Sie die App.
2. Suchen Sie unter „Terminalintegration“ Ihr Terminal und wählen Sie **Integration installieren**.
3. Öffnen Sie unter „Berechtigungen“ die macOS-Einstellungen für Bedienungshilfen und gewähren Sie dieser Kopie von Beluga Zugriff. Aktivieren Sie unter „Allgemein“ die automatische Vervollständigung.
4. Öffnen Sie einen neuen Zsh-Tab. Geben Sie `git sta` ein, wählen Sie `status` und drücken Sie die Tabulatortaste. In der Befehlszeile sollte jetzt `git status` stehen.

<details>
<summary>Sie sehen keine Vorschläge oder möchten die Terminalintegration entfernen?</summary>

Prüfen Sie, ob Beluga läuft und im aktiven Tab eines unterstützten Terminals Zsh ausgeführt wird. Prüfen Sie nach einem Update, ob die aktuelle App Zugriff auf die Bedienungshilfen hat.

Falls Sie die CLI unter „Terminalintegration“ installiert haben, führen Sie in einem neuen Tab `beluga doctor` aus. Wenn Sie die letzte Integration entfernen, entfernt Beluga den von der App verwalteten Block. Falls Sie die Startdatei bearbeitet haben, lesen Sie zuerst die [Anleitung zur Wiederherstellung](../../终端集成.md).

</details>

### Terminals und Kompatibilität

Ohne gespeicherte Auswahl nutzen neue Zsh-Sitzungen den experimentellen ZLE-Modus. Zsh startet externe Befehle direkt. Fehlt das Vorschlagsfenster oder stört ein Plugin, wählen Sie in der Terminalintegration PTY und öffnen Sie einen neuen Tab.

## Anleitungen und Tastenkürzel

<details>
<summary><strong>Beim Tippen nachschlagen, wie ein Befehl funktioniert</strong></summary>

## Beim Tippen nachschlagen, wie ein Befehl funktioniert

Wählen Sie einen Befehl aus, um neben der Liste Hinweise zur Verwendung zu sehen. Unter „Allgemein“ können Sie die Dokumentationsvorschau ein- und ausschalten. Lesen Sie einen Auszug aus einer lokalen `man`-Seite oder kopieren Sie ein [Beispiel aus tldr-pages](../../内置命令示例.md) und passen Sie es an. Welche Informationen verfügbar sind, hängt vom Befehl und den Handbuchseiten auf Ihrem Mac ab.

Die mitgelieferten [Fig-Spezifikationen für die Vervollständigung](../../内置补全规格.md) und Beispiele sind ab dem ersten Start offline verfügbar. Für dynamische Vorschläge kann Beluga lokale Programme aufrufen, die auf das Netzwerk zugreifen.

### Vorschläge für das aktuelle Projekt

Geben Sie `git ` ein. Befehle, die Sie in diesem Verzeichnis verwenden, stehen weiter oben in der Liste. Mit `git add ` sehen Sie Dateien aus Ihrem Arbeitsbaum. Wenn Sie das Projekt wechseln, schlägt die Befehlspalette anhand von `package.json` und Lockdateien in der Umgebung des Arbeitsverzeichnisses Skripte für npm, pnpm oder Yarn vor.

Unter „Allgemein“ können Sie zwischen Classic und Modern sowie zwischen zehn Sprachen für die Benutzeroberfläche wählen. Über die Menüleiste können Sie die Vervollständigung pausieren.

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">Demo zur Autovervollständigung für npm ansehen (11 Sekunden, 1080p)</a></p>

</details>

<details>
<summary><strong>Intelligenter Verlauf und Vorhersage des nächsten Befehls · Wiederverwendbare Snippets mit bearbeitbaren Feldern</strong></summary>

## Dort weitermachen, wo Sie aufgehört haben

### Intelligenter Verlauf und Vorhersage des nächsten Befehls

Erinnern Sie sich an einen erfolgreichen Build aus der letzten Woche? Drücken Sie `Ctrl+R` und filtern Sie nach dem aktuellen Projekt, den letzten sieben Tagen und erfolgreichen Ausführungen. Mit `Ctrl+F` speichern Sie den Befehl als Favoriten, mit `Ctrl+T` machen Sie daraus ein Snippet.

Wenn Sie nach `git add` häufig `git commit` ausführen, kann Beluga diesen Schritt anhand Ihres lokalen Verlaufs, des Projekts und des letzten Exit-Status vorhersagen. Sie entscheiden, wann Sie den eingefügten Befehl ausführen. Sie können die Vorhersagen jederzeit zurücksetzen, ohne den Verlauf zu löschen.

### Befehlspalette und Tastenkürzel

| Standardbelegung | Aktion in einer lokalen Zsh-Sitzung |
| --- | --- |
| `Ctrl+G` | Verlauf, Favoriten, Vorhersagen, Skripte, Snippets und registrierte CLI-Tools durchsuchen. |
| `F2` | Zur nächsten Quelle in der Palette wechseln. |
| `Enter` / `Esc` | Auswahl einfügen oder zur bisherigen Eingabe mit dem Cursor an der ursprünglichen Position zurückkehren. |
| `Ctrl+R` | Verlauf durchsuchen. |
| `Ctrl+X`, dann `n` | Vorhersage übernehmen. |

Unter „Kurzbefehle“ können Sie die Belegungen für Palette, Verlauf und Vorhersagen aufzeichnen, deaktivieren oder zurücksetzen. Änderungen gelten für neue Sitzungen. Ihre eigenen Zsh-Tastenbelegungen haben Vorrang.

### Wiederverwendbare Snippets mit bearbeitbaren Feldern

Erstellen Sie ein Snippet mit dem Kürzel `glog` und der folgenden Vorlage.

```text
git log --author="${1:Name}" --since="${2:1 week ago}" --oneline${0}
```

Geben Sie `glog` ein und übernehmen Sie das Snippet. Bearbeiten Sie den Namen des Autors. Mit der Tabulatortaste wechseln Sie zum Zeitraum, mit Umschalt+Tab zurück. `${0}` markiert die abschließende Cursorposition. Sie können Snippets als JSON importieren und exportieren oder ein Snippet auf ein Projekt und dessen Unterverzeichnisse beschränken.

</details>

<details>
<summary><strong>Vervollständigung über SSH (Experimentell)</strong></summary>

## Vervollständigung über SSH

Installieren Sie unter „Terminalintegration“ die CLI `beluga`, öffnen Sie einen neuen Tab und aktivieren Sie unter „SSH-Vorschläge“ die Vorschläge. Verbinden Sie sich mit einem vertrauenswürdigen Linux-Host.

```sh
beluga ssh user@host
```

Geben Sie `docker lo` ein, um `logs` zu finden. Wenn Sie alle Container auflisten möchten, probieren Sie `docker container ls --al` aus und lesen Sie, was `--all` bewirkt.

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![Docker-Unterbefehle einschließlich logs](../../images/docker.png) | ![Die Option --all mit Beschreibung](../../images/nested2.png) |

**Experimentell** — Beluga verwendet integrierte Definitionen für Befehle und Optionen. Die Zsh auf dem entfernten Rechner listet Dateien und Verzeichnisse auf. Statische Vorschläge geben keine Auskunft darüber, ob ein Programm installiert ist. Verwenden Sie eine direkte SSH-Verbindung ohne Zwischenstation mit Weiterleitung von Unix-Sockets. Auf dem entfernten Rechner ist kein zusätzlicher Dienst erforderlich. Das gewöhnliche `ssh` bleibt unverändert. [Voraussetzungen und Berechtigungen](../../终端集成.md#ssh-远程补全原型)

Mit `Ctrl+N` / `Ctrl+P` wählen Sie einen Vorschlag aus, mit der Tabulatortaste fügen Sie ihn ein und mit `Ctrl+G` blenden Sie die Vorschläge aus. Tastenbelegungen auf dem entfernten Rechner können diese Kürzel beeinflussen. Änderungen am SSH-Schalter gelten für neue Verbindungen.

</details>

<details>
<summary><strong>Eigene Vervollständigungen · Die CLI Ihres Teams hinzufügen</strong></summary>

## Eigene Vervollständigungen

### Regeln grafisch oder in JSON definieren

Angenommen, Ihr Team wählt mit `mycli deploy --env` eine Umgebung aus. Speichern Sie den folgenden Inhalt als JSON-Datei. Importieren Sie die Regel unter „Erweiterungen“, prüfen Sie sie und aktivieren Sie sie. Geben Sie `mycli deploy --env pr` ein, um den Vorschlag `production` zu sehen.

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

Importierte Regeln sind zunächst deaktiviert. Sie können keine beliebigen Skripte ausführen und benötigen eine gesonderte Berechtigung, um Verzeichnisinhalte aufzulisten. Sehen Sie sich die [Beispiele aus der Community](../../../extensions/README.md) an.

### Vorhandene Werkzeuge nutzen

- **Lokale Hilfe einlesen** — Geben Sie unter „Erweiterungen“ den absoluten Pfad zu einer vertrauenswürdigen CLI ein. „Einlesen“ und „Aktualisieren“ führen das Programm mit `--help` unter Ihrem Benutzerkonto aus. Die Vervollständigung verwendet die gespeicherten Ergebnisse. Registrieren Sie nur Programme, denen Sie vertrauen.
- **Regeln mit KI entwerfen** — Öffnen Sie unter „Erweiterungen“ die Hilfe und kopieren Sie den Prompt. Entfernen Sie vertrauliche Daten aus einem Auszug der CLI-Hilfe und geben Sie diesen an den Assistenten Ihrer Wahl weiter. Prüfen Sie die erzeugte JSON-Datei vor dem Import. Beluga lädt Ihre Eingabe nicht für Sie hoch.
- **Vorschläge in einer SSH-Sitzung nutzen** — Eigene Regeln bleiben standardmäßig lokal. Aktivieren Sie eine globale Regel und führen Sie `beluga ssh --extension mycli user@host` aus, um deren statische Vorschläge für eine einzelne Verbindung freizugeben. Projektregeln und Berechtigungen für lokale Verzeichnisse bleiben auf Ihrem Mac.

<p align="center"><img src="../../images/custom.png" width="360" alt="Die Umgebung production als Vorschlag für mycli über SSH"></p>

</details>

<details>
<summary><strong>Mehrere Macs synchronisieren</strong></summary>

## Mehrere Macs synchronisieren

Wählen Sie unter „Synchronisierung“ einen Ordner, den Ihr Cloud-Dienst verwaltet. Erstellen Sie den Synchronisierungsordner auf einem Mac und verbinden Sie den anderen Mac mit diesem Ordner. Standardmäßig werden die Daten verschlüsselt. Bewahren Sie den Wiederherstellungsschlüssel separat in einem Passwortmanager auf. Die App Ihres Cloud-Dienstes überträgt die Dateien.

- Synchronisieren Sie Sprache, Darstellungsstil der Vervollständigung, Dokumentationseinstellungen und Tastenkürzel. Die Synchronisierung globaler Snippets und Erweiterungen können Sie jeweils separat aktivieren.
- Starten Sie die Synchronisierung sofort oder lassen Sie den Ordner alle 30 Sekunden überprüfen. Bei widersprüchlichen Änderungen entscheiden Sie, welche Version Sie behalten möchten.
- Verlauf, Geltungsbereiche für Projekte und Vertrauenseinstellungen für CLI-Tools bleiben lokal. Verwenden Sie unverschlüsselte JSON-Dateien nur in einem vertrauenswürdigen privaten Ordner. Wer Lesezugriff hat, kann die Inhalte einsehen. Wer Schreibzugriff hat, kann sie ändern.

Die Synchronisierung ist standardmäßig deaktiviert. Ein vollständiger Test der Cloud-Übertragung zwischen zwei physischen Macs steht noch aus. Sichern Sie zuerst Ihre Einstellungen. [Anleitung zur Synchronisierung](../../多设备同步.md)

</details>

<details>
<summary><strong>Nutzungsstatistik</strong></summary>

## Nutzungsstatistik

Übernehmen Sie häufiger Pfade oder Vorschläge aus dem Verlauf? Vergleichen Sie die Quellen über 7 Tage, 30 Tage oder den gesamten Zeitraum. Die Statistik zeigt übernommene Vervollständigungen, eingesparte Zeichen und aktive Tage. Die geschätzte Zeitersparnis geht von vier Zeichen pro Sekunde aus.

<p align="center"><img src="../../images/usage.png" width="580" alt="Anzahl der Vervollständigungen pro Tag und Aufschlüsselung nach Quelle"><br><sub>Nutzungsstatistik mit Beispieldaten.</sub></p>

</details>

<details>
<summary><strong>Datenschutz, Berechtigungen und Updates</strong></summary>

## Datenschutz, Berechtigungen und Updates

| Funktion | Was passiert? |
| --- | --- |
| Bedienungshilfen | Beluga erkennt das aktive Terminal und platziert das Vorschlagsfenster neben dem Cursor. Fehlt die Berechtigung oder ist der Fokus unklar, können Vorschläge und das Einfügen eingeschränkt sein. |
| Intelligenter Verlauf | Bei aktivierter Aufzeichnung bleiben Befehle und Arbeitsverzeichnisse auf diesem Mac. Sie können die Aufbewahrungsdauer anpassen, die Gewichtung deaktivieren oder den Verlauf löschen. Wenn Sie die Aufzeichnung ausschalten, bleiben vorhandene Einträge erhalten. |
| Privater Modus | Pausiert die Aufzeichnung, Vorschläge aus dem Verlauf und die Statistik. Der Verlauf bleibt ausgeblendet, bis Sie den Modus ausschalten oder Beluga neu starten. Zsh kann weiterhin Befehle aufzeichnen. |
| Statistik | Standardmäßig aktiviert. Beluga speichert lokal pro Tag und Quelle die Anzahl der Vervollständigungen und Zeichen ohne Befehlstexte oder Pfade. Sie können die Statistik unabhängig vom Verlauf pausieren oder löschen. |
| Netzwerk | Dynamisch aufgerufene Programme, SSH, die Suche nach Updates und Ihr Cloud-Dienst können das Netzwerk nutzen. Version 0.3.0 lädt außerdem fehlende Spezifikationen für die Vervollständigung herunter. |

Automatische Updates sind standardmäßig deaktiviert. Wenn Sie sie aktivieren, sucht Beluga im Hintergrund nach Updates, lädt sie herunter und prüft sie. Die Installation erfolgt erst, wenn Sie Beluga regulär beenden. Beim nächsten Öffnen startet die neue Version. Über die Menüleiste oder unter „Über Beluga“ können Sie manuell nach Updates suchen. [Anleitung zu Updates](../../自动更新.md)

</details>

<details>
<summary><strong>Verbindung prüfen</strong></summary>

## Verbindung prüfen

Kompatible Terminal-Hilfsprogramme versuchen nach einem Neustart von Beluga, die Verbindung wiederherzustellen. Unter „Entwickler“ sehen Sie Sitzungen, Arbeitsverzeichnisse und den Status laufender Befehle. Öffnen Sie einen neuen Tab, um ein neues Hilfsprogramm oder eine aktualisierte Shell-Integration zu laden.

| Befehl | Zweck |
| --- | --- |
| `beluga status` | Den lokalen Dienst prüfen. |
| `beluga doctor` | Das Hilfsprogramm, die Startdateien und die Berechtigung für Bedienungshilfen prüfen. |
| `beluga doctor --fix` | Als automatisch erzeugt erkannte Skripte sichern und versuchen, veraltete App-Pfade zu korrigieren. |

</details>

## Mitwirken

Beginnen Sie mit einer Vervollständigungsregel für eine CLI, die Sie kennen. Geben Sie eine Beispieleingabe, die erwarteten Vorschläge und die Version des Programms an. Nennen Sie bei [Fehlerberichten](https://github.com/SSBun/Beluga/issues) die Versionen von macOS, Ihrem Terminal und Beluga. Entfernen Sie Kontodaten, Schlüssel, private Pfade und den Befehlsverlauf aus Screenshots und Protokollen.

<details>
<summary><strong>Aus dem Quellcode kompilieren</strong></summary>

### Aus dem Quellcode kompilieren

Sie benötigen macOS, Node.js 22, pnpm 9.11.0, Rust ab Version 1.91 und die Xcode Command Line Tools. Für die erste Installation der Abhängigkeiten ist Netzwerkzugriff erforderlich.

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` startet nur das Frontend. Mit `pnpm build:app` erstellen Sie ein lokales Debug-Bundle. Führen Sie vor dem Einreichen von Änderungen `pnpm check` aus, um die Übersetzungen und den TypeScript-Code zu prüfen.

Anleitungen auf vereinfachtem Chinesisch · [Dokumentation](../../README.md) · [Terminalintegration](../../终端集成.md) · [Updates](../../自动更新.md) · [Architektur und Überprüfung](../../功能与验证.md)

</details>

## Danksagung und Lizenz

Die Vervollständigungsengine stammt aus [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Vielen Dank an die Communitys von [Fig](https://github.com/withfig/autocomplete), [Alacritty](https://github.com/alacritty/alacritty), [Tauri](https://github.com/tauri-apps/tauri) und [tldr-pages](https://github.com/tldr-pages/tldr).

Der Projektcode steht wahlweise unter der [MIT-Lizenz](../../../LICENSE.MIT) oder der [Apache-Lizenz 2.0](../../../LICENSE.APACHE). Für Komponenten und Inhalte Dritter gelten weiterhin [deren eigene Bedingungen](../../../public/licenses/), darunter [CC BY 4.0](../../../public/licenses/tldr.md) für Beispiele aus tldr-pages. Die Codelizenzen gewähren keine zusätzlichen Rechte zur Weiterverbreitung des Walmotivs und keine zusätzlichen Markenrechte daran.
