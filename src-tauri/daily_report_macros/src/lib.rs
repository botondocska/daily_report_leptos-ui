mod db_enum;
mod db_model;
mod importable;
mod crud_commands;

use proc_macro::TokenStream;

#[proc_macro_derive(DbEnum, attributes(db_value))]
pub fn derive_db_enum(input: TokenStream) -> TokenStream {
    db_enum::derive(input)
}

#[proc_macro_derive(DbModel, attributes(table, pk))]
pub fn derive_db_model(input: TokenStream) -> TokenStream {
    db_model::derive(input)
}

#[proc_macro_derive(Importable, attributes(importable, field))]
pub fn derive_importable(input: TokenStream) -> TokenStream {
    importable::derive(input)
}

#[proc_macro_derive(TauriCommands, attributes(commands))]
pub fn derive_tauri_commands(input: TokenStream) -> TokenStream {
    crud_commands::derive(input)
}