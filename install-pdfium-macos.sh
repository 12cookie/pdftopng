#!/bin/bash
set -e

echo "Downloading PDFium library for macOS (Apple Silicon)..."

# Download PDFium for macOS arm64
curl -L -o pdfium-mac-arm64.tgz https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7834/pdfium-mac-arm64.tgz

echo "Extracting..."
tar -xzf pdfium-mac-arm64.tgz

echo "Installing to /usr/local/lib..."
sudo cp lib/libpdfium.dylib /usr/local/lib/

echo "Cleaning up..."
rm -rf lib include pdfium-mac-arm64.tgz

echo "Done! PDFium library installed at /usr/local/lib/libpdfium.dylib"
