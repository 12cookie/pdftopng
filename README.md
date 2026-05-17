# PDF to PNG Converter

A Rust service that converts PDF files to PNG images. Accepts a base64-encoded PDF and returns a JSON array of base64-encoded PNGs (one per page).

## Running the Service

Choose one of three ways to run: **macOS**, **Windows**, or **Docker**.

https://hub.docker.com/r/witcher108/pdftopng

---

### Option 1: macOS (Apple Silicon)

```bash
# Install PDFium library
chmod +x install-pdfium-macos.sh
./install-pdfium-macos.sh

# Build and run
cargo build --release
./target/release/pdftopng
```

### Option 2: Windows

```powershell
# Install PDFium library (run from project directory)
powershell -ExecutionPolicy Bypass -File install-pdfium-windows.ps1

# Build and run
cargo build --release
.\target\release\pdftopng.exe
```

> The `pdfium.dll` must be in the same directory as the executable or on your `PATH`.

### Option 3: Docker

```bash
# Build
docker build -t pdftopng:latest .

# Run
docker run -p 3000:3000 pdftopng:latest
```

---

## API

### `POST /convert`

Convert a PDF to PNG images.

- **Input**: Base64-encoded PDF as plain text body
- **Output**: JSON array of base64-encoded PNG images

```bash
# Health check
curl http://localhost:3000/health

# Convert a PDF
cat yourfile.pdf | base64 | curl -X POST http://localhost:3000/convert \
  -H "Content-Type: text/plain" \
  -d @-
```

Response:

```json
["iVBORw0KGgoAAAANSUhEUgAA...", "iVBORw0KGgoAAAANSUhEUgAA..."]
```

### `GET /health`

Returns `200 OK` if the server is running.

### `GET /ready`

Returns `200 OK` if the server is ready to accept requests.

## Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `BIND_ADDR` | `0.0.0.0:3000` | Server bind address |
| `RUST_LOG` | `info` | Log level |

## Architecture

- **Worker pool**: N workers (based on CPU cores, minimum 2) each with their own Pdfium instance
- **Concurrency**: Requests distributed via channels
- **Rendering**: Each PDF page rendered at 1500px width, output as RGBA8 PNG
- **Graceful shutdown**: Handles SIGTERM/SIGINT for clean container stops

## Production Deployment

See [KUBERNETES.md](KUBERNETES.md) for Kubernetes deployment instructions.
