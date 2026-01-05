use axum::{
    extract::Multipart,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use std::{env, net::SocketAddr, path::Path};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tracing::{info, error};
use tracing_subscriber;

const HTML_PAGE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>File Upload Server</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        body {
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            justify-content: center;
            align-items: center;
            padding: 20px;
        }
        .container {
            background: white;
            border-radius: 12px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
            padding: 40px;
            max-width: 500px;
            width: 100%;
        }
        h1 {
            color: #333;
            margin-bottom: 10px;
            font-size: 28px;
            text-align: center;
        }
        p {
            color: #666;
            margin-bottom: 30px;
            text-align: center;
        }
        .upload-area {
            border: 2px dashed #667eea;
            border-radius: 8px;
            padding: 40px;
            text-align: center;
            background: #f8f9ff;
            margin-bottom: 20px;
            transition: all 0.3s ease;
        }
        .upload-area:hover {
            border-color: #764ba2;
            background: #f0f1ff;
        }
        .upload-area.dragging {
            border-color: #764ba2;
            background: #e8e9ff;
        }
        input[type="file"] {
            display: none;
        }
        .file-label {
            display: inline-block;
            padding: 12px 30px;
            background: #667eea;
            color: white;
            border-radius: 6px;
            cursor: pointer;
            font-weight: 500;
            transition: all 0.3s ease;
        }
        .file-label:hover {
            background: #764ba2;
            transform: translateY(-2px);
            box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
        }
        button {
            width: 100%;
            padding: 14px;
            background: #667eea;
            color: white;
            border: none;
            border-radius: 6px;
            font-size: 16px;
            font-weight: 500;
            cursor: pointer;
            transition: all 0.3s ease;
        }
        button:hover {
            background: #764ba2;
            transform: translateY(-2px);
            box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
        }
        button:disabled {
            background: #ccc;
            cursor: not-allowed;
            transform: none;
        }
        .message {
            margin-top: 20px;
            padding: 12px;
            border-radius: 6px;
            text-align: center;
            display: none;
        }
        .message.success {
            background: #d4edda;
            color: #155724;
            border: 1px solid #c3e6cb;
        }
        .message.error {
            background: #f8d7da;
            color: #721c24;
            border: 1px solid #f5c6cb;
        }
        .file-list {
            margin-top: 15px;
            font-size: 14px;
            color: #666;
        }
        .file-item {
            padding: 8px;
            background: white;
            margin: 5px 0;
            border-radius: 4px;
            border: 1px solid #e0e0e0;
        }
        .rename-section {
            margin-top: 20px;
            padding: 15px;
            background: #f8f9ff;
            border-radius: 6px;
            border: 1px solid #e0e0e0;
            display: none;
        }
        .rename-section.visible {
            display: block;
        }
        .rename-section label {
            display: block;
            font-size: 14px;
            font-weight: 500;
            color: #333;
            margin-bottom: 8px;
        }
        .rename-container {
            display: flex;
            align-items: center;
            gap: 4px;
        }
        .rename-input {
            flex: 1;
            padding: 8px 12px;
            border: 1px solid #ccc;
            border-radius: 4px;
            font-size: 14px;
            font-family: inherit;
        }
        .rename-input:focus {
            outline: none;
            border-color: #667eea;
            box-shadow: 0 0 0 3px rgba(102, 126, 234, 0.1);
        }
        .rename-input.invalid {
            border-color: #dc3545;
        }
        .extension-display {
            font-size: 14px;
            color: #666;
            font-weight: 500;
        }
        .rename-error {
            margin-top: 6px;
            font-size: 12px;
            color: #dc3545;
            display: none;
        }
        .rename-error.visible {
            display: block;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>📁 File Upload</h1>
        <p>Upload files to the server</p>

        <form id="uploadForm" enctype="multipart/form-data">
            <div class="upload-area" id="uploadArea">
                <label for="fileInput" class="file-label">Choose Files</label>
                <input type="file" id="fileInput" name="files" multiple>
                <p style="margin-top: 15px; font-size: 14px; color: #999;">or drag and drop files here, or paste an image (Ctrl/Cmd+V)</p>
                <div class="file-list" id="fileList"></div>
                <div class="rename-section" id="renameSection">
                    <label for="renameInput">Rename file:</label>
                    <div class="rename-container">
                        <input type="text" id="renameInput" class="rename-input" placeholder="filename" autocomplete="off">
                        <span class="extension-display" id="extensionDisplay"></span>
                    </div>
                    <div class="rename-error" id="renameError"></div>
                </div>
            </div>
            <button type="submit" id="uploadButton">Upload Files</button>
        </form>

        <div class="message" id="message"></div>
    </div>

    <script>
        const form = document.getElementById('uploadForm');
        const fileInput = document.getElementById('fileInput');
        const uploadArea = document.getElementById('uploadArea');
        const fileList = document.getElementById('fileList');
        const message = document.getElementById('message');
        const uploadButton = document.getElementById('uploadButton');
        const renameSection = document.getElementById('renameSection');
        const renameInput = document.getElementById('renameInput');
        const extensionDisplay = document.getElementById('extensionDisplay');
        const renameError = document.getElementById('renameError');

        let singleFileForRename = null;

        fileInput.addEventListener('change', updateFileList);

        renameInput.addEventListener('input', () => {
            const errorMsg = validateBasename(renameInput.value);
            if (errorMsg) {
                renameInput.classList.add('invalid');
                renameError.textContent = errorMsg;
                renameError.classList.add('visible');
            } else {
                renameInput.classList.remove('invalid');
                renameError.classList.remove('visible');
            }
        });

        // Store pasted files separately
        let pastedFiles = [];

        function updateFileList() {
            fileList.innerHTML = '';
            const allFiles = [...pastedFiles, ...(fileInput.files || [])];

            if (allFiles.length === 1) {
                showRenameSection(allFiles[0]);
            } else {
                hideRenameSection();
            }

            if (allFiles.length > 0) {
                for (let file of allFiles) {
                    const item = document.createElement('div');
                    item.className = 'file-item';
                    item.textContent = `${file.name} (${formatBytes(file.size)})`;
                    fileList.appendChild(item);
                }
            }
        }

        function formatBytes(bytes) {
            if (bytes === 0) return '0 Bytes';
            const k = 1024;
            const sizes = ['Bytes', 'KB', 'MB', 'GB'];
            const i = Math.floor(Math.log(bytes) / Math.log(k));
            return Math.round(bytes / Math.pow(k, i) * 100) / 100 + ' ' + sizes[i];
        }

        function splitFilename(filename) {
            const lastDotIndex = filename.lastIndexOf('.');

            if (lastDotIndex === -1 || lastDotIndex === 0) {
                return { baseName: filename, extension: '' };
            }

            const baseName = filename.substring(0, lastDotIndex);
            const extension = filename.substring(lastDotIndex);

            return { baseName, extension };
        }

        function validateBasename(basename) {
            if (!basename || basename.trim() === '') {
                return 'Filename cannot be empty';
            }

            const invalidChars = /[<>:"/\\|?*\x00-\x1F]/;
            if (invalidChars.test(basename)) {
                return 'Filename contains invalid characters';
            }

            if (basename.trim() !== basename) {
                return 'Filename cannot start or end with whitespace';
            }

            return null;
        }

        function showRenameSection(file) {
            singleFileForRename = file;
            const { baseName, extension } = splitFilename(file.name);

            renameInput.value = baseName;
            extensionDisplay.textContent = extension;
            renameSection.classList.add('visible');
            renameInput.classList.remove('invalid');
            renameError.classList.remove('visible');
        }

        function hideRenameSection() {
            singleFileForRename = null;
            renameSection.classList.remove('visible');
            renameInput.value = '';
            extensionDisplay.textContent = '';
            renameError.classList.remove('visible');
        }

        // Drag and drop
        uploadArea.addEventListener('dragover', (e) => {
            e.preventDefault();
            uploadArea.classList.add('dragging');
        });

        uploadArea.addEventListener('dragleave', () => {
            uploadArea.classList.remove('dragging');
        });

        uploadArea.addEventListener('drop', (e) => {
            e.preventDefault();
            uploadArea.classList.remove('dragging');
            fileInput.files = e.dataTransfer.files;
            updateFileList();
        });

        // Paste event handler
        document.addEventListener('paste', (e) => {
            const items = e.clipboardData?.items;
            if (!items) return;

            for (let item of items) {
                if (item.type.indexOf('image') !== -1) {
                    e.preventDefault();
                    const blob = item.getAsFile();
                    if (blob) {
                        // Generate filename with timestamp
                        const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
                        const ext = blob.type.split('/')[1] || 'png';
                        const file = new File([blob], `pasted-image-${timestamp}.${ext}`, { type: blob.type });
                        pastedFiles.push(file);
                        updateFileList();
                        showMessage(`Image pasted: ${file.name}`, 'success');
                    }
                }
            }
        });

        form.addEventListener('submit', async (e) => {
            e.preventDefault();

            const allFiles = [...pastedFiles, ...(fileInput.files || [])];
            if (allFiles.length === 0) {
                showMessage('Please select files to upload', 'error');
                return;
            }

            const formData = new FormData();
            for (let file of allFiles) {
                if (allFiles.length === 1 && singleFileForRename && renameInput.value.trim()) {
                    const errorMsg = validateBasename(renameInput.value);
                    if (errorMsg) {
                        showMessage(`Invalid filename: ${errorMsg}`, 'error');
                        return;
                    }

                    const { extension } = splitFilename(file.name);
                    const newFilename = renameInput.value.trim() + extension;

                    const renamedFile = new File([file], newFilename, { type: file.type });
                    formData.append('files', renamedFile);
                } else {
                    formData.append('files', file);
                }
            }

            uploadButton.disabled = true;
            uploadButton.textContent = 'Uploading...';

            try {
                const response = await fetch('/upload', {
                    method: 'POST',
                    body: formData
                });

                if (response.ok) {
                    const result = await response.text();
                    showMessage(result, 'success');
                    fileInput.value = '';
                    pastedFiles = [];
                    fileList.innerHTML = '';
                    hideRenameSection();
                } else {
                    const error = await response.text();
                    showMessage(`Upload failed: ${error}`, 'error');
                }
            } catch (error) {
                showMessage(`Upload failed: ${error.message}`, 'error');
            } finally {
                uploadButton.disabled = false;
                uploadButton.textContent = 'Upload Files';
            }
        });

        function showMessage(text, type) {
            message.textContent = text;
            message.className = `message ${type}`;
            message.style.display = 'block';
            setTimeout(() => {
                message.style.display = 'none';
            }, 5000);
        }
    </script>
</body>
</html>"#;

async fn index_handler() -> Html<&'static str> {
    Html(HTML_PAGE)
}

async fn upload_handler(mut multipart: Multipart) -> Result<Response, (StatusCode, String)> {
    let mut uploaded_files = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| (StatusCode::BAD_REQUEST, format!("Failed to read field: {}", err)))?
    {
        let file_name = field.file_name().map(|s| s.to_string());

        if let Some(file_name) = file_name {
            // Sanitize filename to prevent directory traversal
            let safe_filename = Path::new(&file_name)
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or((
                    StatusCode::BAD_REQUEST,
                    format!("Invalid filename: {}", file_name),
                ))?;

            // Get the data
            let data = field
                .bytes()
                .await
                .map_err(|err| {
                    error!("Failed to read file data for {}: {}", safe_filename, err);
                    (StatusCode::BAD_REQUEST, format!("Failed to read file data: {}", err))
                })?;

            let file_size = data.len();

            // Write to current directory
            let mut file = File::create(safe_filename).await.map_err(|err| {
                error!("Failed to create file {}: {}", safe_filename, err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to create file {}: {}", safe_filename, err),
                )
            })?;

            file.write_all(&data).await.map_err(|err| {
                error!("Failed to write file {}: {}", safe_filename, err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to write file {}: {}", safe_filename, err),
                )
            })?;

            info!("Uploaded file: {} ({} bytes)", safe_filename, file_size);
            uploaded_files.push(safe_filename.to_string());
        }
    }

    if uploaded_files.is_empty() {
        error!("Upload request with no files");
        return Err((StatusCode::BAD_REQUEST, "No files uploaded".to_string()));
    }

    let message = format!(
        "Successfully uploaded {} file(s): {}",
        uploaded_files.len(),
        uploaded_files.join(", ")
    );

    info!("Upload complete: {} file(s)", uploaded_files.len());

    Ok((StatusCode::OK, message).into_response())
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Get port from environment variable or use default
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT must be a valid number");

    // Build the router
    let app = Router::new()
        .route("/", get(index_handler))
        .route("/upload", post(upload_handler));

    // Bind to all interfaces
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    println!("🚀 File upload server running on http://0.0.0.0:{}", port);
    println!("📁 Files will be saved to: {}", env::current_dir().unwrap().display());

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Server failed to start");
}
