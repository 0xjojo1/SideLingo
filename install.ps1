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

  Write-Host 'Connecting your agents'
  $connected = & "$app\sidelingo.exe" connect | Out-String # the pipe makes PowerShell wait for it
  Start-Process "$app\sidelingo.exe"

  if (-not $connected.Trim()) { $connected = 'no agent yet. Install one, then open Settings > Agents.' }
  Write-Host ''
  Write-Host 'SideLingo is running. Look for the eyes at the right edge of the screen.'
  Write-Host "Connected to: $($connected.Trim())"
  Write-Host 'Left to do by hand:'
  Write-Host '  1. Right-click the eyes, open Settings > Translation, choose a provider and enter your API key.'
  Write-Host '  2. Start a new session in your agent. Codex will ask you to trust the hook.'
}
