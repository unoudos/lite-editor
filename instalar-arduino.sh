#!/bin/sh
# Instala arduino-cli (descarga oficial) en ~/.local/bin y prepara el núcleo AVR. lite y lite-editor lo encuentran ahí.
set -e
mkdir -p "$HOME/.local/bin"
curl -fsSL https://raw.githubusercontent.com/arduino/arduino-cli/master/install.sh | BINDIR="$HOME/.local/bin" sh
"$HOME/.local/bin/arduino-cli" core update-index
"$HOME/.local/bin/arduino-cli" core install arduino:avr
echo "Listo. Si no ves el puerto serie: sudo usermod -aG dialout \$USER (y reinicia la sesion)."
case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) echo "Añade ~/.local/bin a tu PATH para usar arduino-cli desde la consola." ;; esac
