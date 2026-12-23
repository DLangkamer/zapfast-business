# ZapFast Business

[![Release](https://img.shields.io/github/v/release/DLangkamer/zapfast-business?label=vers%C3%A3o)](https://github.com/DLangkamer/zapfast-business/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows)](https://github.com/DLangkamer/zapfast-business/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

**Um segundo ZapFast, isolado, para usar com outra conta — incluindo WhatsApp Business.**

O ZapFast Business é um fork independente do [ZapFast original](https://github.com/crmne/zapfast), criado para funcionar ao lado dele no Windows. Ele mantém executável, instalação, sessão, histórico, configurações, cache, logs, credenciais, atalhos, inicialização automática e controle de instância próprios.

## Baixar para Windows

Baixe o instalador na página de [releases do ZapFast Business](https://github.com/DLangkamer/zapfast-business/releases/latest). Ele instala em:

```text
%LOCALAPPDATA%\Programs\ZapFast Business\
```

A instalação não substitui nem reutiliza dados do ZapFast, FastsApp ou FastWhatsApp. O desinstalador remove somente o programa Business. Desde a versão 0.17.1, o aplicativo verifica exclusivamente as releases assinadas deste repositório.

### Recursos desta edição

- Funciona simultaneamente com o ZapFast pessoal (isolamento completo de dados, credenciais e execução).
- **Disparo em Massa Inteligente**: cole listas de telefones (um por linha, vírgulas ou ponto-e-vírgula) com higienização automática e adição do DDI 55 para números brasileiros sem prefixo.
- **Listas de Transmissão Segmentadas**: crie, edite e organize listas customizadas de contatos e grupos com envio em lote direcionado.
- **Áudio PTT Autêntico**: suporte a envio de arquivos de áudio (.mp3, .ogg, .wav, .m4a) entregues como notas de voz legítimas do WhatsApp com waveform de 64 barras.
- **Agendamento com Calendário Visual**: selecione data, hora e minutos com atalhos de tempo (+15m, +30m, +1h, +3h, Amanhã 09:00), tanto para mensagens individuais quanto para disparos em massa.
- **Envio Intercalado Anti-Bloqueio**: configure intervalos seguros de envio (5s a 2 min) com cálculo dinâmico da estimativa total de tempo.
- **Contadores de Agendamentos**: badges e botões de calendário na lista de conversas e no cabeçalho indicam mensagens programadas e facilitam o reagendamento.
- Sincroniza etiquetas do WhatsApp Business, inclusive em grupos.
- Sincroniza e gerencia respostas rápidas; digite `/` numa conversa para localizar uma.
- Mantém dados e credenciais totalmente separados no Windows.
- Recebe atualizações assinadas pelo canal próprio do ZapFast Business.

> **Origem e créditos:** este projeto preserva a licença MIT, os créditos e os avisos de terceiros do ZapFast. “Business” identifica a segunda instalação e não significa que esta seja uma versão oficial da Meta ou do projeto original. WhatsApp é marca da Meta Platforms, Inc. Este fork não é afiliado nem endossado pela Meta ou pelos mantenedores do ZapFast.

Para detalhes técnicos de isolamento, compilação e manutenção, consulte [BUSINESS.md](BUSINESS.md). O passo a passo completo para incorporar atualizações do projeto original, validar, criar commits e publicar releases está em [docs/BUSINESS-MAINTENANCE.md](docs/BUSINESS-MAINTENANCE.md).

---

## Documentação do projeto original

A documentação abaixo acompanha o upstream para facilitar futuras atualizações. Links de download e instruções de instalação nela podem se referir ao ZapFast original.

<h1 align="center">ZapFast</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A lightweight WhatsApp app for Linux, macOS, and Windows.</p>

<p align="center">
  <a href="https://zapfast.rocks/download/"><strong>Download</strong></a> ·
  <a href="https://zapfast.rocks/getting-started/">Getting started</a> ·
  <a href="https://zapfast.rocks/using-zapfast/">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <a href="https://zapfast.rocks/download/"><img src="https://img.shields.io/badge/Linux_%C2%B7_macOS_%C2%B7_Windows-24292f" alt="Linux, macOS, and Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
</p>

ZapFast is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In our Linux test it opens in under a second and uses about 200 MB of
idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](https://zapfast.rocks/benchmarks/).

The interface is available in English, Chinese (Simplified and Traditional),
Dutch, French, German, Indonesian, Italian, Javanese, Polish, Portuguese
(Brazil and Portugal), Russian, Spanish, Sundanese, and Turkish.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light.png">
  <img src="docs/screenshot.png" alt="ZapFast showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview">
</picture>

<details>
<summary><strong>Watch ZapFast in action</strong></summary>

https://github.com/user-attachments/assets/2bf86b54-45fc-4add-8de7-c426c3cdad9b

</details>

[Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

On Linux and macOS, run:

```sh
curl -fsSL https://zapfast.rocks/install | sh
```

On Linux it adds Plenty's signed package repository and installs ZapFast,
so it updates with your system; on a Mac it uses Homebrew. On Windows, run
the installer from the [Download page](https://zapfast.rocks/download/#windows).
If none of that fits, the Download page has
[every other way to install](https://zapfast.rocks/download/#if-the-installer-doesnt-work),
and [Getting started](https://zapfast.rocks/getting-started/) shows how to
build from source.

## Link your phone

1. Open ZapFast. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what ZapFast has already stored. See
[Getting started](https://zapfast.rocks/getting-started/) for the full
walkthrough and [How it links](https://zapfast.rocks/how-it-links/) for the
details.

## Guides and help

The complete guide lives at **[zapfast.rocks](https://zapfast.rocks/)**.

| You want to… | Read |
|---|---|
| Know what ZapFast does and does not do yet | [What is ZapFast?](https://zapfast.rocks/what-is-zapfast/) |
| Link your phone or build from source | [Getting started](https://zapfast.rocks/getting-started/) |
| Learn messages, stickers, polls, and shortcuts | [Using ZapFast](https://zapfast.rocks/using-zapfast/) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](https://zapfast.rocks/settings-and-files/) |
| Make your own theme | [Making a theme](https://zapfast.rocks/themes/) |
| Understand what stays on this computer | [How it links](https://zapfast.rocks/how-it-links/) |
| Understand account risk | [Account safety](https://zapfast.rocks/what-is-zapfast/#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/crmne/zapfast/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux, macOS and Windows. ZapFast keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## More native apps

**Want Spotify just as fast and native?** [Spotifast](https://spotifast.rocks)
is ZapFast's sibling. Both are built on
[fastframe](https://fastframe.dev).

## Acknowledgements

ZapFast uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) typeface and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

ZapFast is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).

## Star history

<a href="https://www.star-history.com/?repos=crmne%2Fzapfast&amp;type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date&amp;theme=dark">
    <img alt="ZapFast GitHub stars over time" src="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date">
  </picture>
</a>
