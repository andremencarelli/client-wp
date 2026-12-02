# Planejamento Fechado — Cliente WhatsApp para Linux (Tauri v2)

Decisões definidas:
- **Abordagem:** Wrapper WebView (`web.whatsapp.com` com ponte nativa)
- **Stack:** **Tauri v2** (Rust + WebKitGTK no Linux)
- **Distribuição prioritária:** **Flatpak** (Flathub) e **AppImage**

---

## 1. Arquitetura Técnica (Tauri v2 + Linux)

```
┌─────────────────────────────────────────────────────────────┐
│                    WebKitGTK WebView                        │
│  - Carrega https://web.whatsapp.com                         │
│  - User-Agent atualizado (compatível com WhatsApp Web)      │
│  - Scripts de inicialização (interceptação de Notification, │
│    badges de não lidas, detecção de tema e atalhos)         │
└──────────────────────────┬──────────────────────────────────┘
                           │ Tauri IPC / Events
┌──────────────────────────▼──────────────────────────────────┐
│                 Core Rust (src-tauri)                       │
│  - Gerenciamento de janela e estado (window-state)          │
│  - Single Instance (tauri-plugin-single-instance)           │
│  - Notificações nativas via D-Bus / XDG Portal              │
│  - System Tray (StatusNotifierItem / tray-icon)             │
│  - Persistência de cookies/sessão em XDG Data               │
│  - Configs do usuário (tema, fechar p/ bandeja, autostart)  │
└─────────────────────────────────────────────────────────────┘
```

### Crates e Plugins Principais
- `tauri` (v2): Core da aplicação, janelas e IPC.
- `tauri-plugin-single-instance`: Garante apenas uma instância aberta; clicar no ícone novamente foca a janela existente.
- `tauri-plugin-window-state`: Salva tamanho, posição e estado maximizado.
- `tauri-plugin-autostart`: Gerencia `.desktop` em `~/.config/autostart/`.
- `tauri-plugin-notification` / `notify-rust` (ou `ashpd`): Notificações nativas com suporte a ações no Linux.
- `ksni` ou `tray-icon` (via Tauri Tray): Ícone na bandeja usando **StatusNotifierItem (SNI)** para compatibilidade com Wayland/KDE/GNOME/Hyprland.
- `ashpd`: Acesso a XDG Desktop Portals (detecção de tema claro/escuro `color-scheme`, seletor de arquivos nativo e links externos).

---

## 2. Particularidades Críticas do Linux (WebKitGTK)

1. **User-Agent:** O WhatsApp Web bloqueia WebKitGTK padrão se o User-Agent não for reconhecido. Deve-se configurar um User-Agent de navegador moderno suportado (ex.: Chrome/Edge/Safari Linux/Desktop compatível).
2. **Permissões de Mídia (WebRTC / Microfone / Câmera):**
   - Configurar `webkit2gtk` para conceder permissões de mídia sob demanda do usuário (via evento `permission-request` do WebKit).
   - Garantir acesso ao PipeWire/PulseAudio no ambiente Flatpak.
3. **Codecs de Áudio/Vídeo (Opus, H.264, AAC):**
   - No sistema host, depende de `gstreamer1.0-plugins-good/bad/ugly/libav`.
   - No **Flatpak**, usar runtime `org.gnome.Platform` (ou `org.freedesktop.Platform` + `ffmpeg-full`), garantindo suporte completo a notas de voz e vídeos.
4. **Wayland vs X11:**
   - Testar renderização WebKitGTK no Wayland (atenção a `WEBKIT_DISABLE_DMABUF_RENDERER` caso haja glitches em GPUs NVIDIA, tratando de forma configurável se necessário).

---

## 3. Estrutura do Repositório

```text
client-wp/
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/          # Permissões granulares do Tauri v2
│   ├── icons/                 # Ícones PNG/SVG multi-resolução
│   └── src/
│       ├── main.rs
│       ├── lib.rs             # Setup de plugins, janela e lifecycle
│       ├── tray.rs            # System Tray (SNI) e menu de contexto
│       ├── notifications.rs   # Ponte de notificações nativas
│       ├── webview_bridge.rs  # Injeção JS (unread count, Notification API)
│       └── config.rs          # Preferências (XDG config)
├── src/                       # Assets locais (tela de erro offline, settings modal)
├── assets/
│   ├── io.github.<user>.client-wp.desktop
│   └── io.github.<user>.client-wp.metainfo.xml
├── packaging/
│   ├── flatpak/
│   │   └── io.github.<user>.client-wp.yml
│   └── appimage/
└── .github/workflows/
    └── build-linux.yml        # CI: cargo check/clippy, AppImage e Flatpak
```

---

## 4. Roadmap de Execução

### Fase 0 — Bootstrap & PoC WebKitGTK
- Inicializar projeto Tauri v2 em `src-tauri/` sem dependências pesadas de frontend (HTML/JS mínimo apenas para telas auxiliares e injeção).
- Configurar janela apontando para `https://web.whatsapp.com` com User-Agent válido e persistência de dados em `~/.local/share/client-wp/`.
- Validar: login via QR Code, persistência após fechar/reabrir, reprodução de áudio e envio de imagem.

### Fase 1 — Integração Desktop Essencial (MVP)
- Implementar `single-instance` e `window-state`.
- Interceptar `window.Notification` via script injetado para disparar notificações nativas via Rust (com foco automático na janela ao clicar na notificação).
- Extrair contador de mensagens não lidas do título/DOM e atualizar badge/ícone do System Tray.
- Implementar "Fechar para a bandeja" (`CloseRequested` -> `hide()`) com menu *Abrir* / *Sair* no Tray.

### Fase 2 — Polimento Linux & Preferências
- Janela/overlay de configurações locais (atalho `Ctrl+,`):
  - Iniciar minimizado na bandeja.
  - Iniciar com o sistema (`autostart`).
  - Fechar janela minimiza para bandeja vs encerra app.
  - Corretor ortográfico (habilitar spellcheck no WebKitGTK com idiomas configurados).
- Sincronização de tema claro/escuro com `xdg-desktop-portal` (`color-scheme`).
- Tratamento de estado offline (tela amigável com botão de reconexão automática).

### Fase 3 — Empacotamento (Flatpak & AppImage)
- Criar arquivos `.desktop` e `metainfo.xml` seguindo especificações do Freedesktop/Flathub.
- Escrever manifesto **Flatpak** (`org.gnome.Platform` + `org.freedesktop.Sdk.Extension.rust-stable`) com permissões mínimas (`--share=network`, `--socket=wayland`, `--socket=fallback-x11`, `--socket=pulseaudio`, `--device=dri`, `--talk-name=org.kde.StatusNotifierWatcher`, `--talk-name=org.freedesktop.Notifications`).
- Configurar build de **AppImage** (via `tauri build --bundles appimage` ou `linuxdeploy` em CI Ubuntu LTS para máxima compatibilidade de `glibc`).
- Configurar GitHub Actions para gerar ambos os artefatos automaticamente a cada release/tag.

---

## 5. Próximo Passo
Nenhuma linha de código foi escrita ainda. Se estiver de acordo com este plano, podemos iniciar pela **Fase 0 (Bootstrap & PoC Tauri v2)**.
