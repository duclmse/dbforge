/// Helper module for invoking Tauri IPC commands from the frontend (WASM).
///
/// Usage:
///   let result = invoke_result::<RowsResult>("fetch_rows", &request).await?;

use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> JsValue;
}

/// Invoke a Tauri command and deserialize the result.
///
/// Returns Ok(T) on success, or Err(String) on error (including IPC errors).
pub async fn invoke_result<T: DeserializeOwned>(
    cmd: &str,
    args: &impl Serialize,
) -> Result<T, String> {
    let js_args = serde_wasm_bindgen::to_value(args)
        .map_err(|e| format!("Failed to serialize args: {}", e))?;

    let result = tauri_invoke(cmd, js_args).await;

    // Try to deserialize as success first
    if let Ok(value) = serde_wasm_bindgen::from_value::<T>(result.clone()) {
        return Ok(value);
    }

    // Try to deserialize as error envelope
    #[derive(serde::Deserialize)]
    struct ErrorEnvelope {
        error: String,
    }

    if let Ok(err_env) = serde_wasm_bindgen::from_value::<ErrorEnvelope>(result) {
        return Err(err_env.error);
    }

    Err("Unknown IPC error".to_string())
}
