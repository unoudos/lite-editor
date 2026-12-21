@echo off
rem Copia lite-editor a C:\opt\lite-editor (ejecuta esto tras cada actualizacion)
set D=C:\opt\lite-editor
if not exist "%D%" mkdir "%D%"
copy /y "%~dp0lite_editor.htv" "%D%\" >nul
copy /y "%~dp0lite-editor.exe" "%D%\" >nul
copy /y "%~dp0icon.ico" "%D%\" >nul
del /q "%D%\lite-mcp.*.old" >nul 2>&1
if exist "%~dp0lite-mcp.exe" if exist "%D%\lite-mcp.exe" ren "%D%\lite-mcp.exe" lite-mcp.%RANDOM%.old
if exist "%~dp0lite-mcp.exe" copy /y "%~dp0lite-mcp.exe" "%D%\" >nul
echo Copiado a %D%
pause
