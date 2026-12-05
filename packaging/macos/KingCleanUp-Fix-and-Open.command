#!/bin/bash
# KingCleanUp - macOS first-launch helper.
#
# Double-click this file in Finder. macOS opens it in Terminal and it will:
#   1. locate KingCleanUp.app next to itself,
#   2. remove the com.apple.quarantine flag (the app is ad-hoc signed, not
#      notarised with an Apple Developer certificate, so Gatekeeper blocks
#      the first launch),
#   3. make sure the bundled binary keeps its executable bit,
#   4. launch the app.
#
# Running it once is enough; afterwards KingCleanUp.app opens normally.

set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "=============================================="
echo " KingCleanUp - first launch helper"
echo "=============================================="
echo

APP="$SCRIPT_DIR/KingCleanUp.app"

if [ ! -d "$APP" ]; then
    # Fall back to any sibling .app so a renamed bundle still works.
    APP=""
    for candidate in "$SCRIPT_DIR"/*.app; do
        if [ -d "$candidate" ]; then
            APP="$candidate"
            break
        fi
    done
fi

if [ -z "$APP" ] || [ ! -d "$APP" ]; then
    echo "ERROR: KingCleanUp.app was not found next to this script."
    echo
    echo "Unzip the download first, so that this script and KingCleanUp.app"
    echo "sit in the same folder, then double-click the script again."
    echo
    read -r -p "Press Return to close..."
    exit 1
fi

echo "App found: $APP"
echo

echo "Removing the quarantine flag..."
xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true
echo "  done."
echo

BIN="$APP/Contents/MacOS/KingCleanUp"
if [ -f "$BIN" ]; then
    echo "Checking the executable bit..."
    chmod +x "$BIN" 2>/dev/null || true
    echo "  done."
    echo
fi

echo "Launching KingCleanUp..."
open "$APP"
echo
echo "--------------------------------------------------------------"
echo "If macOS still refuses to start it, open:"
echo "  System Settings -> Privacy & Security"
echo "and click 'Open Anyway' next to the KingCleanUp notice."
echo
echo "You only need to run this helper once."
echo "--------------------------------------------------------------"
echo
read -r -p "Press Return to close this window..."
