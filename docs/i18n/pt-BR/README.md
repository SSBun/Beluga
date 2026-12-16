<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>Autocompletar contextual no terminal para macOS.</strong></p>
  <p>Veja sugestões de comandos, opções, caminhos e histórico em um painel separado ao usar o zsh local.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">Baixar</a></strong> · <a href="../../终端集成.md">Guia do terminal</a> · <a href="https://github.com/SSBun/Beluga/issues">Relatar um problema</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="README.md"><strong>Português (Brasil)</strong></a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>O aplicativo e os READMEs estão disponíveis em dez idiomas. Os guias detalhados estão atualmente em chinês simplificado.</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Configurações do Beluga 0.2.5: idioma e controles de autocompletar">
</p>

*Tela real do 0.2.5, capturada em 2026-12-10. A imagem não comprova a inserção no terminal nem uma atualização A → B.*

## Download e primeiro uso

A [versão mais recente](https://github.com/SSBun/Beluga/releases/latest), **0.3.0**, build macOS **8**, oferece ZIP para `aarch64` (Apple Silicon) e `x86_64` (Intel). Extraia o ZIP e copie `Beluga.app` para Applications.

**Assinatura ad-hoc, sem notarização da Apple.** Não é necessário um certificado pago de desenvolvedor Apple. No primeiro uso, talvez seja preciso permitir o aplicativo em Ajustes do Sistema → Privacidade e Segurança. Após atualizações, pode ser necessário conceder Acessibilidade novamente. A versão 0.2.0 não possui chave nem endpoint de atualização: instale uma versão nova manualmente uma vez.

1. Abra o Beluga e instale o suporte ao seu terminal na página de integrações de terminais.
2. Na página de permissões, abra Acessibilidade do macOS e autorize pessoalmente o aplicativo atual. Use a opção de mostrar no Finder para localizá-lo caso uma entrada antiga permaneça.
3. Ative o autocompletar em Geral. Abra uma nova aba ou janela de zsh local e digite um comando. Shells existentes não se reconectam automaticamente.

A instalação faz backup de `~/.zshenv`, adiciona um bloco gerenciado pelo Beluga no início e grava scripts de inicialização no diretório de dados. Não muda o shell padrão. Remover a última integração remove apenas esse bloco. Consulte o [guia do terminal](../../../docs/终端集成.md) para recuperação e proteção de edições manuais.

## Recursos

Encontre os comandos de que precisa e digite menos.

- **Saiba o que digitar a seguir**. Veja sugestões de comandos e opções enquanto digita.
- **Entenda antes de escolher**. Leia descrições curtas de comandos e opções no painel de sugestões.
- **Evite digitar caminhos inteiros**. Escolha os arquivos e pastas correspondentes na lista de sugestões.
- **Continue no seu terminal**. Use zsh local no Terminal.app, iTerm2, Ghostty ou Rex.
- **Ajuste ao seu gosto**. Escolha Classic ou Modern e um dos dez idiomas de interface. Ative ou desative o autocompletar pela barra de menus.

[Baixe o Beluga](https://github.com/SSBun/Beluga/releases/latest) e experimente na sua próxima sessão de terminal.

## Atualizações e comandos comuns

A verificação de atualizações na barra de menus ou em Sobre abre o Tauri Updater. As notas usam texto simples. Downloads têm progresso, cancelamento e nova tentativa; mesmo após validar a assinatura, a instalação aguarda sua escolha de reiniciar e atualizar. A verificação automática ocorre por padrão cerca de 30 segundos após iniciar e a cada 24 horas, e pode ser desativada. Ausência de atualização ou falha em segundo plano não abre janela. Erros de rede ou manifesto são informados sem dizer incorretamente que a versão está atualizada.

O [manifesto fixo](https://github.com/SSBun/Beluga/releases/latest/download/latest.json) e a chave pública registrada verificam o arquivo e a versão assinada. Essa assinatura é separada da notarização da Apple. Reiniciar interrompe o autocompletar; depois abra uma nova sessão de terminal. Veja [atualizações e lançamentos](../../../docs/自动更新.md).

Instale o comando `beluga` nas integrações e abra uma nova sessão zsh:

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` verifica o serviço local; `doctor`, o helper, a inicialização do shell e Acessibilidade. `doctor --fix` faz backup dos scripts reconhecidos como gerados pelo aplicativo antes de corrigir caminhos antigos; os demais itens exigem ação manual. O comando fica em `~/.local/bin/beluga`, com esse diretório adicionado ao `PATH` do zsh. O código de saída é 0 em caso de sucesso e 1 se houver problema. A saída é em inglês; redirecionamento ou `NO_COLOR` desativa cores.

| Dados locais | Caminho |
| --- | --- |
| Configurações | `~/Library/Application Support/Beluga/settings.json` |
| Estado de execução | `~/Library/Application Support/Beluga/state.json` |
| Histórico de comandos do aplicativo | `~/Library/Application Support/Beluga/history.sqlite` |
| Especificações de conclusão | Incluídas no Beluga e atualizadas com o aplicativo |

O Bundle ID é `com.ssbun.beluga`; o helper de terminal é `beluga-term`.

## Escopo e verificação

As configurações e o histórico de sessões ficam neste Mac. As [especificações do Fig](../../../public/licenses/fig-autocomplete.txt) são carregadas offline desde o primeiro uso. Sugestões dinâmicas podem executar ferramentas locais que acessam a rede. Use apenas especificações personalizadas confiáveis.

O Beluga está em desenvolvimento ativo. A integração nativa cobre macOS, zsh local e os quatro terminais citados. A versão mínima do macOS não foi verificada independentemente. O Rex cobre apenas sessões da máquina que executa o Beluga. SSH, tmux, screen, outros shells, Linux e Windows estão fora desse caminho nativo. Chat com IA, login de conta AWS, telemetria e a antiga extensão InputMethodKit não foram migrados para este aplicativo.

Falta de permissões, foco ambíguo, um comando em execução ou posição indisponível podem limitar sugestões e inserção. Estar instalado ou conectado não comprova que posicionamento, seleção e inserção foram validados em todos os terminais.

A [CI do 0.2.5](https://github.com/SSBun/Beluga/actions/runs/48502918542) e o [lançamento automatizado](https://github.com/SSBun/Beluga/actions/runs/48502926904) passaram nas duas arquiteturas na primeira execução. Arquivos públicos, checksums, assinaturas de atualização, versões e arquiteturas dos bundles foram verificados. A janela real de configurações do 0.2.5 também foi aberta para a captura. Interação completa de candidatos, instalação/reinício A → B, preservação das configurações e continuidade de Acessibilidade ainda não foram verificados. Esta alteração documental não executa testes unitários nem a suíte do projeto. Veja [evidências funcionais](../../../docs/功能与验证.md), [verificação de terminais](../../../docs/终端集成.md) e [limites de lançamento](../../../docs/自动更新.md).

## Compilar e contribuir

São necessários macOS, Node.js 22, pnpm `9.11.0`, Rust `1.91` ou superior, Xcode Command Line Tools e rede. Builds comuns usam os ícones registrados; regenerá-los também requer Xcode `actool` e o [procedimento de marca](../../../assets/branding/README.md).

Na raiz do repositório:

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` compila dependências do workspace e frontend. Compile `beluga-term` antes do desenvolvimento nativo. `pnpm dev` sozinho inicia apenas o frontend. Para empacotar um aplicativo debug local:

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

O helper está em `Contents/Resources/bin/`. A assinatura local padrão é ad-hoc; `BELUGA_SIGNING_IDENTITY` seleciona um certificado pessoal existente, mas não notariza nem publica. `pnpm check` verifica TypeScript; `pnpm build` não substitui compilação nativa ou verificação de interações. Pushes de código executam CI; novas tags publicam após verificar versão e CHANGELOG.

Relate problemas reproduzíveis no [GitHub Issues](https://github.com/SSBun/Beluga/issues), incluindo versões do aplicativo, macOS e terminal, estado de assinatura e permissões, passos e resultados esperados e reais. Remova caminhos privados, contas, chaves e histórico. Preserve os avisos de copyright originais nas contribuições.

## Documentação e licenças

- [Índice da documentação](../../../docs/README.md): configuração, diagnóstico e desenvolvimento.
- [Integrações de terminais](../../../docs/终端集成.md): conexão, recuperação e verificação.
- [Recursos e arquitetura](../../../docs/功能与验证.md): escopo e evidências.
- [Atualizações](../../../docs/自动更新.md), [CHANGELOG](../../../CHANGELOG.md), [fontes da marca](../../../assets/branding/README.md).

O mecanismo vem do [Amazon Q Developer CLI v1.6.0, commit 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). O projeto preserva [MIT](../../../LICENSE.MIT), [Apache-2.0](../../../LICENSE.APACHE) e os avisos originais; cada componente segue seus termos. `alacritty_terminal` mantém Apache-2.0. O Beluga não usa a marca AWS. A arte de baleia fornecida pelo usuário não tem concessão separada de redistribuição ou marca; licenças do código não concedem direitos adicionais de marca. A [capa social](../../../assets/branding/social-preview.png) tem um [SVG editável](../../../assets/branding/social-preview.svg).
