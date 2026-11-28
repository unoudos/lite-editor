@echo off
rem compila.cmd: sincroniza los fuentes, compila lite-editor.exe, lo copia a la carpeta de arriba e instala (C:\opt\lite-editor)
cd /d "%~dp0"
set P=%~dp0..
echo [1/4] Sincronizando fuentes...
copy /y "%P%\lite_editor.htv" src\lite_editor.htv >nul || goto :fallo
copy /y "%P%\lite-editor-launcher.rs" src\main.rs >nul || goto :fallo
copy /y "%P%\icon.ico" src\icon.ico >nul || goto :fallo
if not exist "%P%\lsp-bridge.exe" rustc -O "%P%\lsp-bridge.rs" -o "%P%\lsp-bridge.exe" || goto :fallo
copy /y "%P%\lsp-bridge.exe" src\lsp-bridge.exe >nul || goto :fallo
copy /y "%P%\lsp-bridge.py" src\lsp-bridge.py >nul
echo [2/4] Compilando (cargo build --release)...
taskkill /f /im lite-editor.exe >nul 2>&1
cargo build --release || goto :fallo
echo [3/4] Copiando lite-editor.exe...
copy /y target\release\lite-editor.exe "%P%\lite-editor.exe" >nul || goto :fallo
echo [4/4] Instalando...
call "%P%\instalar.cmd"
exit /b 0
:fallo
echo.
echo *** Algo ha fallado: revisa el mensaje de arriba ***
pause
exit /b 1
