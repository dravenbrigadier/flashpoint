@echo off
cd /d "%~dp0"
echo Compilazione di Flashpoint in corso...
cargo build --release
if errorlevel 1 goto fine
copy /Y target\release\Flashpoint.exe Flashpoint.exe >nul
echo Fatto: Flashpoint.exe
:fine
pause
