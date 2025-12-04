# File Upload Server

A simple, single-binary HTTP file upload server with a minimal web UI.

## Getting Started

### Build

```bash
cargo build --release
```

### Run

```bash
# Default port (8080)
./target/release/file-upload-server

# Custom port
PORT=3000 ./target/release/file-upload-server
```

## Usage

1. Open your browser to `http://localhost:8080`
2. Upload files by:
   - Clicking "Choose Files" button
   - Dragging and dropping files onto the upload area
   - Pasting images from clipboard (`Ctrl/Cmd+V`)
3. Click "Upload Files"

Files are saved to the current working directory where the server is running.
