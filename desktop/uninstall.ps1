# Desinstalador do Mini Gestor.
# Também aparece em Configurações > Aplicativos depois do install.ps1.

$ErrorActionPreference = "Continue"
$AppName = "Mini Gestor"
$AppId = "MiniGestor"
$Target = Join-Path $env:LOCALAPPDATA $AppId
$Desktop = [Environment]::GetFolderPath("Desktop")
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"

Write-Host "Desinstalando $AppName"

Get-Process electron -ErrorAction SilentlyContinue | Where-Object {
  $_.Path -like "*$AppId*"
} | Stop-Process -Force -ErrorAction SilentlyContinue

Remove-Item (Join-Path $Desktop "$AppName.lnk") -Force -ErrorAction SilentlyContinue
Remove-Item (Join-Path $StartMenu "$AppName.lnk") -Force -ErrorAction SilentlyContinue
Remove-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppId" -Recurse -Force -ErrorAction SilentlyContinue

if (Test-Path $Target) {
  # Sai da pasta antes de apagar, caso o script tenha sido aberto de lá.
  Set-Location $env:TEMP
  Remove-Item $Target -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host "Mini Gestor removido."
