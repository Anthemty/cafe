# cafe

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | Português (BR) | [Русский](README.ru.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![macOS](https://img.shields.io/badge/platform-macOS%2012%2B-blue.svg)](https://www.apple.com/macos)
[![Made with objc2](https://img.shields.io/badge/built%20with-objc2-9cf)](https://docs.rs/objc2)

> Seu Mac não tira uma soneca — por isso o nome é **cafe**. ☕

Uma ferramenta minúscula na barra de menus do macOS para evitar o sono durante
sessões de codificação com agentes.

Cansado do seu Mac cochilar enquanto um agente de código trabalha por muito
tempo? O **cafe** coloca uma xícara de café na sua barra de menus. Clique,
escolha um modo e o seu Mac fica acordado até você desligar. A cor do ícone
mostra o estado de relance — nunca mais adivinhar se o `caffeinate` ainda está
rodando.

Construído em Rust puro sobre o `caffeinate` do sistema, **sem web view** e
**sem dependências** além do próprio macOS — só um binário de ~1 MB que vive
na sua barra de menus.

---

## Funcionalidades

- **Três modos** (mutuamente exclusivos, no menu):
  | Modo | Flags do `caffeinate` | Cor do ícone | Efeito |
  |------|-----------------------|--------------|--------|
  | **Desligado** | — | contorno cinza | sem prevenção de sono |
  | **Somente inatividade** | `-i` | âmbar suave | evita o sono por inatividade; a tela pode escurecer |
  | **Inatividade + tela** | `-di` | coral suave | evita o sono **e** mantém a tela ligada |
- **Sessões com timer** — mantenha acordado por 30 min / 1 h / 2 h, ou escolha
  **Personalizar…** (1–1440 minutos). O timer se aplica ao **modo atualmente
  selecionado** (ou ao último ativado). Enquanto roda, o tempo restante corre
  ao vivo ao lado da xícara (`12:34` ou `1:23:45`) e no cabeçalho do menu; o
  app se desarma sozinho no prazo.
- **Luzes de agentes online** — o menu mostra quais agentes de código estão
  rodando, cada um com seu ponto de cor: 🟠 Claude · 🟢 Codex · 🔵 WorkBuddy ·
  🟣 ZCode · 🟡 OpenCode. Online = aceso; offline = a linha fica oculta. Os
  processos são lidos direto do kernel (caminho do executável e argumentos), a
  cada abertura do menu e a cada 60 s em segundo plano.
- **Atalho global** — `Ctrl+Alt+C` alterna os três modos de qualquer app.
- **Auto: vigiar agentes** *(opcional)* — ativa Inatividade + tela enquanto um
  agente vigiado trabalha e desativa cerca de um minuto depois que ele sai. Contam
  as sessões de linha de comando. Os apps de desktop do Claude, Codex/ChatGPT e
  OpenCode só acendem a linha: deixá-los abertos não mantém o Mac acordado. Para
  WorkBuddy e ZCode, sem sessão separada, o app aberto conta.
- **Abrir no login** — interruptor no menu (baseado em LaunchAgent).
- **Proteção de bateria e avisos** — na bateria com 20 % ou menos, o cafe desliga
  a prevenção de sono. Ele avisa disso, do fim de uma sessão com timer e se o
  `caffeinate` parar inesperadamente.
- **Arquivo de configuração** — `~/Library/Application Support/cafe/config.json`,
  lido ao abrir: `low_battery_percent` (0 desativa), `hotkey` (ex.
  `ctrl+alt+KeyC`, vazio desativa) e `watch_agents`. A primeira execução segue o
  idioma do sistema. Fechar a tampa ainda coloca o Mac para dormir.
- **Bilíngue chinês/inglês** — o item de menu “语言:中文 / Language: English”
  alterna a interface entre chinês e inglês com um clique (menu, tooltip,
  contagem regressiva); a escolha é salva. A UI do app atualmente suporta
  chinês/inglês.
- **Estado de relance** — uma xícara vazada significa desligado e acompanha o
  tema claro ou escuro da barra; uma xícara cheia âmbar ou coral significa
  ativo.
- **Nenhum processo órfão.** O filho `caffeinate` é rastreado e encerrado a
  cada troca de modo e ao sair/entrar em pânico (garantia de `Drop`). Os
  filhos também recebem `-w <cafe pid>`, então nem um `kill -9` no cafe deixa
  prevenção de sono órfã.
- **UI honesta.** Se alguém matar o `caffeinate` por fora, o ícone volta para
  Desligado em segundos em vez de mentir.
- **Só barra de menus.** Roda como accessory — sem ícone no Dock, sem janela
  principal.
- **Binário universal** — um `.app` para Apple Silicon e Intel Mac.

## Requisitos

- macOS 12.0 (Monterey) ou mais recente
- Rust 1.85+ (apenas para compilar do código-fonte)

## Instalação

### Opção A — compilar o bundle `.app` (recomendada)

```sh
git clone https://github.com/Anthemty/cafe.git
cd cafe
./make-app.sh          # produz dist/cafe.app
open dist/cafe.app
```

O app que você compila é assinado ad-hoc e abre direto. O baixado em Releases não
é notarizado e é bloqueado na primeira vez: abra **Ajustes do Sistema →
Privacidade e Segurança** e clique em **Abrir Mesmo Assim**.

### Opção B — executar o binário direto

```sh
cargo build --release
./target/release/cafe
```

Uma xícara de café aparece na barra de menus. Clique, escolha um modo e o seu
Mac fica acordado até voltar para **Desligado** ou sair.

> 💡 O binário direto não tem ícone de app; para a experiência completa (ícone,
> nome correto no Forçar Encerrar, comportamento LSUIElement limpo), use
> `make-app.sh`.

## Como funciona

O cafe cria e supervisiona um único processo filho `caffeinate`, reiniciando-o
com flags diferentes a cada troca de modo:

```
troca de modo ──► Supervisor::enter(mode) ──► mata o filho antigo ──► cria um novo
                                                  │
             (flags do caffeinate vindas de Mode::caffeinate_args)
```

A máquina de estados, a detecção de agentes e o supervisor são Rust puro com testes
unitários; a camada AppKit continua fina.

## Estrutura do projeto

```
src/
  main.rs         ponto de entrada, atalho global
  app.rs          estado ↔ supervisor ↔ UI
  controller.rs   callbacks do AppKit
  menu.rs         construção do menu
  dialog.rs       diálogo do timer
  session.rs      máquina de estados pura
  supervisor.rs   ciclo de vida do caffeinate
  agents.rs       detecção de agentes
  state.rs        modos, textos, configuração
  login.rs        abrir no login
  system.rs       bateria, avisos, idioma
  icon.rs         ícones de xícara e pontos
make-app.sh       Compila o .app e gera o ícone do app
resources/        Recursos de ícone gerados (AppIcon.icns)
```

## Desenvolvimento

```sh
cargo build         # build de debug
cargo test          # testes unitários
cargo clippy        # lint
./make-app.sh       # .app de release
```

## Por que não simplesmente `caffeinate -i &`?

Pode — mas você vai esquecer que ele está rodando, sair para a noite e voltar
para um notebook quente com a bateria morta. O cafe deixa o estado **visível**
(a cor do ícone) e desligar vira trivial.

## Roadmap

Possíveis adições futuras (ainda não implementadas):
- [ ] Homebrew tap
- [ ] Builds assinadas/notarizadas

## Contribuir

Contribuições são bem-vindas! Abra primeiro uma issue para discutir o que quer
mudar. Rode `cargo fmt`, `cargo clippy` e `cargo test` antes de enviar.

## Licença

Este projeto é distribuído sob a [Licença MIT](LICENSE).

Copyright © 2026 [Anthemty](https://github.com/Anthemty).
