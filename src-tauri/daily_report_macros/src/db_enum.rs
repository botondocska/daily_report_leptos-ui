use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Data, DeriveInput, Lit, Meta, parse_macro_input};

pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let variants = match &input.data {
        Data::Enum(e) => &e.variants,
        _ => panic!("DbEnum only works on enums"),
    };

    let mut idents = vec![];
    let mut all_values = vec![];
    let mut indices = vec![];

    for (i, variant) in variants.iter().enumerate() {
        let ident = &variant.ident;

        let db_val = variant
            .attrs
            .iter()
            .find_map(|attr| {
                if attr.path().is_ident("db_value") {
                    if let Meta::NameValue(nv) = &attr.meta {
                        if let syn::Expr::Lit(expr_lit) = &nv.value {
                            if let Lit::Str(s) = &expr_lit.lit {
                                return Some(s.value());
                            }
                        }
                    }
                }
                None
            })
            .unwrap_or_else(|| panic!("variant {ident} missing #[db_value = \"...\"]"));

        idents.push(ident.clone());
        all_values.push(db_val);
        indices.push(i);
    }

    let indices_ts: Vec<TokenStream2> = indices.iter().map(|i| quote! { #i }).collect();

    quote! {
        impl #name {
            const DB_VALUES: &'static [&'static str] = &[#(#all_values),*];

            pub fn values() -> &'static [&'static str] {
                Self::DB_VALUES
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let idx = match self {
                    #(Self::#idents => #indices_ts,)*
                };
                write!(f, "{}", Self::DB_VALUES[idx])
            }
        }

        impl std::str::FromStr for #name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::DB_VALUES
                    .iter()
                    .position(|&v| v == s)
                    .map(|idx| match idx {
                        #(#indices_ts => Self::#idents,)*
                        _ => unreachable!()
                    })
                    .ok_or_else(|| format!(
                        "unknown {} value: {}", stringify!(#name), s
                    ))
            }
        }
    }
    .into()
}
