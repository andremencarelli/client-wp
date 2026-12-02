# WhatsApp Linux (`io.github.andremencarelli.client-wp`)

Cliente desktop do WhatsApp para Linux desenvolvido com **Tauri v2** (Rust + WebKitGTK), com empacotamento para **Flatpak** e **AppImage**.

## Pré-requisitos no Linux / WSL2 (Ubuntu/Debian)

Para compilar e executar no Ubuntu (incluindo WSL2 com WSLg):

```bash
sudo apt update
sudo apt install -y \
  build-essential curl wget file libssl-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf
```

Instalar Rust + Tauri CLI:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install tauri-cli --version "^2"
```

## Desenvolvimento e Build

```bash
# Verificar compilação Rust
cargo check --manifest-path src-tauri/Cargo.toml

# Executar em modo desenvolvimento (requer WSLg ou sessão gráfica Linux)
cargo tauri dev

# Gerar AppImage
cargo tauri build --bundles appimage
```

## Flatpak

```bash
flatpak-builder --user --install --force-clean build-dir packaging/flatpak/io.github.andremencarelli.client-wp.yml
flatpak run io.github.andremencarelli.client-wp
```
