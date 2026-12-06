@echo off
setlocal
cd /d "%~dp0"
echo ====================================================================
echo   Central GameSir G7 Pro v5.0 (Tauri v2 + React 19 + Rust)
echo   Modo Desenvolvimento Ao Vivo (Hot-Reload)
echo ====================================================================
where cargo >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo [ERRO] O compilador Rust ^(cargo^) nao foi encontrado no PATH!
    echo Instale o Rustup em: https://rustup.rs/ e reabra o terminal.
    pause
    exit /b 1
)
if not exist "node_modules" (
    echo Instalando pacotes NPM pela primeira vez...
    call npm install
    if %ERRORLEVEL% neq 0 ( pause & exit /b 1 )
)
call npm run app
pause
