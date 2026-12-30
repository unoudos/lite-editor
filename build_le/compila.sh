#!/bin/sh
# compila.sh: compila lite-editor en Linux y lo instala en ~/.local/bin (o en la carpeta de LE_DESTINO).
# Necesita Rust. GTK 3 y WebKitGTK 4.1 los instala si faltan. Para el LSP, python3.
set -e
cd "$(dirname "$0")"
# Librerías de desarrollo: si faltan, se instalan (pide la contraseña de sudo)
if ! { command -v cc && command -v pkg-config && pkg-config --exists gtk+-3.0 webkit2gtk-4.1; } >/dev/null 2>&1; then
    echo "Faltan librerías para compilar: instalándolas..."
    SUDO=""; [ "$(id -u)" -ne 0 ] && SUDO="sudo"
    if command -v apt-get >/dev/null 2>&1; then
        # Lock::Timeout: si Ubuntu está actualizando solo, espera en vez de fallar
        APT="apt-get -o DPkg::Lock::Timeout=600"
        P="build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev"
        $SUDO $APT install -y $P || { $SUDO $APT update && $SUDO $APT install -y $P; }
    elif command -v dnf >/dev/null 2>&1; then
        $SUDO dnf install -y gcc pkgconf-pkg-config gtk3-devel webkit2gtk4.1-devel
    elif command -v pacman >/dev/null 2>&1; then
        $SUDO pacman -S --needed --noconfirm base-devel gtk3 webkit2gtk-4.1
    else
        echo "No conozco este gestor de paquetes: instala gcc, pkg-config, GTK 3 y WebKitGTK 4.1 (paquetes -dev)"
        exit 1
    fi
fi
# Rust recién instalado: aún no está en el PATH de esta terminal
command -v cargo >/dev/null 2>&1 || { [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"; } || true
command -v cargo >/dev/null 2>&1 || { echo "Falta Rust: instálalo desde https://rustup.rs y repite"; exit 1; }
mkdir -p src
cp ../lite_editor.htv ../icon.ico ../lsp-bridge.py src/
cp ../lite-editor-launcher.rs src/main.rs
cargo build --release
D="${LE_DESTINO:-$HOME/.local/bin}"
mkdir -p "$D" "$HOME/.local/share/applications" "$HOME/.local/share/icons"
install -m 755 target/release/lite-editor "$D/lite-editor"
cp ../icon.ico "$HOME/.local/share/icons/lite-editor.ico"
cat > "$HOME/.local/share/applications/lite-editor.desktop" <<FIN
[Desktop Entry]
Type=Application
Name=lite-editor
Exec="$D/lite-editor" %F
Icon=$HOME/.local/share/icons/lite-editor.ico
Categories=Development;TextEditor;
Terminal=false
FIN
echo "lite-editor instalado en $D"
