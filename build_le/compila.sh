#!/bin/sh
# compila.sh: compila lite-editor en Linux y lo instala en ~/.local/bin (o en la carpeta de LE_DESTINO).
# Necesita Rust, GTK 3 y WebKitGTK 4.1 (en Ubuntu: libgtk-3-dev libwebkit2gtk-4.1-dev). Para el LSP, python3.
set -e
cd "$(dirname "$0")"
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
