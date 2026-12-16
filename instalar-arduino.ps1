# Instala arduino-cli (descarga oficial) en %LOCALAPPDATA%\lite\bin, lo añade al PATH de usuario y prepara el núcleo AVR.
# lite y lite-editor lo encuentran ahí aunque no esté en el PATH.
$ErrorActionPreference = 'Stop'
$d = Join-Path $env:LOCALAPPDATA 'lite\bin'
New-Item -ItemType Directory -Force $d | Out-Null
$z = Join-Path $env:TEMP 'arduino-cli.zip'
Write-Host 'Descargando arduino-cli...'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Invoke-WebRequest 'https://downloads.arduino.cc/arduino-cli/arduino-cli_latest_Windows_64bit.zip' -OutFile $z
Expand-Archive $z -DestinationPath $d -Force
Remove-Item $z
$p = [Environment]::GetEnvironmentVariable('Path', 'User'); if (-not $p) { $p = '' }
if (($p -split ';') -notcontains $d) {
  [Environment]::SetEnvironmentVariable('Path', ($p.TrimEnd(';') + ';' + $d).TrimStart(';'), 'User')
  Write-Host 'Añadido al PATH de usuario (abre una consola nueva para verlo).'
}
$c = Join-Path $d 'arduino-cli.exe'
& $c version
& $c core update-index
& $c core install arduino:avr
Write-Host 'Listo. Placas ESP32/ESP8266/RP2040: menu Arduino > Añadir URL.'
