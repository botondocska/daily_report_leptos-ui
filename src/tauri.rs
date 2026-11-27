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

/// Maps -> plain JS objects (serde_json::Value::Object otherwise becomes `Map`).
fn to_js<T: Serialize>(v: &T) -> Result<JsValue, String> {
    let ser = serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true);
    v.serialize(&ser).map_err(|e| e.to_string())
}

pub async fn call<A: Serialize, T: DeserializeOwned>(cmd: &str, args: &A) -> Result<T, String> {
    let out = invoke(cmd, to_js(args)?).await.map_err(err_to_string)?;
    serde_wasm_bindgen::from_value(out).map_err(|e| format!("{cmd}: decode: {e}"))
}

pub async fn call0<T: DeserializeOwned>(cmd: &str) -> Result<T, String> {
    call(cmd, &serde_json::json!({})).await
}

pub async fn call_void<A: Serialize>(cmd: &str, args: &A) -> Result<(), String> {
    invoke(cmd, to_js(args)?).await.map(|_| ()).map_err(err_to_string)
}

pub fn id_arg(id: i64) -> serde_json::Value { serde_json::json!({ "id": id }) }
pub fn dto_arg<T: Serialize>(dto: &T) -> serde_json::Value { serde_json::json!({ "dto": dto }) }

fn filters(ext: &str) -> serde_json::Value {
    serde_json::json!([{ "name": ext, "extensions": [ext] }])
}

pub async fn pick_file(ext: &str) -> Option<String> {
    let opts = to_js(&serde_json::json!({ "multiple": false, "directory": false, "filters": filters(ext) })).ok()?;
    dialog_open(opts).await.ok()?.as_string()
}

pub async fn pick_folder() -> Option<String> {
    let opts = to_js(&serde_json::json!({ "multiple": false, "directory": true })).ok()?;
    dialog_open(opts).await.ok()?.as_string()
}

pub async fn pick_save(ext: &str, default_name: &str) -> Option<String> {
    let opts = to_js(&serde_json::json!({ "defaultPath": default_name, "filters": filters(ext) })).ok()?;
    dialog_save(opts).await.ok()?.as_string()
}