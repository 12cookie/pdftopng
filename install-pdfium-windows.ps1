$ErrorActionPreference = "Stop"

Write-Host "Downloading PDFium library for Windows (x64)..."

$url = "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7834/pdfium-win-x64.tgz"
$archive = "pdfium-win-x64.tgz"

Invoke-WebRequest -Uri $url -OutFile $archive

Write-Host "Extracting..."
tar -xzf $archive

Write-Host "Copying pdfium.dll to project directory..."
Copy-Item "bin\pdfium.dll" -Destination "." -Force

Write-Host "Cleaning up..."
Remove-Item $archive -Force
Remove-Item -Recurse -Force "bin", "include", "lib" -ErrorAction SilentlyContinue

Write-Host "Done! pdfium.dll placed in project directory."
Write-Host "Make sure pdfium.dll is in the same directory as your executable, or add it to your PATH."
