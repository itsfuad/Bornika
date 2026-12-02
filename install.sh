#!/bin/bash
set -e

echo "============================================="
echo "  Installing Bornika (Pre-built Release)     "
echo "============================================="

install_dir=$(mktemp -d)
trap 'rm -rf "$install_dir"' EXIT

# 1. Download the latest release
echo "--> Downloading latest release..."
curl -fsSL -o "$install_dir/bornika-daemon.tar.gz" "https://github.com/itsfuad/Bornika/releases/latest/download/bornika-daemon.tar.gz"

# 2. Extract the binary and prepare its matching IBus component
echo "--> Extracting release..."
tar -xzf "$install_dir/bornika-daemon.tar.gz" -C "$install_dir"
if [ ! -f "$install_dir/bornika.xml.template" ]; then
    # Releases before v0.0.8 ship only the Unicode daemon, with no template in the archive.
    curl -fsSL -o "$install_dir/bornika.xml.template" "https://raw.githubusercontent.com/itsfuad/Bornika/v0.0.7/component/bornika.xml.template"
fi
sed "s|__HOME__|${HOME}|g" "$install_dir/bornika.xml.template" > "$install_dir/bornika.xml"

# 3. Deploy binary to ~/.local/bin
echo "--> Creating local bin directory..."
mkdir -p "$HOME/.local/bin"

echo "--> Copying binary..."
killall bornika-daemon >/dev/null 2>&1 || pkill -f bornika-daemon >/dev/null 2>&1 || true
cp "$install_dir/bornika-daemon" "$HOME/.local/bin/bornika-daemon"
chmod +x "$HOME/.local/bin/bornika-daemon"

# 4. Deploy the IBus component XML
echo "--> Installing component XML to /usr/share/ibus/component/bornika.xml (requires sudo)..."
sudo cp "$install_dir/bornika.xml" /usr/share/ibus/component/bornika.xml
sudo chmod 644 /usr/share/ibus/component/bornika.xml

# 5. Restart IBus daemon to apply changes
echo "--> Restarting IBus daemon..."
if command -v ibus >/dev/null 2>&1; then
    ibus restart
    echo "--> IBus restarted successfully!"
else
    echo "WARNING: 'ibus' command not found in your PATH."
    echo "If you are running Fedora/Ubuntu, IBus is typically active."
    echo "Please ensure the IBus daemon is restarted to load the engine."
fi

echo "============================================="
echo "  Bornika Installation Complete!             "
echo "============================================="
echo ""
echo "To activate Bornika on your system:"
echo "1. Open GNOME Settings (or your desktop settings)."
echo "2. Navigate to 'Keyboard' -> 'Input Sources'."
echo "3. Click '+' (Add Input Source)."
echo "4. Select 'Bengali' -> 'Bengali (Bornika)'."
echo "5. To toggle between English and Bangla typing modes:"
echo "   Use the shortcut 'Ctrl + Space' when Bornika is active."
echo "============================================="
