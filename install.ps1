# Installs or updates SideLingo on Windows and connects it to the coding agents found here:
#   irm https://raw.githubusercontent.com/0xjojo1/SideLingo/main/install.ps1 | iex
& {
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue' # Windows PowerShell downloads far slower while it draws a progress bar
  $file = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'SideLingo-setup-arm64.exe' } else { 'SideLingo-setup.exe' }
  $url = "https://github.com/0xjojo1/SideLingo/releases/latest/download/$file"
  if ($env:SIDELINGO_URL) { $url = $env:SIDELINGO_URL }
  $app = "$env:LOCALAPPDATA\SideLingo"
  $setup = Join-Path ([IO.Path]::GetTempPath()) 'SideLingo-setup.exe'

  Write-Host 'Downloading SideLingo'
  Invoke-WebRequest $url -OutFile $setup -UseBasicParsing
  $installer = Start-Process $setup '/S' -Wait -PassThru
  Remove-Item $setup
  if ($installer.ExitCode) { throw "The installer stopped with code $($installer.ExitCode)." }

  # Through cmd, because PowerShell may refuse the .ps1 files that npm installs.
  # Adding the marketplace fails when an older copy of it is there. That one works too.
  $agents = [ordered]@{
    'claude' = 'claude plugin marketplace add ./ & claude plugin install sidelingo@sidelingo'
    'codex'  = 'codex plugin marketplace add ./ & codex plugin add sidelingo@sidelingo'
    'agy'    = 'agy plugin install ./plugin'
  }
  $connected = @()
  Push-Location "$app\agents"
  foreach ($agent in $agents.Keys) {
    if (Get-Command $agent -ErrorAction Ignore) {
      cmd /c $agents[$agent]
      if ($LASTEXITCODE -eq 0) { $connected += $agent }
    }
  }
  Pop-Location
  Start-Process "$app\sidelingo.exe"

  if (-not $connected) { $connected = 'no agent yet. Install Claude Code, Codex or Antigravity, then run this again.' }
  Write-Host ''
  Write-Host 'SideLingo is running. Look for the eyes at the right edge of the screen.'
  Write-Host "Connected to: $connected"
  Write-Host 'Left to do by hand:'
  Write-Host '  1. Right-click the eyes, open Settings > Translation, choose a provider and enter your API key.'
  Write-Host '  2. Start a new session in your agent. Codex will ask you to trust the hook.'
}
