#!/bin/sh
# Installs or updates SideLingo on a Mac and connects it to the coding agents found here:
#   curl -fsSL https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.sh | sh
set -eu

# Everything is in a function, so a download that breaks off halfway runs nothing.
main() {
  [ "$(uname)" = Darwin ] || { echo 'This installs the Mac app. On Windows, use install.ps1.' >&2; exit 1; }
  app=/Applications/SideLingo.app
  tmp=$(mktemp -d)
  trap 'hdiutil detach -quiet "$tmp/disk" 2>/dev/null || true; rm -rf "$tmp"' EXIT

  echo 'Downloading SideLingo'
  curl -fL --progress-bar -o "$tmp/SideLingo.dmg" \
    "${SIDELINGO_URL:-https://github.com/0xjojo1/SideLingo/releases/latest/download/SideLingo.dmg}"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$tmp/disk" "$tmp/SideLingo.dmg"
  # The old copy goes only once the new one is complete.
  rm -rf "$app.new"
  ditto "$tmp/disk/SideLingo.app" "$app.new"
  pkill -x sidelingo || true
  rm -rf "$app"
  mv "$app.new" "$app"

  echo 'Connecting your agents'
  connected=$("$app/Contents/MacOS/sidelingo" connect </dev/null || true)
  open "$app"

  echo
  echo 'SideLingo is running. Look for the eyes at the right edge of the screen.'
  echo "Connected to: ${connected:-no agent yet. Install one, then open Settings > Agents.}"
  echo 'Left to do by hand:'
  echo '  1. Right-click the eyes, open Settings > Translation, choose a provider and enter your API key.'
  echo '  2. Start a new session in your agent. Codex will ask you to trust the hook.'
}

main
