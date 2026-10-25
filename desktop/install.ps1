# Instalador do Mini Gestor (Electron) no Windows.
# Uso: clique direito > Executar com PowerShell
#      ou: powershell -ExecutionPolicy Bypass -File .\install.ps1

$ErrorActionPreference = "Stop"
$AppName = "Mini Gestor"
$AppId = "MiniGestor"
$Source = Split-Path -Parent $MyInvocation.MyCommand.Path
$Target = Join-Path $env:LOCALAPPDATA $AppId
$Desktop = [Environment]::GetFolderPath("Desktop")
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"

Write-Host "Instalando $AppName em $Target"

if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
  Write-Error "Node.js não encontrado. Instale em https://nodejs.org e rode de novo."
}

if (Test-Path $Target) {
  Write-Host "Pasta já existe. Atualizando arquivos."
} else {
  New-Item -ItemType Directory -Path $Target | Out-Null
}

$keep = @("node_modules")
Get-ChildItem $Source -Force | Where-Object { $keep -notcontains $_.Name } | ForEach-Object {
  $dest = Join-Path $Target $_.Name
  if ($_.Name -eq "config.json" -and (Test-Path $dest)) { return }
  Copy-Item $_.FullName -Destination $dest -Recurse -Force
}

Push-Location $Target
if (-not (Test-Path (Join-Path $Target "node_modules\electron"))) {
  Write-Host "Baixando Electron (pode demorar na primeira vez)..."
  npm install --omit=optional
}
Pop-Location

$electron = Join-Path $Target "node_modules\electron\dist\electron.exe"
if (-not (Test-Path $electron)) {
  Write-Error "electron.exe não apareceu depois do npm install."
}

$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut((Join-Path $Desktop "$AppName.lnk"))
$shortcut.TargetPath = $electron
$shortcut.Arguments = "."
$shortcut.WorkingDirectory = $Target
$shortcut.IconLocation = Join-Path $Target "icon.ico"
$shortcut.Description = "Painel de projetos, etapas, checklist e conversa."
$shortcut.Save()

$menuShortcut = $shell.CreateShortcut((Join-Path $StartMenu "$AppName.lnk"))
$menuShortcut.TargetPath = $electron
$menuShortcut.Arguments = "."
$menuShortcut.WorkingDirectory = $Target
$menuShortcut.IconLocation = Join-Path $Target "icon.ico"
$menuShortcut.Save()

$uninstall = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$Target\uninstall.ps1`""
$reg = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppId"
New-Item -Path $reg -Force | Out-Null
New-ItemProperty -Path $reg -Name DisplayName -Value $AppName -Force | Out-Null
New-ItemProperty -Path $reg -Name DisplayIcon -Value (Join-Path $Target "icon.ico") -Force | Out-Null
New-ItemProperty -Path $reg -Name Publisher -Value "Avila" -Force | Out-Null
New-ItemProperty -Path $reg -Name InstallLocation -Value $Target -Force | Out-Null
New-ItemProperty -Path $reg -Name UninstallString -Value $uninstall -Force | Out-Null
New-ItemProperty -Path $reg -Name DisplayVersion -Value "1.0.0" -Force | Out-Null
New-ItemProperty -Path $reg -Name NoModify -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty -Path $reg -Name NoRepair -Value 1 -PropertyType DWord -Force | Out-Null

Write-Host "Instalado. Atalho criado na área de trabalho."
$open = Read-Host "Abrir agora? (s/n)"
if ($open -eq "s") {
  Start-Process -FilePath $electron -ArgumentList "." -WorkingDirectory $Target
}
