<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Beluga 흰고래 아이콘">
  <h1>Beluga</h1>
  <p><strong>입력은 짧게, 외울 명령어는 적게.</strong><br>Mac의 Zsh에서 IDE처럼 자동 완성을 사용하세요.<br>익숙한 터미널에서 Git 브랜치를 고르고 옵션 설명을 읽거나 지난주 빌드 명령어를 찾아보세요.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>macOS용 다운로드 · v1.1.2</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_x86_64.zip"><strong>Intel</strong></a> · <a href="#첫-자동-완성">빠른 시작</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="README.md"><strong>한국어</strong></a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Beluga의 Git 명령어, 로컬 브랜치, pnpm 스크립트와 옵션 설명"></a><br><sub>Beluga의 Git 명령어, 로컬 브랜치, pnpm 스크립트와 옵션 설명 · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## Beluga로 무엇을 할 수 있나요?

| 하고 싶은 작업 | 이렇게 해 보세요 |
| --- | --- |
| 이름이 가물가물한 옵션 찾기 | `git status --`를 입력하고 옵션을 하나씩 선택하며 설명을 확인하세요. |
| 이전에 작업하던 브랜치로 전환하기 | `git switch `를 입력하고 현재 저장소의 로컬 브랜치 중 하나를 고르세요. |
| 프로젝트 스크립트 실행하기 | `pnpm run `을 입력해 프로젝트의 `package.json`에 정의된 스크립트를 확인하세요. |
| 여러 단계 아래에 있는 디렉터리로 이동하기 | `cd `를 입력하고 디렉터리를 한 단계씩 선택하면서 Tab 키로 경로를 완성하세요. |
| 지난주에 실행한 명령어 찾기 | `Ctrl+R`을 누르고 프로젝트, 날짜 또는 실행 결과로 기록을 필터링하세요. |
| 다음 명령어 입력 | `git add` 후에 `git commit`을 자주 실행하면 로컬 기록을 바탕으로 다음 명령어를 제안합니다. 실행 시점은 직접 결정합니다. |

## 첫 자동 완성

Beluga는 macOS 메뉴 막대에서 실행되는 앱입니다. **Terminal.app, iTerm2, Ghostty, Kaku, Rex**에서 Zsh를 열면 커서 옆에 자동 완성 후보가 나타납니다. 평소 쓰던 프롬프트와 색상, 터미널 레이아웃은 그대로 사용할 수 있습니다.

**macOS용 다운로드** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_x86_64.zip) · [다른 버전](https://github.com/SSBun/Beluga/releases/latest)

> **설치 전 확인 사항**　이 버전은 임시 서명(ad hoc)을 사용하며 아직 Apple 공증을 받지 않았습니다. 처음 열 때 macOS의 ‘개인정보 보호 및 보안’에서 실행을 직접 허용해야 할 수 있습니다. 터미널 지원을 설치하면 Beluga가 기존 `~/.zshenv`를 먼저 백업한 뒤 직접 관리하는 시작 설정 블록을 추가합니다. 기본 셸은 바뀌지 않습니다.

1. 압축을 풀고 `Beluga.app`을 ‘응용 프로그램’ 폴더로 드래그한 다음 엽니다.
2. ‘터미널 연동’에서 사용하는 터미널을 찾아 ‘지원 설치’를 클릭합니다.
3. ‘권한’에서 macOS의 ‘손쉬운 사용’ 설정을 열고 현재 설치된 Beluga에 권한을 부여합니다. ‘일반’으로 돌아가 ‘자동 완성’이 켜져 있는지 확인합니다.
4. 새 Zsh 탭을 열고 `git sta`를 입력합니다. `status`를 선택하고 Tab 키를 누릅니다. 명령줄에 `git status`가 표시되면 준비가 끝났습니다.

<details>
<summary>후보가 표시되지 않거나 터미널 연동을 해제하고 싶으신가요?</summary>

먼저 Beluga가 실행 중이고 현재 창에서 지원되는 터미널과 Zsh를 사용하고 있는지 확인하세요. 업데이트 후 패널이 사라졌다면 ‘손쉬운 사용’에서 권한을 부여한 앱이 현재 설치된 앱과 일치하는지 확인하세요.

‘터미널 연동’에서 명령줄 도구를 설치했다면 새 탭에서 `beluga doctor`를 실행해 서비스, 시작 스크립트, 권한을 점검할 수 있습니다. 마지막 터미널의 통합을 해제하면 Beluga가 직접 관리하던 설정 블록을 삭제합니다. 시작 파일을 직접 수정했다면 먼저 [복구 안내](../../终端集成.md)를 읽어 보세요.

</details>

### 지원 터미널과 호환성

저장한 모드가 없으면 새 Zsh 세션은 실험적 ZLE를 사용하며 Zsh가 외부 명령을 직접 실행합니다. 패널이 보이지 않거나 플러그인과 충돌하면 터미널 통합에서 PTY를 선택하고 새 탭을 여세요.

## 사용 안내 및 단축키

<details>
<summary><strong>명령줄에서 사용법 확인하기</strong></summary>

## 명령줄에서 사용법 확인하기

명령어를 선택하면 후보 목록 옆에 사용법이 표시됩니다. ‘일반 → 명령 문서 미리보기’에서 이 기능을 켜거나 끌 수 있습니다. 낯선 인수가 있다면 Mac에 설치된 `man` 매뉴얼의 발췌문을 읽고 [tldr-pages 예시](../../内置命令示例.md)에서 명령어를 복사해 필요에 맞게 수정해 보세요. 표시되는 내용은 명령어와 로컬에서 이용할 수 있는 매뉴얼에 따라 달라집니다.

자주 쓰는 [Fig 자동 완성 사양](../../内置补全规格.md)과 예시가 앱에 포함되어 있어 처음 실행할 때도 오프라인으로 볼 수 있습니다. 동적 제안을 생성할 때는 네트워크에 접속하는 로컬 도구가 실행될 수 있습니다.

### 프로젝트에 맞는 제안 받기

똑같이 `git `을 입력해도 Beluga는 현재 디렉터리에서 사용한 명령어를 먼저 보여 줄 수 있습니다. `git add `를 입력하면 작업 트리의 파일도 후보에 나타납니다. 다른 프로젝트로 이동하면 명령 팔레트가 주변의 `package.json`과 잠금 파일을 바탕으로 해당 프로젝트의 npm, pnpm 또는 Yarn 스크립트를 보여 줍니다.

‘일반’에서 Classic과 Modern 중 원하는 스타일을 선택하고, 언제든지 10개 언어 중 하나로 인터페이스 언어를 바꿀 수 있습니다. 잠시 제안이 필요 없을 때는 메뉴 막대에서 바로 자동 완성을 끄세요.

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">npm 명령어 자동 완성 데모 보기(11초, 1080p)</a></p>

</details>

<details>
<summary><strong>스마트 기록과 다음 명령어 예측 · 긴 명령어를 편집 가능한 스니펫으로 저장하기</strong></summary>

## 지난 작업 이어서 하기

### 스마트 기록과 다음 명령어 예측

지난주에 빌드에 성공했다는 것만 기억나시나요? `Ctrl+R`을 누르고 검색 범위를 ‘현재 프로젝트’로 바꾼 다음 ‘최근 7일’과 ‘성공’을 선택하세요. `Ctrl+F`를 누르면 선택한 명령어가 즐겨찾기에 추가되고, `Ctrl+T`를 누르면 스니펫으로 만들 수 있습니다.

`git add` 다음에 `git commit`을 자주 실행한다면 Beluga가 로컬 기록과 프로젝트, 직전 명령어의 실행 결과를 바탕으로 다음 명령어를 예측할 수 있습니다. 예측을 수락하면 명령줄에 명령어만 입력되고 실행되지는 않습니다. 명령어 기록을 유지한 채 예측만 초기화할 수도 있습니다.

### 명령 팔레트와 단축키

| 기본 단축키 | 로컬 Zsh에서 수행하는 작업 |
| --- | --- |
| `Ctrl+G` | 명령 팔레트를 열어 기록, 즐겨찾기, 예측, 프로젝트 스크립트, 스니펫, 등록된 CLI 검색 |
| `F2` | 명령 팔레트에서 후보 출처 전환 |
| `Enter` / `Esc` | 선택한 항목을 입력하거나, 팔레트를 닫고 원래 입력하던 내용과 커서 위치 복원 |
| `Ctrl+R` | 기록 검색 열기 |
| `Ctrl+X`를 누른 다음 `n` | 예측한 다음 명령어 수락 |

‘단축키’에서 명령 팔레트, 기록 검색, 예측 수락에 사용할 키 조합을 직접 눌러 등록하거나 비활성화 또는 초기화할 수 있습니다. 변경 사항은 새 터미널 세션부터 적용됩니다. Zsh에서 직접 지정한 키 바인딩이 우선합니다.

### 긴 명령어를 편집 가능한 스니펫으로 저장하기

‘명령어 스니펫’에서 새 스니펫을 만들고 실행 키워드로 `glog`를 지정한 다음 템플릿에 아래 한 줄을 입력하세요.

```text
git log --author="${1:이름}" --since="${2:1 week ago}" --oneline${0}
```

터미널에서 `glog`를 입력하고 스니펫을 수락하면 바로 작성자 이름을 수정할 수 있습니다. Tab 키로 기간 입력란으로 이동하고 Shift+Tab으로 돌아오세요. `${0}`은 마지막에 커서가 놓일 위치를 지정합니다. 스니펫은 JSON으로 가져오거나 내보낼 수 있으며, 특정 프로젝트와 그 하위 디렉터리에서만 사용하도록 제한할 수도 있습니다.

</details>

<details>
<summary><strong>원격 자동 완성 (실험 기능)</strong></summary>

## 원격 자동 완성

‘터미널 연동’에서 `beluga` 명령줄 도구를 설치하고 새 탭을 엽니다. ‘SSH 자동 완성’에서 패널이 켜져 있는지 확인한 다음 신뢰할 수 있는 Linux 호스트에 연결하세요.

```sh
beluga ssh user@host
```

`docker lo`를 입력하고 후보에서 `logs`를 선택하세요. 모든 컨테이너를 나열하려면 `docker container ls --al`을 입력해 `--all` 옵션의 의미를 확인해 보세요.

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![원격 자동 완성 후보로 load, login, logout, logs가 표시됩니다.](../../images/docker.png) | ![원격 자동 완성 패널에 모든 컨테이너를 나열하는 --all 옵션이 표시됩니다.](../../images/nested2.png) |

**실험적 기능**　명령어와 옵션은 내장 사양에서 가져오고 파일과 디렉터리는 원격 호스트의 Zsh가 찾습니다. 정적 후보에 나타나는 도구가 원격 호스트에 실제로 설치되어 있다는 보장은 없습니다. 현재는 중첩 없이 한 단계만 연결할 수 있으며, 원격 호스트에서 SSH를 통한 Unix 소켓 전달을 허용해야 합니다. 상주 서비스는 필요 없으며 일반 `ssh`의 동작은 그대로 유지됩니다. [연결 요건과 권한 범위 확인하기](../../终端集成.md#ssh-远程补全原型)

원격 세션에서는 `Ctrl+N` / `Ctrl+P`로 후보를 선택하고 Tab 키로 입력합니다. `Ctrl+G`를 누르면 패널이 닫힙니다. 기존 Zsh 키 바인딩에 따라 원격 단축키 동작이 달라질 수 있습니다. SSH 기능을 꺼도 새 연결부터 적용됩니다.

</details>

<details>
<summary><strong>사용자 지정 자동 완성 · 팀에서 쓰는 도구에 자동 완성 추가하기</strong></summary>

## 사용자 지정 자동 완성

### 시각적 편집기나 JSON으로 규칙 정의하기

팀에서 `mycli deploy --env`로 배포 환경을 선택한다고 가정해 보겠습니다. 아래 규칙을 JSON 파일로 저장하고 ‘자동 완성 확장’에서 가져온 다음 내용을 확인하고 활성화하세요. 이제 `mycli deploy --env pr`을 입력하면 `production`이 후보에 나타납니다.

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

가져온 규칙은 기본적으로 비활성화되어 있습니다. 규칙으로 임의의 스크립트를 실행할 수 없으며 디렉터리 목록을 읽으려면 별도로 권한을 부여해야 합니다. [커뮤니티 규칙 예시](../../../extensions/README.md)를 바탕으로 시작해도 좋습니다.

### 기존 도구에서 인수 설명 가져오기

- **로컬 도움말 읽기**　‘자동 완성 확장 → 신뢰하는 CLI 도움말’에 프로그램의 절대 경로를 입력하세요. 읽기 또는 새로 고침을 클릭하면 Beluga가 현재 사용자 권한으로 해당 프로그램을 `--help` 옵션과 함께 실행합니다. 평소 자동 완성에는 저장된 결과를 사용합니다. 신뢰하는 프로그램만 추가하세요.
- **AI로 규칙 초안 작성하기**　확장 페이지의 물음표를 클릭하고 규칙 생성용 프롬프트를 복사하세요. 도움말에서 민감한 정보를 지운 뒤 원하는 AI 도우미에 전달하고, 생성된 JSON을 검토한 다음 가져올 수 있습니다. Beluga는 이 내용을 자동으로 업로드하지 않습니다.
- **SSH에서 사용하기**　기본적으로 사용자 지정 규칙은 공유되지 않습니다. 이번 연결에서 `mycli`의 전역 정적 후보를 조회하려면 해당 전역 규칙을 활성화한 다음 `beluga ssh --extension mycli user@host`를 실행하세요. 프로젝트 규칙과 로컬 디렉터리 접근 권한은 SSH 연결을 통해 공유되지 않습니다.

<p align="center"><img src="../../images/custom.png" width="360" alt="SSH 세션에서 mycli의 환경 인수가 production으로 자동 완성됩니다."></p>

</details>

<details>
<summary><strong>여러 Mac에서 동기화하기</strong></summary>

## 여러 Mac에서 동기화하기

‘동기화’에서 클라우드 드라이브가 관리하는 폴더를 선택하세요. 첫 번째 Mac에서 동기화 디렉터리를 만들고 다른 Mac에서 해당 디렉터리에 참여합니다. 기본적으로 암호화된 형식을 사용하므로 복구 키는 암호 관리자에 따로 보관하세요. 파일 전송은 기존에 사용하던 클라우드 드라이브 도구가 담당합니다.

- 인터페이스 언어, 자동 완성 스타일, 문서 표시 여부, 단축키를 동기화할 수 있습니다. 전역 스니펫과 전역 확장은 별도로 선택해야 합니다.
- 즉시 동기화하거나 30초마다 디렉터리를 확인하도록 설정할 수 있습니다. 충돌이 발생하면 유지할 버전을 선택하세요.
- 명령어 기록, 프로젝트별 적용 범위, 신뢰할 수 있는 CLI에 부여한 권한은 로컬에만 남습니다. 평문 JSON은 신뢰할 수 있는 비공개 디렉터리에서만 사용하세요. 읽기 권한이 있는 사람은 내용을 볼 수 있고 쓰기 권한이 있는 사람은 내용을 변경할 수 있습니다.

동기화는 기본적으로 꺼져 있습니다. 실제 Mac 두 대 사이에서 클라우드 드라이브를 통한 전송은 아직 충분히 검증되지 않았으므로 처음 사용하기 전에 백업하세요. [동기화 가이드 보기](../../多设备同步.md)

</details>

<details>
<summary><strong>사용 통계</strong></summary>

## 사용 통계

지난주에는 기록에 있는 명령어와 경로 제안 중 어느 쪽을 더 자주 수락하셨나요? ‘사용 통계’에서 최근 7일, 최근 30일 또는 전체 기간을 선택해 자동 완성 횟수, 입력을 줄인 글자 수, 사용 일수, 출처별 비율을 확인하세요. 예상 절약 시간은 초당 4자를 입력한다고 가정해 계산합니다.

<p align="center"><img src="../../images/usage.png" width="580" alt="사용 통계 화면에 날짜별 자동 완성 추이와 출처별 비율이 표시됩니다."><br><sub>예시 데이터로 살펴본 사용 통계 화면입니다.</sub></p>

</details>

<details>
<summary><strong>개인정보 보호와 권한 및 업데이트</strong></summary>

## 개인정보 보호와 권한 및 업데이트

| 항목 | Beluga의 처리 방식 |
| --- | --- |
| 손쉬운 사용 | 활성 터미널을 파악해 입력 위치 근처에 패널을 표시합니다. 권한이 없거나 포커스 위치가 불분명하면 후보 표시와 입력이 제한될 수 있습니다. |
| 스마트 기록 | 기록을 켜면 실행한 명령어와 작업 디렉터리가 로컬에 저장됩니다. 보관 기간을 조정하거나 기록 기반 정렬을 끄거나 기록을 지울 수 있습니다. 기록을 꺼도 기존 데이터는 자동으로 삭제되지 않습니다. |
| 개인정보 보호 모드 | 명령어 기록, 기록 기반 추천, 사용 통계 수집을 일시 중지하고 기존 기록을 숨깁니다. 모드를 직접 해제하거나 앱을 다시 시작하면 원래 설정으로 돌아갑니다. Zsh는 계속 자체적으로 명령어를 기록할 수 있습니다. |
| 사용 통계 | 기본적으로 켜져 있습니다. 로컬에서만 날짜와 출처별로 횟수와 글자 수를 집계하며 명령어나 경로는 저장하지 않습니다. 통계 수집만 따로 일시 중지하거나 통계를 지울 수 있습니다. |
| 네트워크 연결 | 동적 제안에 쓰이는 도구, SSH, 업데이트 확인 기능, 선택한 클라우드 드라이브가 네트워크에 접속할 수 있습니다. 이전 버전인 v0.3.0은 누락된 자동 완성 사양도 네트워크를 통해 가져옵니다. |

자동 업데이트는 기본적으로 꺼져 있습니다. 이 기능을 켜면 Beluga가 백그라운드에서 업데이트를 확인하고 다운로드한 뒤 검증합니다. 사용자가 앱을 정상적으로 종료할 때 업데이트를 설치하며 다음에 직접 앱을 열면 새 버전이 실행됩니다. 메뉴 막대나 ‘정보’에서 직접 업데이트를 확인할 수도 있습니다. [자동 업데이트 알아보기](../../自动更新.md)

</details>

<details>
<summary><strong>터미널 연결 확인하기</strong></summary>

## 터미널 연결 확인하기

Beluga가 다시 시작되면 재연결을 지원하는 로컬 터미널 도우미가 연결 복구를 시도합니다. ‘개발자’ 페이지에서 세션과 작업 디렉터리, 실행 상태를 확인할 수 있습니다. 도우미나 셸 통합을 업데이트해도 기존 탭에서는 새 프로그램으로 자동 전환되지 않으므로 새 탭을 여세요.

| 명령어 | 용도 |
| --- | --- |
| `beluga status` | 로컬 서비스 사용 가능 여부 확인 |
| `beluga doctor` | 터미널 도우미, 시작 설정, 손쉬운 사용 권한 점검 |
| `beluga doctor --fix` | 자동 생성된 것으로 확인되는 스크립트를 백업하고 이전 앱 경로 수정 시도 |

</details>

## 개발에 참여하기

처음 기여한다면 익숙한 CLI의 자동 완성 규칙 하나부터 작성해 보세요. 입력 예시, 예상 후보, 도구 버전을 함께 적어 주시면 다른 사람이 같은 결과를 재현하기 쉽습니다. 자동 완성에 문제가 생기면 [GitHub Issues](https://github.com/SSBun/Beluga/issues)에 macOS, 터미널, Beluga 버전을 알려 주세요. 스크린샷이나 로그를 올리기 전에 계정 정보, 키, 개인 경로, 명령어 기록을 삭제하세요.

<details>
<summary><strong>소스 코드로 실행하기</strong></summary>

### 소스 코드로 실행하기

Node.js 22, pnpm 9.11.0, Rust 1.91 이상, Xcode Command Line Tools를 준비하세요. 처음 의존성을 설치할 때는 인터넷 연결이 필요합니다.

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev`는 프런트엔드만 시작합니다. 로컬 디버깅용 앱 번들이 필요하면 `pnpm build:app`을 실행하세요. 변경 사항을 제출하기 전에 `pnpm check`로 언어 리소스와 TypeScript를 검사하세요.

[문서 색인](../../README.md) · [터미널 연동](../../终端集成.md) · [자동 업데이트](../../自动更新.md) · [아키텍처와 검증](../../功能与验证.md)

</details>

## 감사의 말과 라이선스

Beluga의 자동 완성 엔진은 [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)을 기반으로 합니다. [Fig](https://github.com/withfig/autocomplete), [Alacritty](https://github.com/alacritty/alacritty), [Tauri](https://github.com/tauri-apps/tauri), [tldr-pages](https://github.com/tldr-pages/tldr) 커뮤니티에 감사드립니다.

프로젝트 코드에는 [MIT](../../../LICENSE.MIT) 또는 [Apache-2.0](../../../LICENSE.APACHE) 라이선스가 적용됩니다. 타사 구성 요소와 자료에는 [각각의 라이선스 조건](../../../public/licenses/)이 적용되며, tldr-pages 예시는 [CC BY 4.0](../../../public/licenses/tldr.md)을 따릅니다. 코드 라이선스는 흰고래 이미지에 대한 재배포 권한이나 상표권을 추가로 부여하지 않습니다.
