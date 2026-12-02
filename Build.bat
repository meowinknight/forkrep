@echo off
rem Builds jaxe.
rem
rem   Build.bat            release build            -> target\release\jaxe.exe
rem   Build.bat diag       diagnostics build        -> target\diag\jaxe.exe
rem   Build.bat all        both
rem   Build.bat test       the tests (jaxe-keys and the other platform-independent crates)
rem   Build.bat run EXE    release build, then plays: EXE is your own copy's game executable
rem   Build.bat launcher   the GUI launcher (needs the .NET 8 SDK) -> dist\launcher
rem
rem jaxe.exe itself is a command-line tool: started alone (double-click) it only prints its help and closes.
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
    echo cargo was not found. Install Rust from https://rustup.rs and the MSVC build tools first.
    exit /b 1
)
set "MODE=%~1"
if "%MODE%"=="" set "MODE=release"
if /i "%MODE%"=="release" goto release
if /i "%MODE%"=="diag" goto diag
if /i "%MODE%"=="all" goto all
if /i "%MODE%"=="test" goto test
if /i "%MODE%"=="run" goto run
if /i "%MODE%"=="launcher" goto launcher
echo usage: Build.bat [release ^| diag ^| all ^| test ^| run EXE ^| launcher]
exit /b 1

:release
cargo build --locked --release -p jaxe
exit /b %errorlevel%

:diag
cargo build --locked --profile diag -p jaxe --features diagnostics
exit /b %errorlevel%

:all
call :release_build || exit /b 1
goto diag

:release_build
cargo build --locked --release -p jaxe
exit /b %errorlevel%

:test
cargo test --locked -p jaxe-keys -p jaxe-shader
exit /b %errorlevel%

:run
if "%~2"=="" (
    echo usage: Build.bat run EXE
    exit /b 1
)
call :release_build || exit /b 1
powershell -NoProfile -ExecutionPolicy Bypass -File "scripts\play.ps1" -Exe "%~2" -Build release
exit /b %errorlevel%

:launcher
dotnet publish tools\launcher\JaxeLauncher.csproj -c Release -r win-x64 -o dist\launcher
exit /b %errorlevel%
