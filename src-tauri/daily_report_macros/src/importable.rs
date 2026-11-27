use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // ── 1. Parse #[importable(entity_type = "...", label = "...")] ──────────
    let name_str = name.to_string();
    let mut entity_type_str = name_str
        .strip_suffix("Dto")
        .or_else(|| name_str.strip_suffix("Input"))
        .unwrap_or(&name_str)
        .to_string();
    let mut entity_label_str = entity_type_str.clone();

    for attr in &input.attrs {
        if attr.path().is_ident("importable") {
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("entity_type") {
                    let value = meta.value()?;
                    let s: syn::LitStr = value.parse()?;
                    entity_type_str = s.value();
                } else if meta.path.is_ident("label") {
                    let value = meta.value()?;
                    let s: syn::LitStr = value.parse()?;
                    entity_label_str = s.value();
                }
                Ok(())
            });
        }
    }

    // ── 2. Parse fields + #[field(label = "...")] ───────────────────────────
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(f) => &f.named,
            _ => panic!("Importable only supports structs with named fields"),
        },
        _ => panic!("Importable only supports structs"),
    };

    let mut field_names: Vec<String> = Vec::new();
    let mut field_labels: Vec<String> = Vec::new();

    for field in fields {
        let field_name = field.ident.as_ref().unwrap().to_string();
        let mut label = field_name.clone(); // default: same as field name

        for attr in &field.attrs {
            if attr.path().is_ident("field") {
                let _ = attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("label") {
                        let value = meta.value()?;
                        let s: syn::LitStr = value.parse()?;
                        label = s.value();
                    }
                    Ok(())
                });
            }
        }

        field_names.push(field_name);
        field_labels.push(label);
    }

    // ── 3. Generate from_mapped_values body ─────────────────────────────────
    let from_mapped_fields = fields
        .iter()
        .zip(field_names.iter())
        .zip(field_labels.iter())
        .map(|((field, name), label)| {
            let field_ident = &field.ident;
            let field_ty = &field.ty;
            let field_name_str = name.as_str();
            let field_label_str = label.as_str();

            if is_option_type(field_ty) {
                quote! {
                    let #field_ident = values
                        .get(#field_name_str)
                        .or_else(|| values.get(#field_label_str))
                        .and_then(|v| {
                            let v = v.trim();
                            if v.is_empty() { None } else { Some(v.to_string()) }
                        })
                        .map(|v| v.parse().map_err(|_| {
                            format!("A mező értéke érvénytelen: '{}'", #field_name_str)
                        }))
                        .transpose()?;
                }
            } else {
                quote! {
                    let #field_ident = values
                        .get(#field_name_str)
                        .or_else(|| values.get(#field_label_str))
                        .ok_or_else(|| format!("Hiányzó mező: '{}'", #field_name_str))?
                        .trim()
                        .parse::<#field_ty>()
                        .map_err(|_| format!("A mező értéke érvénytelen: '{}'", #field_name_str))?;
                }
            }
        });

    let field_idents = fields.iter().map(|f| &f.ident);
    let field_names_slice = field_names.iter().map(|s| s.as_str());
    let field_labels_slice = field_labels.iter().map(|s| s.as_str());

    // ── 4. Emit the impl ────────────────────────────────────────────────────
    quote! {
        impl #name {
            pub fn entity_type() -> &'static str {
                #entity_type_str
            }

            pub fn entity_label() -> &'static str {
                #entity_label_str
            }

            pub fn field_names() -> &'static [&'static str] {
                &[#(#field_names_slice),*]
            }

            pub fn field_labels() -> &'static [&'static str] {
                &[#(#field_labels_slice),*]
            }

            pub fn from_mapped_values(
                values: std::collections::HashMap<String, String>
            ) -> Result<Self, String> {
                #(#from_mapped_fields)*

                Ok(Self {
                    #(#field_idents),*
                })
            }
        }
    }
    .into()
}

// ─── helpers ────────────────────────────────────────────────────────────────

fn is_option_type(ty: &syn::Type) -> bool {
    if let syn::Type::Path(type_path) = ty {
        if let Some(segment) = type_path.path.segments.last() {
            return segment.ident == "Option";
        }
    }
    false
}
