//! Tauri bridge. Needs `withGlobalTauri: true`.
use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "dialog"], js_name = "open", catch)]
    async fn dialog_open(opts: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "dialog"], js_name = "save", catch)]
    async fn dialog_save(opts: JsValue) -> Result<JsValue, JsValue>;
}

pub const NO_DB: &str = "No database connected";

fn err_to_string(e: JsValue) -> String {
    e.as_string()
        .or_else(|| serde_wasm_bindgen::from_value::<String>(e.clone()).ok())
        .unwrap_or_else(|| format!("{e:?}"))
}

/// Invoke command, deserialize result. Backend errors are plain `String`.
pub async fn call<A: Serialize, T: DeserializeOwned>(cmd: &str, args: &A) -> Result<T, String> {
    let js = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let out = invoke(cmd, js).await.map_err(err_to_string)?;
    serde_wasm_bindgen::from_value(out).map_err(|e| format!("{cmd}: decode: {e}"))
}

/// Invoke command with no args.
pub async fn call0<T: DeserializeOwned>(cmd: &str) -> Result<T, String> {
    call(cmd, &serde_json::json!({})).await
}

/// Invoke command, ignore result.
pub async fn call_void<A: Serialize>(cmd: &str, args: &A) -> Result<(), String> {
    let js = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    invoke(cmd, js).await.map(|_| ()).map_err(err_to_string)
}

/// `{ "id": .. }` helper for get/delete.
pub fn id_arg(id: i64) -> serde_json::Value {
    serde_json::json!({ "id": id })
}

/// `{ "dto": .. }` helper for insert/update.
pub fn dto_arg<T: Serialize>(dto: &T) -> serde_json::Value {
    serde_json::json!({ "dto": dto })
}

fn filters(ext: &str) -> serde_json::Value {
    serde_json::json!([{ "name": ext, "extensions": [ext] }])
}

/// File picker. `None` = cancelled.
pub async fn pick_file(ext: &str) -> Option<String> {
    let opts = serde_wasm_bindgen::to_value(&serde_json::json!({
        "multiple": false, "directory": false, "filters": filters(ext)
    }))
    .ok()?;
    dialog_open(opts).await.ok()?.as_string()
}

/// Save picker. `None` = cancelled.
pub async fn pick_save(ext: &str, default_name: &str) -> Option<String> {
    let opts = serde_wasm_bindgen::to_value(&serde_json::json!({
        "defaultPath": default_name, "filters": filters(ext)
    }))
    .ok()?;
    dialog_save(opts).await.ok()?.as_string()
}
