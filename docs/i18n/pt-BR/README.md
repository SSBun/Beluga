<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Ícone do Beluga com uma baleia-branca">
  <h1>Beluga</h1>
  <p><strong>Digite menos e memorize menos comandos.</strong><br>Preenchimento automático de IDE para Zsh no macOS.<br>Escolha uma branch do Git, consulte uma opção ou encontre o comando de build da semana passada sem sair do terminal.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>Baixar para macOS · v1.1.1</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip"><strong>Intel</strong></a> · <a href="#primeiros-passos">Início rápido</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="README.md"><strong>Português (Brasil)</strong></a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Comandos do Git, branches locais, scripts do pnpm e ajuda sobre opções no Beluga"></a><br><sub>Comandos do Git, branches locais, scripts do pnpm e ajuda sobre opções no Beluga · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## O que você pode fazer com o Beluga?

| O que você quer fazer? | Experimente |
| --- | --- |
| Encontrar uma opção cujo nome você só lembra em parte | Digite `git status --` e leia as descrições enquanto percorre as opções |
| Voltar a uma branch | Digite `git switch ` e escolha uma das branches locais do repositório atual |
| Executar um script do projeto | Digite `pnpm run ` para ver os scripts do `package.json` do projeto |
| Acessar um diretório com vários níveis de subpastas | Digite `cd `, escolha uma pasta de cada vez e pressione Tab para completar o caminho |
| Recuperar um comando da semana passada | Pressione `Ctrl+R` e filtre por projeto, data ou resultado da execução |
| Repetir uma sequência | Se você costuma executar `git commit` após `git add`, o Beluga pode sugerir o comando com base no histórico local. Você decide quando executá-lo. |

## Primeiros passos

O Beluga é um aplicativo que fica na barra de menus do macOS. Abra o Zsh no **Terminal.app, iTerm2, Ghostty, Kaku ou Rex** para ver sugestões ao lado do cursor. Você pode manter o prompt, as cores e a disposição das janelas do terminal como preferir.

**Baixar para macOS** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip) · [Outras versões](https://github.com/SSBun/Beluga/releases/latest)

> **Antes de instalar** — Esta versão tem assinatura ad hoc e ainda não passou pela notarização da Apple. Na primeira vez que você abrir o Beluga, o macOS poderá pedir que você autorize o aplicativo manualmente em “Privacidade e Segurança”. Ao instalar o suporte ao terminal, o Beluga faz uma cópia de segurança de `~/.zshenv`, se o arquivo já existir, e adiciona um bloco de configuração de inicialização que ele próprio gerencia. O shell padrão permanece o mesmo.

1. Descompacte o ZIP, arraste `Beluga.app` para a pasta Aplicativos e abra o aplicativo.
2. Em “Integração de terminais”, localize o terminal que você usa e clique em “Instalar suporte”.
3. Em “Permissões”, abra os ajustes de Acessibilidade do macOS e autorize a instalação atual do Beluga. Volte a “Geral” e confirme que “Autocompletar” está ativado.
4. Abra uma nova aba do Zsh e digite `git sta`. Selecione `status` e pressione Tab. Quando aparecer `git status` na linha de comando, está tudo pronto.

<details>
<summary>As sugestões não aparecem ou você quer desfazer a integração com o terminal?</summary>

Confira se o Beluga está em execução e se a janela atual usa o Zsh em um terminal compatível. Se o painel sumiu após uma atualização, verifique em “Acessibilidade” se o aplicativo autorizado é o que está instalado agora.

Se você instalou a ferramenta de linha de comando em “Integração de terminais”, execute `beluga doctor` em uma nova aba para verificar o serviço, os scripts de inicialização e as permissões. Ao remover a integração com o último terminal, o Beluga exclui o bloco de configuração que gerencia. Se você editou os arquivos de inicialização manualmente, consulte primeiro as [instruções de recuperação](../../终端集成.md).

</details>

### Terminais e compatibilidade

Se não houver um modo salvo, as novas sessões do Zsh usam o ZLE experimental. O Zsh inicia os comandos externos diretamente. Se o painel não aparecer ou houver conflito com um plugin, escolha PTY na integração do terminal e abra uma nova aba.

## Guias e atalhos

<details>
<summary><strong>Consulte a documentação na linha de comando</strong></summary>

## Consulte a documentação na linha de comando

Selecione um comando para ver como usá-lo ao lado da lista de sugestões. Ative ou desative esse recurso em “Geral → Documentação de comandos”. Se não conhecer um parâmetro, leia um trecho do manual local do `man`. Depois, copie um comando dos [exemplos do tldr-pages](../../内置命令示例.md) e adapte-o às suas necessidades. A documentação disponível varia conforme o comando e os manuais instalados no Mac.

O aplicativo inclui as [especificações de autocompletar do Fig](../../内置补全规格.md) mais usadas e exemplos. Você pode consultar esse conteúdo offline desde o primeiro uso. As sugestões dinâmicas podem acionar ferramentas locais que acessam a rede.

### Sugestões de acordo com o projeto

Ao digitar `git `, você pode ver primeiro os comandos que já usou no diretório atual. Ao digitar `git add `, também aparecem sugestões de arquivos da árvore de trabalho. Quando você muda de projeto, o painel de comandos usa o `package.json` e os arquivos de lock próximos ao diretório atual para listar os scripts correspondentes do npm, pnpm ou Yarn.

Em “Geral”, escolha o estilo Classic ou Modern e alterne entre os dez idiomas da interface quando quiser. Se quiser dispensar as sugestões por um tempo, desative o autocompletar pela barra de menus.

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">Veja o preenchimento automático de comandos npm em ação (11 segundos, 1080p)</a></p>

</details>

<details>
<summary><strong>Histórico inteligente e previsão do próximo comando · Salve comandos longos como trechos editáveis</strong></summary>

## Continue de onde parou

### Histórico inteligente e previsão do próximo comando

Só se lembra de que um comando de compilação funcionou na semana passada? Pressione `Ctrl+R`, limite a busca ao “Projeto atual” e selecione “Últimos 7 dias” e “Sucesso”. Pressione `Ctrl+F` para adicionar o comando selecionado aos favoritos ou `Ctrl+T` para salvá-lo como trecho.

Se você costuma executar `git commit` depois de `git add`, o Beluga pode prever o próximo comando com base no histórico local, no projeto e no resultado do comando anterior. Aceitar a previsão apenas insere o comando na linha de edição. Você pode redefinir as previsões sem perder o histórico de comandos.

### Painel de comandos e atalhos

| Atalho padrão | Função no Zsh local |
| --- | --- |
| `Ctrl+G` | Abre o painel de comandos para pesquisar no histórico, nos favoritos, nas previsões, nos scripts do projeto, nos trechos e nas ferramentas de linha de comando cadastradas |
| `F2` | Alterna entre as fontes de sugestões no painel de comandos |
| `Enter` / `Esc` | `Enter` insere o item selecionado no painel. `Esc` fecha o painel e restaura o texto original e a posição do cursor |
| `Ctrl+R` | Abre a busca no histórico |
| `Ctrl+X` e depois `n` | Aceita a previsão do próximo comando |

Em “Atalhos”, você pode gravar, desativar ou redefinir as combinações de teclas para abrir o painel, pesquisar no histórico e aceitar previsões. As alterações valem a partir da próxima sessão do terminal. Os atalhos personalizados já configurados no Zsh têm prioridade.

### Salve comandos longos como trechos editáveis

Em “Fragmentos”, crie um trecho, defina `glog` como palavra de ativação e use a linha abaixo como modelo.

```text
git log --author="${1:nome}" --since="${2:1 week ago}" --oneline${0}
```

Digite `glog` no terminal e aceite o trecho para editar o nome do autor. Pressione Tab para ir até o período e Shift+Tab para voltar. `${0}` define a posição final do cursor. Você pode importar e exportar trechos em JSON e restringir o uso de um trecho a um projeto e seus subdiretórios.

</details>

<details>
<summary><strong>Autocompletar via SSH (Experimental)</strong></summary>

## Autocompletar via SSH

Em “Integração de terminais”, instale a ferramenta de linha de comando `beluga` e abra uma nova aba. Em “Conclusão via SSH”, confirme que o painel está ativado. Em seguida, conecte-se a um servidor Linux de confiança.

```sh
beluga ssh user@host
```

Digite `docker lo` e selecione `logs` nas sugestões. Para listar todos os contêineres, digite `docker container ls --al` e veja o que faz a opção `--all`.

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![O painel remoto sugere load, login, logout e logs](../../images/docker.png) | ![O painel remoto mostra que --all lista todos os contêineres](../../images/nested2.png) |

**Recurso experimental** — Os comandos e as opções vêm das especificações incluídas no aplicativo. O Zsh remoto procura arquivos e diretórios. Uma sugestão estática pode aparecer mesmo que a ferramenta não esteja instalada no servidor. Por enquanto, o recurso aceita apenas um nível de conexão e exige que o servidor permita o encaminhamento de sockets Unix via SSH. Não é preciso manter um serviço em execução. O comando `ssh` comum continua funcionando como antes. [Consulte os requisitos de conexão e o alcance das permissões](../../终端集成.md#ssh-远程补全原型).

Na sessão remota, use `Ctrl+N` e `Ctrl+P` para navegar pelas sugestões, Tab para inserir a seleção e `Ctrl+G` para fechar o painel. Os atalhos já configurados no Zsh podem interferir nos atalhos remotos. Desativar a opção de SSH só afeta novas conexões.

</details>

<details>
<summary><strong>Sugestões personalizadas · Adicionar sugestões para uma ferramenta da equipe</strong></summary>

## Sugestões personalizadas

### Defina regras no editor visual ou em JSON

Suponha que sua equipe use `mycli deploy --env` para escolher o ambiente de implantação. Salve a regra abaixo em um arquivo JSON. Em “Extensões”, importe a regra, revise-a e ative-a. Ao digitar `mycli deploy --env pr`, você verá `production` entre as sugestões.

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

As regras importadas ficam desativadas por padrão. Elas não podem executar scripts arbitrários e precisam de permissão específica para listar o conteúdo de diretórios. Você também pode começar pelos [exemplos de regras da comunidade](../../../extensions/README.md).

### Use as ferramentas que você já tem para obter descrições dos parâmetros

- **Consultar a ajuda local** — Em “Extensões → Ajuda de programas confiáveis”, informe o caminho absoluto do programa. Quando você clica para ler ou atualizar a ajuda, o Beluga executa o programa com `--help` e as permissões do usuário atual. Durante o uso normal, as sugestões usam os resultados salvos. Adicione apenas programas de confiança.
- **Criar um rascunho de regra com IA** — Clique no ponto de interrogação da página de extensões e copie o prompt de geração de regras. Remova os dados sensíveis do texto de ajuda antes de enviá-lo ao assistente de sua escolha. Depois, revise e importe o JSON gerado. O Beluga não envia esse conteúdo automaticamente.
- **Usar regras via SSH** — Por padrão, o Beluga não compartilha regras personalizadas. Para permitir que a sessão consulte as sugestões estáticas globais de `mycli`, ative a regra global correspondente e execute `beluga ssh --extension mycli user@host`. A conexão não compartilha regras de projeto nem permissões de acesso a diretórios locais.

<p align="center"><img src="../../images/custom.png" width="360" alt="Em uma sessão SSH, o Beluga sugere production para o parâmetro de ambiente do mycli"></p>

</details>

<details>
<summary><strong>Sincronização entre Macs</strong></summary>

## Sincronização entre Macs

Em “Sincronização”, escolha uma pasta gerenciada pelo seu serviço de armazenamento em nuvem. Crie o diretório de sincronização no primeiro Mac e conecte o outro Mac a esse diretório. O formato padrão usa criptografia. Guarde a chave de recuperação separadamente em um gerenciador de senhas. O serviço de nuvem que você já usa transfere os arquivos.

- Você pode sincronizar o idioma da interface, o estilo do autocompletar, a preferência de exibição da documentação e os atalhos. Selecione os trechos globais e as extensões globais separadamente para incluí-los.
- Você pode sincronizar na hora ou configurar a verificação do diretório a cada 30 segundos. Em caso de conflito, escolha qual versão manter.
- O histórico de comandos, as configurações específicas de cada projeto e as autorizações de ferramentas de linha de comando confiáveis ficam no Mac. Use JSON sem criptografia apenas em diretórios privados de confiança. Quem tem permissão de leitura pode ver o conteúdo e quem tem permissão de gravação pode alterá-lo.

A sincronização vem desativada. A transferência pela nuvem entre dois Macs físicos ainda não foi totalmente validada. Faça uma cópia de segurança antes do primeiro uso. [Consulte o guia de sincronização](../../多设备同步.md).

</details>

<details>
<summary><strong>Estatísticas de uso</strong></summary>

## Estatísticas de uso

Na última semana, você aceitou mais comandos do histórico ou sugestões de caminhos? Em “Estatísticas de uso”, escolha os últimos 7 dias, os últimos 30 dias ou todo o período. Veja quantas sugestões aceitou, quantos caracteres deixou de digitar, em quantos dias usou o recurso e de onde vieram as sugestões. A estimativa de tempo economizado considera uma velocidade de digitação de 4 caracteres por segundo.

<p align="center"><img src="../../images/usage.png" width="580" alt="Tela de estatísticas com a evolução do número de sugestões aceitas por data e a porcentagem por origem"><br><sub>Estatísticas de uso com dados de demonstração.</sub></p>

</details>

<details>
<summary><strong>Privacidade, permissões e atualizações</strong></summary>

## Privacidade, permissões e atualizações

| Recurso | Como o Beluga funciona |
| --- | --- |
| Acessibilidade | Identifica o terminal ativo e exibe o painel perto do cursor de texto. Sem permissão ou quando o foco é incerto, pode haver limitações na exibição e na inserção de sugestões. |
| Histórico inteligente | Com o registro ativado, o Beluga salva localmente os comandos executados e os diretórios de trabalho. Você pode ajustar o prazo de retenção, desativar a ordenação por histórico ou apagar os registros. Desativar o registro mantém os dados anteriores. |
| Modo privado | Pausa o registro do histórico, as recomendações baseadas nele e as estatísticas de uso. Também oculta o histórico existente. Ao sair do modo privado ou reiniciar o aplicativo, as configurações anteriores voltam a valer. O próprio Zsh ainda pode registrar comandos. |
| Estatísticas de uso | Vêm ativadas. O Beluga soma as ocorrências e os caracteres por data e origem apenas no Mac, sem salvar comandos ou caminhos. Você pode pausar a coleta ou apagar as estatísticas de forma independente. |
| Acesso à rede | Ferramentas que geram sugestões dinâmicas, conexões SSH, verificações de atualizações e o serviço de nuvem escolhido podem acessar a rede. A versão antiga v0.3.0 também baixa as especificações de autocompletar que faltam. |

As atualizações automáticas vêm desativadas. Quando você ativa o recurso, o Beluga procura, baixa e verifica as atualizações em segundo plano. A instalação ocorre quando você encerra o aplicativo normalmente. Na próxima vez que abrir o Beluga manualmente, você já estará usando a nova versão. Você também pode buscar atualizações pela barra de menus ou em “Sobre”. [Saiba mais sobre as atualizações automáticas](../../自动更新.md).

</details>

<details>
<summary><strong>Verifique a conexão com o terminal</strong></summary>

## Verifique a conexão com o terminal

Quando o Beluga reinicia, os auxiliares locais de terminal compatíveis com a reconexão tentam restabelecer a conexão. Na página “Desenvolvedor”, você pode consultar as sessões, os diretórios de trabalho e o estado de execução. Depois de atualizar o auxiliar ou a integração com o shell, abra uma nova aba. As abas já abertas continuam usando o programa anterior.

| Comando | Função |
| --- | --- |
| `beluga status` | Verifica se o serviço local está disponível |
| `beluga doctor` | Verifica o auxiliar do terminal, a configuração de inicialização e as permissões de Acessibilidade |
| `beluga doctor --fix` | Faz uma cópia de segurança dos scripts que reconhece como gerados automaticamente e tenta corrigir caminhos antigos do aplicativo |

</details>

## Como contribuir

Para começar, crie uma regra para uma ferramenta de linha de comando que você conhece bem. Inclua um exemplo do que digitar, as sugestões esperadas e a versão da ferramenta para que outras pessoas possam reproduzir o resultado. Se encontrar algum problema com o autocompletar, informe as versões do macOS, do terminal e do Beluga no [GitHub Issues](https://github.com/SSBun/Beluga/issues). Antes de enviar capturas de tela ou logs, remova dados de contas, chaves, caminhos privados e o histórico de comandos.

<details>
<summary><strong>Como executar a partir do código-fonte</strong></summary>

### Como executar a partir do código-fonte

Instale o Node.js 22, o pnpm 9.11.0, o Rust 1.91 ou superior e as ferramentas de linha de comando do Xcode (Xcode Command Line Tools). A primeira instalação das dependências exige acesso à internet.

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` inicia apenas o frontend. Para depurar o aplicativo empacotado localmente, execute `pnpm build:app`. Antes de enviar alterações, execute `pnpm check` para verificar os recursos de idioma e o código TypeScript.

[Índice da documentação](../../README.md) · [Integração de terminais](../../终端集成.md) · [Atualizações automáticas](../../自动更新.md) · [Arquitetura e validação](../../功能与验证.md)

</details>

## Agradecimentos e licenças

O mecanismo de autocompletar do Beluga deriva do [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Agradecemos às comunidades do [Fig](https://github.com/withfig/autocomplete), do [Alacritty](https://github.com/alacritty/alacritty), do [Tauri](https://github.com/tauri-apps/tauri) e do [tldr-pages](https://github.com/tldr-pages/tldr).

O código do projeto está disponível sob a licença [MIT](../../../LICENSE.MIT) ou [Apache-2.0](../../../LICENSE.APACHE). Os componentes e materiais de terceiros seguem [suas respectivas licenças](../../../public/licenses/). Os exemplos do tldr-pages usam a licença [CC BY 4.0](../../../public/licenses/tldr.md). As licenças do código não concedem direitos adicionais de redistribuição nem direitos de marca sobre a imagem da baleia-branca.
