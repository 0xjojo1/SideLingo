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

  # Adding the marketplace fails when an older copy of it is there. That one works too.
  cd "$app/Contents/Resources/agents"
  connected=
  if command -v claude >/dev/null; then
    claude plugin marketplace add ./ </dev/null || true
    if claude plugin install sidelingo@sidelingo </dev/null; then connected="$connected claude"; fi
  fi
  if command -v codex >/dev/null; then
    codex plugin marketplace add ./ </dev/null || true
    if codex plugin add sidelingo@sidelingo </dev/null; then connected="$connected codex"; fi
  fi
  if command -v agy >/dev/null; then
    if agy plugin install ./plugin </dev/null; then connected="$connected agy"; fi
  fi
  open "$app"

  echo
  echo 'SideLingo is running. Look for the eyes at the right edge of the screen.'
  echo "Connected to:${connected:- no agent yet. Install Claude Code, Codex or Antigravity, then run this again.}"
  echo 'Left to do by hand:'
  echo '  1. Right-click the eyes, open Settings > Translation, choose a provider and enter your API key.'
  echo '  2. Start a new session in your agent. Codex will ask you to trust the hook.'
}

main
