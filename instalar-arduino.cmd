@echo off
rem Instala arduino-cli para lite y lite-editor (no hace falta el Arduino IDE)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0instalar-arduino.ps1"
if errorlevel 1 echo *** Algo ha fallado: revisa el mensaje de arriba ***
pause
