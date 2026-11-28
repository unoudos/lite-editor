@echo off
rem Copia lite-editor a C:\opt\lite-editor (ejecuta esto tras cada actualizacion)
set D=C:\opt\lite-editor
if not exist "%D%" mkdir "%D%"
copy /y "%~dp0lite_editor.htv" "%D%\" >nul
copy /y "%~dp0lite-editor.exe" "%D%\" >nul
copy /y "%~dp0icon.ico" "%D%\" >nul
echo Copiado a %D%
pause
