use proc_macro::TokenStream;
use quote::quote;
use syn::{Path, parse_macro_input, DeriveInput};

pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let dto_name = &input.ident;

    let mut model_path: Option<Path> = None;
    let mut prefix_str: Option<String> = None;

    for attr in &input.attrs {
        if attr.path().is_ident("commands") {
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("model") {
                    let value = meta.value()?;
                    let path: Path = value.parse()?;
                    model_path = Some(path);
                } else if meta.path.is_ident("prefix") {
                    let value = meta.value()?;
                    let s: syn::LitStr = value.parse()?;
                    prefix_str = Some(s.value());
                }
                Ok(())
            });
        }
    }

    let model_path = model_path
        .unwrap_or_else(|| panic!("TauriCommands requires #[commands(model = path::to::Model)]"));
    let prefix_str = prefix_str
        .unwrap_or_else(|| panic!("TauriCommands requires #[commands(prefix = \"...\")]"));

    let get_all = syn::Ident::new(&format!("get_{prefix_str}s"),   dto_name.span());
    let get_one = syn::Ident::new(&format!("get_{prefix_str}"),    dto_name.span());
    let insert  = syn::Ident::new(&format!("insert_{prefix_str}"), dto_name.span());
    let update  = syn::Ident::new(&format!("update_{prefix_str}"), dto_name.span());
    let delete  = syn::Ident::new(&format!("delete_{prefix_str}"), dto_name.span());

    quote! {
        #[tauri::command]
        pub async fn #get_all(
            state: tauri::State<'_, crate::AppState>,
        ) -> Result<Vec<#dto_name>, String> {
            let pool = crate::commands::db::get_pool(&state)?;
            #model_path::get_all(&pool)
                .await
                .map(|v| v.into_iter().map(Into::into).collect())
        }

        #[tauri::command]
        pub async fn #get_one(
            id: i64,
            state: tauri::State<'_, crate::AppState>,
        ) -> Result<#dto_name, String> {
            let pool = crate::commands::db::get_pool(&state)?;
            #model_path::get_one(&pool, id).await.map(Into::into)
        }

        #[tauri::command]
        pub async fn #insert(
            dto: #dto_name,
            state: tauri::State<'_, crate::AppState>,
        ) -> Result<i64, String> {
            let pool = crate::commands::db::get_pool(&state)?;
            #model_path::try_from(dto)?.insert(&pool).await
        }

        #[tauri::command]
        pub async fn #update(
            dto: #dto_name,
            state: tauri::State<'_, crate::AppState>,
        ) -> Result<(), String> {
            let pool = crate::commands::db::get_pool(&state)?;
            #model_path::try_from(dto)?.update(&pool).await
        }

        #[tauri::command]
        pub async fn #delete(
            id: i64,
            state: tauri::State<'_, crate::AppState>,
        ) -> Result<(), String> {
            let pool = crate::commands::db::get_pool(&state)?;
            #model_path::delete(&pool, id).await
        }
    }
    .into()
}