#!/bin/bash
# Gibt die portable Rechnungswerk-Kopie frei (entfernt die macOS-Quarantäne-Markierung),
# damit das Programm direkt vom Stick läuft und seine Daten neben sich findet.
cd "$(dirname "$0")"
xattr -dr com.apple.quarantine . 2>/dev/null
echo "Rechnungswerk ist freigegeben. Sie können dieses Fenster schließen."
open "Rechnungswerk.app"
