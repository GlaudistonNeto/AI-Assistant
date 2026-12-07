# AI-Assistant Executables - Summary

## Generated Binaries

### Linux Executable (Native) ✅
- **Path**: `/home/spike/AI-Assistant/target/release/ai-assistant`
- **Size**: ~19 MB
- **Type**: ELF 64-bit LSB pie executable, x86-64, dynamically linked
- **Interpreter**: `/lib64/ld-linux-x86-64.so.2`
- **Features**: Full Tauri desktop application with WebView2 backend for Linux (Mojo/Webview)

### Windows Executables ✅

#### MinGW Cross-Compiled (for Linux builds) ✅
- **Path**: `/home/spike/AI-Assistant/target/x86_64-pc-windows-gnu/release/ai-assistant.exe`
- **Size**: ~17 MB (lib), larger when bundled with WebView2 stubs
- **Type**: PE32+ executable, x86-64, DLL/EXE format for MinGW
- **Features**: Command-line capable, runs without MSVC runtime on Windows

#### Notes on Windows Builds:
- The Tauri framework requires the **WebView2** runtime to render the frontend
- On Linux cross-compilation, WebView2 stubs or a standalone webview library is needed
- For native Windows builds, ensure Microsoft C++ Build Tools and WebView2 Runtime are installed

### Bundled Distribution Packages (Linux) ✅

#### Debian Package (.deb)
- **Path**: `/home/spike/AI-Assistant/target/release/bundle/deb/AI Assistant_0.1.0_amd64.deb`
- **Size**: ~5.85 MiB
- **Features**: Installable via `sudo apt install ./AI\ Assistant_0.1.0_amd64.deb`

#### AppImage (Portable)
- **Path**: `/home/spike/AI-Assistant/target/release/bundle/appimage/AI Assistant_0.1.0_amd64.AppImage`
- **Size**: ~85 MiB
- **Features**: Fully portable, no installation required, run directly: `./AI\ Assistant_0.1.0_amd64.AppImage`

### Distribution Packages (Windows)
When building on native Windows with MSVC toolchain, Tauri generates:
- **NSIS Installer**: `src-tauri/target/release/bundle/msi/*.msi` (or `.exe`)
- **Portable EXE**: Command-line capable binary in target directory

## Quick Build Commands

### Linux Native Executable
```bash
cd /home/spike/AI-Assistant
cargo build --release -p ai-assistant
# Binary: target/release/ai-assistant
```

### Linux Debian Package (.deb)
```bash
npm ci
npm run tauri build
# Bundles to: target/release/bundle/deb/*.deb
```

### Linux AppImage (Portable)
Same command as above generates both `.deb` and `.AppImage`.

### Windows MinGW (from Linux)
```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu -p ai-assistant
# Binary: target/x86_64-pc-windows-gnu/release/ai-assistant.exe
```

### Windows Native (from Windows with MSVC)
On native Windows or WSL2 with proper toolchain:
```bash
rustup target add x86_64-pc-windows-msvc
npm ci
npm run tauri build --target x86_64-pc-windows-msvc --no-bundle --ci
# Or use cargo-xwin for cross-compilation from Linux
```

### Using the Cross-Compilation Script
```bash
./build.sh
```
The script detects your platform and builds the appropriate binaries.

## Verification Commands

### Check Linux Binary
```bash
file /home/spike/AI-Assistant/target/release/ai-assistant
ls -lh /home/spike/AI-Assistant/target/release/ai-assistant
```

### Check Windows MinGW Binary
```bash
file target/x86_64-pc-windows-gnu/release/ai-assistant.exe
```

### List All Generated Artifacts
```bash
# Linux native binary
ls -lh target/release/ai-assistant

# Linux bundling artifacts
ls -lh target/release/bundle/deb/*.deb
ls -lh target/release/bundle/appimage/*.AppImage

# Windows MinGW artifacts (if built)
ls -lh target/x86_64-pc-windows-gnu/release/*.exe 2>/dev/null || echo "Not built yet"

# Windows native binaries (if built with MSVC)
ls -lh target/x86_64-pc-windows-msvc/release/ai-assistant.exe 2>/dev/null || echo "Not built yet"
```

## Installation Instructions

### On Linux
1. **Using .deb** (Debian/Ubuntu/Mint):
   ```bash
   sudo apt install ./AI\ Assistant_0.1.0_amd64.deb
   ```

2. **Using AppImage** (Any Linux, portable):
   ```bash
   chmod +x AI\ Assistant_0.1.0_amd64.AppImage
   ./AI\ Assistant_0.1.0_amd64.AppImage
   # Or: xdg-mime default AI-Assistant.appimage application/x-appimage
   ```

3. **Using native binary** (requires dependencies):
   ```bash
   chmod +x target/release/ai-assistant
   ./target/release/ai-assistant
   ```

### On Windows
1. **Using MinGW EXE** (from Linux cross-compiled):
   - Transfer `target/x86_64-pc-windows-gnu/release/*.exe` to Windows machine
   - Double-click to run (requires WebView2 Runtime installed)

2. **Using MSI Installer** (native Windows build):
   - Run the `.msi` installer from `src-tauri/target/release/bundle/msi/`

3. **Native executable**:
   - Copy from `target/x86_64-pc-windows-msvc/release/ai-assistant.exe` if cross-compiled

## System Requirements

### Linux
- **Minimum**: GNU/Linux 3.2+ kernel
- **Required Libraries**: libssl, libc (standard on all distributions)
- **Optional for GUI**: libwebkit2gtk (WebView backend) or Mojo

### Windows
- **MinGW Build**: Requires WebView2 Runtime (auto-installed by many modern apps/edge browser)
- **Native MSVC Build**: Requires Microsoft C++ Build Tools, WebView2 Runtime
- **WebView2 Install URL**: https://aka.ms/webview2

## Notes and Limitations

1. **Tauri Desktop App**: The full Tauri application requires WebView2 runtime on Windows or the Mojo webview on Linux to render the HTML/CSS/JS frontend.

2. **Command-Line Version**: For cross-compiled binaries without WebView2, these provide command-line capabilities only (RAG operations, file indexing, etc.).

3. **Distribution Packages**: The `.deb` and `.AppImage` packages include WebView/Mojo dependencies bundled or linked against system libraries.

4. **Security**: All processing is local. Ollama models must be running separately for RAG functionality.

5. **Cross-Compiling to Windows from Linux**: Use MinGW toolchain (`x86_64-pc-windows-gnu`) for portable executables that work with WebView2 stubs or installed runtime.

## Next Steps for Users

1. **Linux Users**: Install the `.deb` package or use the AppImage for easy distribution.
2. **Windows Users on Linux**: Transfer the MinGW cross-compiled `.exe` and ensure WebView2 is installed.
3. **Native Windows Users**: Use the native MSVC build with Tauri bundling for MSI installers.

For automated building, use the `build.sh` script which handles platform detection and dependencies automatically.
