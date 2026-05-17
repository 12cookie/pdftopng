use axum::{
    routing::{post, get},
    Router,
    Json,
    http::StatusCode,
    extract::State,
};
use std::sync::Arc;
use std::time::Instant;
use pdfium_render::prelude::*;
use image::ImageEncoder;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use tokio::sync::{mpsc, oneshot};
use tokio::signal;

type PdfRequest = (Vec<u8>, oneshot::Sender<Result<Vec<String>, String>>);

#[derive(Clone)]
struct AppState {
    tx: mpsc::Sender<PdfRequest>,
}

#[tokio::main]
async fn main() {

    let num_workers = num_cpus::get().max(2);
    println!("Initializing {} Pdfium workers...", num_workers);

    let pdfium = Arc::new(
        Pdfium::new(resolve_pdfium_binding().expect("Could not find pdfium library"))
    );
    println!("Pdfium binding initialized");

    let (tx, rx) = mpsc::channel::<PdfRequest>(100);
    let rx = Arc::new(tokio::sync::Mutex::new(rx));

    for worker_id in 0..num_workers {
        let rx = Arc::clone(&rx);
        let pdfium = Arc::clone(&pdfium);

        tokio::task::spawn_blocking(move || {
            println!("Worker {} ready", worker_id);

            loop {
                let request = {
                    let rt = tokio::runtime::Handle::current();
                    rt.block_on(async {
                        let mut rx = rx.lock().await;
                        rx.recv().await
                    })
                };

                match request {
                    Some((pdf_bytes, response_tx)) => {
                        let start = Instant::now();
                        let result = process_pdf(&pdfium, &pdf_bytes);
                        let elapsed = start.elapsed();

                        match &result {
                            Ok(pages) => println!(
                                "[Worker {}] Processed {} pages in {:.2}ms",
                                worker_id, pages.len(), elapsed.as_secs_f64() * 1000.0
                            ),
                            Err(e) => println!("[Worker {}] Error: {} (took {:.2}ms)", worker_id, e, elapsed.as_secs_f64() * 1000.0),
                        }
                        
                        let _ = response_tx.send(result);
                    }
                    None => {
                        println!("Worker {} shutting down", worker_id);
                        break;
                    }
                }
            }
        });
    }

    let state = AppState { tx };

    let app = Router::new()
        .route("/convert", post(convert_handler))
        .route("/health", get(health_handler))
        .route("/ready", get(health_handler))
        .with_state(state);

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    println!("Server running on http://{}", bind_addr);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
    
    println!("Server shutdown complete");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => { println!("Received Ctrl+C, shutting down..."); },
        _ = terminate => { println!("Received SIGTERM, shutting down..."); },
    }
}

async fn health_handler() -> StatusCode {
    StatusCode::OK
}

fn resolve_pdfium_binding() -> Result<Box<dyn PdfiumLibraryBindings>, PdfiumError> {
    if let Ok(path) = std::env::var("PDFIUM_LIBRARY_PATH") {
        return Pdfium::bind_to_library(path);
    }

    #[cfg(target_os = "macos")]
    {
        Pdfium::bind_to_library("/usr/local/lib/libpdfium.dylib")
            .or_else(|_| Pdfium::bind_to_system_library())
    }
    #[cfg(target_os = "windows")]
    {
        Pdfium::bind_to_library("pdfium.dll")
            .or_else(|_| Pdfium::bind_to_system_library())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Pdfium::bind_to_system_library()
    }
}

fn process_pdf(pdfium: &Pdfium, pdf_bytes: &[u8]) -> Result<Vec<String>, String> {
    let document = pdfium.load_pdf_from_byte_slice(pdf_bytes, None)
        .map_err(|e| format!("Failed to load PDF: {}", e))?;

    let render_config = PdfRenderConfig::new().set_target_width(1500);
    let mut output_pngs = Vec::new();

    for page in document.pages().iter() {
        let bitmap = page.render_with_config(&render_config)
            .map_err(|e| format!("Failed to render page: {}", e))?;

        let dynamic_image = bitmap.as_image()
            .map_err(|e| format!("Failed to convert bitmap to image: {}", e))?;
        let rgba_image = dynamic_image.to_rgba8();
        let mut png_buffer = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut png_buffer);
        encoder.write_image(
            rgba_image.as_raw(),
            rgba_image.width(),
            rgba_image.height(),
            image::ColorType::Rgba8.into(),
        ).map_err(|e| format!("Failed to encode image to PNG: {}", e))?;

        let png_base64 = BASE64.encode(&png_buffer);
        output_pngs.push(png_base64);
    }

    Ok(output_pngs)
}

async fn convert_handler(
    State(state): State<AppState>,
    body: String,
) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    let request_start = Instant::now();

    let input_base64 = body.trim();
    if input_base64.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Empty request body".to_string()));
    }

    let pdf_bytes = BASE64.decode(input_base64)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid base64 encoding: {}", e)))?;

    let (response_tx, response_rx) = oneshot::channel();

    state.tx.send((pdf_bytes, response_tx))
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Worker pool unavailable".to_string()))?;

    let result = response_rx.await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Worker failed to respond".to_string()))?;

    let output_pngs = result.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    
    let total_elapsed = request_start.elapsed();
    println!("[Request] Total latency: {:.2}ms", total_elapsed.as_secs_f64() * 1000.0);
    
    Ok(Json(output_pngs))
}
