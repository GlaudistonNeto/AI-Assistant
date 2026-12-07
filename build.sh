#!/bin/bash
set -e

# AI Assistant Cross-Platform Build Script
# This script builds the AI Assistant application for Linux and Windows

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "=========================================="
echo "AI Assistant Build Script"
echo "=========================================="
echo ""

# Detect OS
uname_str=$(uname)
if [ "$uname_str" == "Linux" ]; then
    PLATFORM="linux"
    echo "Detected platform: Linux ($PLATFORM)"
elif [ "$uname_str" == "Darwin" ]; then
    PLATFORM="macos"
    echo "Detected platform: macOS ($PLATFORM)"
else
    echo "Unsupported platform: $uname_str"
    exit 1
fi

echo ""
echo "=========================================="
echo "Dependencies Check"
echo "=========================================="
echo ""

# Install Rust if not present
if ! command -v rustc &> /dev/null; then
    echo "Rust is not installed. Installing..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Install Node.js if not present
if ! command -v node &> /dev/null; then
    echo "Node.js is not installed. Please install it manually without sudo."
fi

echo "Rust version:"
rustc --version

echo ""
echo "=========================================="
echo "Cross-Compilation Setup (for building Windows on Linux)"
echo "=========================================="
echo ""

if [ "$PLATFORM" == "linux" ]; then
    echo "Ensure cross-compilation dependencies are installed."
    echo "Required dependencies (install manually if needed):"
    echo "clang, lld, llvm, build-essential, libssl-dev, wine64, wget"
    
    # Install Rust target for Windows
    echo "Adding Windows target..."
    rustup target add x86_64-pc-windows-msvc
    rustup target add aarch64-pc-windows-msvc
    
    # Install WebView2 runtime
    echo "Ensure WebView2 Runtime is installed."
fi

echo ""
echo "=========================================="
echo "Building AI Assistant"
echo "=========================================="
echo ""

# Install npm dependencies
echo "Installing npm dependencies..."
npm ci

# Build for Linux (native if on Linux)
if [ "$PLATFORM" == "linux" ]; then
    echo "------------------------------------------"
    echo "Building for Linux: x86_64-unknown-linux-gnu"
    echo "------------------------------------------"
    
    npm run tauri:linux
    
    echo ""
    echo "Linux build completed!"
    echo "Executable location: src-tauri/target/x86_64-unknown-linux-gnu/release/ai-assistant"
elif [ "$PLATFORM" == "macos" ]; then
    echo "------------------------------------------"
    echo "Building for macOS: x86_64-apple-darwin / aarch64-apple-darwin"
    echo "------------------------------------------"
    
    rustup target add x86_64-apple-darwin
    rustup target add aarch64-apple-darwin
    
    npm run tauri:build
    
    echo ""
    echo "macOS build completed!"
else
    # Windows native build (requires WebView2)
    echo "------------------------------------------"
    echo "Building for Windows: x86_64-pc-windows-msvc"
    echo "------------------------------------------"
    
    npm run tauri:windows
    
    echo ""
    echo "Windows build completed!"
    echo "Installer location: src-tauri/target/release/bundle/msi/*.msi"
fi

echo ""
echo "=========================================="
echo "Build Summary"
echo "=========================================="
echo ""
ls -lh src-tauri/target/*/release/ai-assistant* 2>/dev/null || ls -lh target/*/release/ai-assistant* 2>/dev/null || echo "Binary not found at expected location. Check npm output for exact path."

echo ""
echo "=========================================="
echo "Build Complete!"
echo "=========================================="
