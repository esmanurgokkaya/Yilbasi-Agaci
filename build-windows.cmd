@echo off
rem Builds the Windows version on a Windows computer:
rem   dist\Windows\YilbasiAgaci.exe and BENIOKU.txt
rem Needs Rust (rustup.rs) and Visual Studio Build Tools with the Windows SDK: GPUI compiles its
rem shaders with the SDK's fxc.exe, so this cannot be built on Linux.
setlocal
cd /d "%~dp0"
if not defined GPUI_FXC_PATH (
  for /f "delims=" %%f in ('dir /b /s "%ProgramFiles(x86)%\Windows Kits\10\bin\*fxc.exe" 2^>nul ^| findstr /i "\\x64\\fxc.exe"') do set "GPUI_FXC_PATH=%%f"
)
if not defined GPUI_FXC_PATH (
  echo fxc.exe bulunamadi: Visual Studio Build Tools ile Windows SDK'yi kurun.
  exit /b 1
)
cargo build --release --locked
if errorlevel 1 (
  echo Derleme basarisiz.
  exit /b 1
)
if exist dist\Windows rmdir /s /q dist\Windows
mkdir dist\Windows
copy /y target\release\yilbasi-agaci.exe dist\Windows\YilbasiAgaci.exe >nul
copy /y packaging\windows\BENIOKU.txt dist\Windows\ >nul
echo Hazir: dist\Windows
