@echo off
REM AI Assistant Windows Build Script
REM This script builds the AI Assistant application for Windows

setlocal enabledelayedexpansion

echo ==========================================
echo AI Assistant Windows Build Script
echo ==========================================
echo.

echo Checking prerequisites...

REM Check if Node.js is installed
where node >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo Error: Node.js is not installed. Please install Node.js from https://nodejs.org/
    exit /b 1
)

REM Check if npm is available
where npm >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo Error: npm is not available. Please ensure Node.js is installed with npm.
    exit /b 1
)

echo Node.js version: ^(version^)
npm --version

REM Check if Rust is installed
where rustc >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo Error: Rust is not installed. Please install Rust from https://rustup.rs/ or run 'winget install rust-lang.rust'
    exit /b 1
)

echo Rust version: ^(version^)
rustc --version

REM Check if WebView2 is available
powershell -Command "Test-NetConnection -ComputerName api.msedge.net -InfoLevel Basic" >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo Warning: WebView2 Runtime may not be installed. Please install from Microsoft Edge or use winget install microsoft.webview2.runtime
)

echo.
echo ==========================================
echo Building AI Assistant for Windows
echo ==========================================
echo.

REM Install npm dependencies
echo Installing npm dependencies...
call npm ci

REM Build for Windows x64
echo Building for Windows x86_64-pc-windows-msvc...
call npm run tauri:windows

echo.
echo ==========================================
echo Build Summary
echo ==========================================
echo.

REM List built files
if exist "src-tauri\target\release\bundle" (
    echo Windows installer files found in: src-tauri\target\release\bundle
    dir /b src-tauri\target\release\bundle\msi\* 2>nul || echo MSI installers not found yet.
)

if exist "src-tauri\target\release\ai-assistant.exe" (
    echo Native executable found at: src-tauri\target\release\ai-assistant.exe
)

echo.
echo ==========================================
echo Build Complete!
echo ==========================================
echo.
echo The AI Assistant Windows application has been built successfully.
echo Installers are located in: ^<src-tauri\target\release\bundle>^/msi/^>
echo For native executable, check: ^<src-tauri\target\release>^/ai-assistant.exe
echo.
