@echo off
setlocal
cd /d "%~dp0"
echo ====================================================================
echo   Compilando Executavel Nativo: central-g7-pro.exe (Release LTO)
echo ====================================================================
where cargo >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo [ERRO] O compilador Rust ^(cargo^) nao foi encontrado no PATH!
    echo Instale o Rustup ^(https://rustup.rs^) + Build Tools C++ da Microsoft.
    pause
    exit /b 1
)
if not exist "node_modules" (
    echo Instalando dependencias NPM...
    call npm install
    if %ERRORLEVEL% neq 0 ( pause & exit /b 1 )
)
call npm run release
if %ERRORLEVEL% neq 0 (
    echo [ERRO] A compilacao falhou. Confira as mensagens acima.
    pause
    exit /b 1
)
echo.
echo [SUCESSO] Executavel gerado em:
echo   %~dp0src-tauri\target\release\central-g7-pro.exe
explorer.exe /select,"%~dp0src-tauri\target\release\central-g7-pro.exe"
pause
