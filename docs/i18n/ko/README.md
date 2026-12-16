<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>macOS용 문맥 기반 터미널 자동 완성.</strong></p>
  <p>로컬 zsh에서 명령을 입력할 때 별도 패널에서 명령, 옵션, 경로, 기록 제안을 확인하세요.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">다운로드</a></strong> · <a href="../../终端集成.md">터미널 가이드</a> · <a href="https://github.com/SSBun/Beluga/issues">문제 보고</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="README.md"><strong>한국어</strong></a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>앱과 README는 10개 언어를 지원합니다. 상세 문서는 현재 중국어 간체로 제공됩니다.</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Beluga 0.2.5 설정: 언어 선택과 자동 완성 제어">
</p>

*2026-12-10에 캡처한 실제 0.2.5 설정 화면입니다. 터미널 삽입이나 A → B 업데이트 검증을 뜻하지 않습니다.*

## 다운로드 및 처음 사용

[최신 릴리스](https://github.com/SSBun/Beluga/releases/latest)에서 **0.3.0**(macOS 빌드 **8**)의 `aarch64`(Apple Silicon) 또는 `x86_64`(Intel) ZIP을 받으세요. 압축을 풀고 `Beluga.app`을 Applications에 복사합니다.

**ad-hoc 서명을 사용하며 Apple 공증을 받지 않았습니다.** 유료 Apple 개발자 인증서는 필요하지 않습니다. 처음 실행할 때 시스템 설정 → 개인정보 보호 및 보안에서 수동으로 허용해야 할 수 있습니다. 업데이트 후 손쉬운 사용 권한을 다시 허용해야 할 수도 있습니다. 0.2.0에는 업데이트 공개 키와 endpoint가 없으므로 한 번은 새 버전을 수동 설치해야 합니다.

1. Beluga의 터미널 통합 페이지에서 사용하는 터미널의 지원 설치를 선택합니다.
2. 권한 페이지에서 macOS 손쉬운 사용 설정을 열고 현재 앱을 직접 허용합니다. 이전 항목이 남아 있으면 Finder에서 보기로 현재 App을 찾으세요.
3. 일반 설정에서 자동 완성을 켜고 새 로컬 zsh 창이나 탭에서 명령을 입력해 후보를 확인합니다. 기존 셸은 자동으로 다시 연결되지 않습니다.

지원 설치는 백업을 만든 뒤 `~/.zshenv` 맨 위에 Beluga 관리 블록을 추가하고 앱 데이터 디렉터리에 시작 스크립트를 씁니다. 기본 셸은 바꾸지 않습니다. 마지막 터미널 지원을 제거하면 이 블록만 제거합니다. 복구와 수동 편집 보호는 [터미널 가이드](../../../docs/终端集成.md)를 참고하세요.

## 주요 기능

명령어를 떠올리거나 긴 경로를 입력하는 수고를 줄여 보세요.

- **다음에 입력할 내용을 찾아보세요**: 입력하는 동안 명령어와 옵션을 제안합니다.
- **뜻을 확인하고 선택하세요**: 제안 패널에서 명령어와 옵션의 짧은 설명을 읽을 수 있습니다.
- **긴 경로를 끝까지 입력하지 마세요**: 제안 목록에서 일치하는 파일과 폴더를 골라 이름을 전부 입력하는 수고를 덜 수 있습니다.
- **익숙한 터미널을 그대로 쓰세요**: Terminal.app, iTerm2, Ghostty, Rex의 로컬 zsh를 지원합니다.
- **취향에 맞게 설정하세요**: Classic 또는 Modern 스타일과 10개 UI 언어 중 하나를 선택하세요. 메뉴 막대에서 자동 완성을 켜고 끌 수 있습니다.

[Beluga를 다운로드](https://github.com/SSBun/Beluga/releases/latest)하고 다음 터미널 세션에서 사용해 보세요.

## 업데이트와 자주 쓰는 명령

메뉴 막대나 정보 페이지의 업데이트 확인은 Tauri 업데이트 창을 엽니다. 설명은 일반 텍스트이며 다운로드 진행률, 취소, 재시도를 지원합니다. 서명 확인 후에도 사용자가 다시 시작 및 업데이트를 선택해야 설치합니다. 자동 확인은 기본적으로 실행 약 30초 후와 24시간마다 이루어지며 끌 수 있습니다. 업데이트가 없거나 백그라운드 오류가 나면 창을 열지 않습니다. 네트워크나 매니페스트 오류를 최신 버전이라고 잘못 표시하지 않습니다.

고정 [업데이트 매니페스트](https://github.com/SSBun/Beluga/releases/latest/download/latest.json)와 저장소의 공개 키로 아카이브와 서명 버전을 확인합니다. 이는 Apple 공증과 별개입니다. 재시작은 자동 완성 연결을 끊으므로 새 터미널 세션을 여세요. 자세한 내용은 [업데이트와 릴리스](../../../docs/自动更新.md)를 참고하세요.

터미널 통합에서 `beluga` 명령을 설치한 뒤 새 zsh 세션에서 실행합니다.

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status`는 로컬 서비스를, `doctor`는 helper, 셸 시작 설정, 손쉬운 사용 상태를 점검합니다. `doctor --fix`는 앱이 생성한 것으로 확인된 스크립트를 백업한 뒤 이전 App 경로를 복구하며 나머지는 수동 조치를 안내합니다. 명령 위치는 `~/.local/bin/beluga`이며 이 디렉터리가 zsh `PATH`에 추가됩니다. 성공 시 종료 코드 0, 문제가 있으면 1입니다. 출력은 영어이고 리디렉션 또는 `NO_COLOR` 사용 시 색상을 끕니다.

| 로컬 데이터 | 경로 |
| --- | --- |
| 설정 | `~/Library/Application Support/Beluga/settings.json` |
| 실행 상태 | `~/Library/Application Support/Beluga/state.json` |
| 앱 명령 기록 | `~/Library/Application Support/Beluga/history.sqlite` |
| 완성 사양 | Beluga에 내장되며 앱과 함께 업데이트됩니다 |

Bundle ID는 `com.ssbun.beluga`, 터미널 helper는 `beluga-term`입니다.

## 지원 범위와 검증

설정과 세션 기록은 이 Mac에 저장됩니다. [Fig 완성 사양](../../../public/licenses/fig-autocomplete.txt)은 처음부터 오프라인으로 불러옵니다. 동적 제안은 네트워크에 연결하는 로컬 도구를 실행할 수 있습니다. 신뢰할 수 있는 사용자 지정 사양만 사용하세요.

Beluga는 개발 중입니다. 네이티브 통합은 macOS, 로컬 zsh, 위의 네 터미널을 대상으로 하며 최소 macOS 버전은 독립적으로 검증하지 않았습니다. Rex는 Beluga가 실행되는 컴퓨터의 로컬 세션만 지원합니다. SSH, tmux, screen, 다른 셸, Linux, Windows는 이 네이티브 경로의 범위 밖입니다. AI 채팅, AWS 계정 로그인, 원격 측정, 이전 InputMethodKit 확장은 이 앱으로 이식하지 않았습니다.

권한 부족, 불명확한 포커스, 실행 중인 명령, 위치 확인 실패는 후보 표시와 삽입을 제한할 수 있습니다. 설치됨 또는 연결됨 상태만으로 모든 터미널의 위치 지정, 선택, 삽입이 검증된 것은 아닙니다.

[0.2.5 CI](https://github.com/SSBun/Beluga/actions/runs/48502918542)와 [릴리스 자동화](https://github.com/SSBun/Beluga/actions/runs/48502926904)는 두 아키텍처 모두 첫 실행에 성공했습니다. 공개 아카이브, 체크섬, 업데이트 서명, 번들 버전과 아키텍처를 확인했으며 이번 캡처에서는 실제 0.2.5 설정 창도 열었습니다. 전체 후보 상호작용, A → B 설치와 재시작, 설정 보존, 손쉬운 사용 권한 유지 여부는 아직 검증하지 않았습니다. 이번 문서 변경에서는 단위 테스트나 프로젝트 테스트 모음을 실행하지 않습니다. [기능 증거](../../../docs/功能与验证.md), [터미널 검증](../../../docs/终端集成.md), [릴리스 경계](../../../docs/自动更新.md)를 참고하세요.

## 빌드 및 기여

macOS, Node.js 22, pnpm `9.11.0`, Rust `1.91` 이상, Xcode Command Line Tools와 네트워크가 필요합니다. 일반 빌드는 저장소의 아이콘을 사용합니다. 아이콘 재생성에는 Xcode `actool`과 [브랜드 절차](../../../assets/branding/README.md)가 추가로 필요합니다.

저장소 루트에서 실행합니다.

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build`는 워크스페이스 의존성과 프런트엔드를 빌드합니다. 네이티브 개발 전에 `beluga-term`을 빌드하세요. `pnpm dev`만 실행하면 프런트엔드만 시작합니다. 로컬 debug 앱 패키징:

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

helper는 `Contents/Resources/bin/`에 포함됩니다. 기본 로컬 서명은 ad-hoc이며 기존 개인 인증서는 `BELUGA_SIGNING_IDENTITY`로 선택할 수 있지만 공증이나 게시를 수행하지는 않습니다. `pnpm check`는 TypeScript 검사입니다. `pnpm build`는 네이티브 빌드나 상호작용 검증을 대체하지 않습니다. 소스 push는 CI를 실행하며 새 버전 태그는 버전과 CHANGELOG 확인 후 자동 릴리스를 시작합니다.

[GitHub Issues](https://github.com/SSBun/Beluga/issues)에 앱·macOS·터미널 버전, 서명과 권한 상태, 재현 단계, 예상 및 실제 결과를 알려 주세요. 개인 경로, 계정, 키, 명령 기록은 제거하고 기여 시 업스트림 저작권 고지를 보존하세요.

## 문서 및 라이선스

- [문서 색인](../../../docs/README.md): 설정, 문제 해결, 개발.
- [터미널 통합](../../../docs/终端集成.md): 연결, 복구, 검증.
- [기능 및 구조](../../../docs/功能与验证.md): 구현 범위와 증거.
- [자동 업데이트](../../../docs/自动更新.md), [CHANGELOG](../../../CHANGELOG.md), [브랜드 출처](../../../assets/branding/README.md).

엔진은 [Amazon Q Developer CLI v1.6.0, 커밋 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)에서 가져왔습니다. [MIT](../../../LICENSE.MIT), [Apache-2.0](../../../LICENSE.APACHE)와 원래 고지를 유지하며 각 구성 요소는 해당 조건을 따릅니다. `alacritty_terminal`은 Apache-2.0을 유지합니다. AWS 브랜드는 사용하지 않습니다. 사용자가 제공한 고래 꼬리 그림에는 별도 재배포나 상표 권한이 없으며 코드 라이선스가 추가 브랜드 권한을 부여하지 않습니다. [공유 표지](../../../assets/branding/social-preview.png)의 [편집 가능한 SVG](../../../assets/branding/social-preview.svg)도 제공합니다.
