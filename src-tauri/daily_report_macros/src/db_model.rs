use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{
    Data, DeriveInput, Fields, GenericArgument, Lit, Meta, PathArguments, Type, parse_macro_input,
};

pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let row_name = syn::Ident::new(&format!("{name}Row"), name.span());

    // ── table name ──────────────────────────────────────────────────────────
    let table_name = input
        .attrs
        .iter()
        .find_map(|attr| {
            if attr.path().is_ident("table") {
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
        .unwrap_or_else(|| panic!("DbModel requires #[table = \"table_name\"]"));

    // ── fields ───────────────────────────────────────────────────────────────
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => panic!("DbModel requires named fields"),
        },
        _ => panic!("DbModel only works on structs"),
    };

    // ── find pk field ────────────────────────────────────────────────────────
    let pk_field = fields
        .iter()
        .find(|f| f.attrs.iter().any(|a| a.path().is_ident("pk")))
        .unwrap_or_else(|| panic!("DbModel requires exactly one field marked with #[pk]"));

    let pk_ident = pk_field.ident.as_ref().unwrap();
    let pk_type = &pk_field.ty;

    // ── row conversion codegen ───────────────────────────────────────────────
    let mut row_fields = vec![];
    let mut try_from_arms = vec![];
    let mut into_arms = vec![];
    let mut db_enum_types: Vec<TokenStream2> = vec![];

    for field in fields {
        let fname = field.ident.as_ref().unwrap();
        let ftype = &field.ty;

        if is_passthrough(ftype) {
            row_fields.push(quote! { pub #fname: #ftype, });
            try_from_arms.push(quote! { #fname: row.#fname, });
            into_arms.push(quote! { #fname: model.#fname, });
        } else if is_date(ftype) {
            let format = date_format(ftype);
            row_fields.push(quote! { pub #fname: String, });
            try_from_arms.push(quote! {
                #fname: row.#fname.parse()
                    .map_err(|e: chrono::ParseError| e.to_string())?,
            });
            into_arms.push(quote! { #fname: model.#fname.format(#format).to_string(), });
        } else if is_option(ftype) {
            let inner = get_option_inner(ftype).expect("Option must have inner type");

            if is_passthrough(inner) {
                row_fields.push(quote! { pub #fname: #ftype, });
                try_from_arms.push(quote! { #fname: row.#fname, });
                into_arms.push(quote! { #fname: model.#fname, });
            } else if is_date(inner) {
                let format = date_format(inner);
                row_fields.push(quote! { pub #fname: Option<String>, });
                try_from_arms.push(quote! {
                    #fname: match row.#fname {
                        Some(s) => Some(s.parse()
                            .map_err(|e: chrono::ParseError| e.to_string())?),
                        None => None,
                    },
                });
                into_arms.push(quote! {
                    #fname: model.#fname.map(|v| v.format(#format).to_string()),
                });
            } else {
                db_enum_types.push(quote! { #inner });
                row_fields.push(quote! { pub #fname: Option<String>, });
                try_from_arms.push(quote! {
                    #fname: match row.#fname {
                        Some(s) => Some(s.parse().map_err(|e: String| e)?),
                        None => None,
                    },
                });
                into_arms.push(quote! { #fname: model.#fname.map(|v| v.to_string()), });
            }
        } else {
            db_enum_types.push(quote! { #ftype });
            row_fields.push(quote! { pub #fname: String, });
            try_from_arms.push(quote! {
                #fname: row.#fname.parse().map_err(|e: String| e)?,
            });
            into_arms.push(quote! { #fname: model.#fname.to_string(), });
        }
    }

    // ── column lists for SQL ─────────────────────────────────────────────────
    let non_pk_fields: Vec<_> = fields
        .iter()
        .filter(|f| f.ident.as_ref().unwrap() != pk_ident)
        .collect();

    let non_pk_idents: Vec<_> = non_pk_fields
        .iter()
        .map(|f| f.ident.as_ref().unwrap())
        .collect();

    let insert_cols = non_pk_idents
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let insert_placeholders = non_pk_idents
        .iter()
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(", ");

    let update_set = non_pk_idents
        .iter()
        .map(|i| format!("{} = ?", i))
        .collect::<Vec<_>>()
        .join(", ");

    let all_cols = fields
        .iter()
        .map(|f| f.ident.as_ref().unwrap().to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let select_sql = format!("SELECT {} FROM {}", all_cols, table_name);
    let select_one_sql = format!(
        "SELECT {} FROM {} WHERE {} = ?",
        all_cols, table_name, pk_ident
    );
    let insert_sql = format!(
        "INSERT INTO {} ({}) VALUES ({})",
        table_name, insert_cols, insert_placeholders
    );
    let update_sql = format!(
        "UPDATE {} SET {} WHERE {} = ?",
        table_name, update_set, pk_ident
    );
    let delete_sql = format!("DELETE FROM {} WHERE {} = ?", table_name, pk_ident);

    let insert_binds = non_pk_idents.iter().map(|i| quote! { row.#i });
    let insert_binds_tx = non_pk_idents.iter().map(|i| quote! { row.#i });
    let update_binds = non_pk_idents.iter().map(|i| quote! { row.#i });

    quote! {
        #[derive(sqlx::FromRow, Debug)]
        pub struct #row_name {
            #(#row_fields)*
        }

        const _: () = {
            fn assert_db_enum<T>()
            where
                T: std::str::FromStr<Err = String> + std::fmt::Display
            {}
            fn _check() {
                #(assert_db_enum::<#db_enum_types>();)*
            }
        };

        impl TryFrom<#row_name> for #name {
            type Error = String;
            fn try_from(row: #row_name) -> Result<Self, Self::Error> {
                Ok(Self {
                    #(#try_from_arms)*
                })
            }
        }

        impl From<#name> for #row_name {
            fn from(model: #name) -> Self {
                Self {
                    #(#into_arms)*
                }
            }
        }

        impl #name {
            pub fn table_name() -> &'static str {
                #table_name
            }

            pub async fn get_all(pool: &sqlx::SqlitePool) -> Result<Vec<Self>, String> {
                let rows = sqlx::query_as!(#row_name, #select_sql)
                    .fetch_all(pool)
                    .await
                    .map_err(|e| e.to_string())?;

                rows.into_iter().map(Self::try_from).collect()
            }

            pub async fn get_one(pool: &sqlx::SqlitePool, id: #pk_type) -> Result<Self, String> {
                let row = sqlx::query_as!(#row_name, #select_one_sql, id)
                    .fetch_one(pool)
                    .await
                    .map_err(|e| e.to_string())?;

                Self::try_from(row)
            }

            pub async fn insert(self, pool: &sqlx::SqlitePool) -> Result<#pk_type, String> {
                let row: #row_name = self.into();

                sqlx::query!(#insert_sql, #(#insert_binds),*)
                    .execute(pool)
                    .await
                    .map_err(|e| e.to_string())
                    .map(|r| r.last_insert_rowid() as #pk_type)
            }

            pub async fn insert_with_tx(
                self,
                tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
            ) -> Result<#pk_type, String> {
                let row: #row_name = self.into();

                sqlx::query!(#insert_sql, #(#insert_binds_tx),*)
                    .execute(&mut **tx)
                    .await
                    .map_err(|e| e.to_string())
                    .map(|r| r.last_insert_rowid() as #pk_type)
            }

            pub async fn insert_many(
                pool: &sqlx::SqlitePool,
                items: Vec<Self>,
            ) -> Result<Vec<#pk_type>, String> {
                let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
                let mut ids = Vec::with_capacity(items.len());

                for item in items {
                    let id = item.insert_with_tx(&mut tx).await?;
                    ids.push(id);
                }

                tx.commit().await.map_err(|e| e.to_string())?;
                Ok(ids)
            }

            pub async fn update(self, pool: &sqlx::SqlitePool) -> Result<(), String> {
                let row: #row_name = self.into();

                sqlx::query!(#update_sql, #(#update_binds),*, row.#pk_ident)
                    .execute(pool)
                    .await
                    .map_err(|e| e.to_string())
                    .map(|_| ())
            }

            pub async fn delete(pool: &sqlx::SqlitePool, id: #pk_type) -> Result<(), String> {
                sqlx::query!(#delete_sql, id)
                    .execute(pool)
                    .await
                    .map_err(|e| e.to_string())
                    .map(|_| ())
            }
        }
    }
    .into()
}

// ─── helpers ─────────────────────────────────────────────────────────────────

fn get_type_name(ty: &Type) -> Option<String> {
    if let Type::Path(tp) = ty {
        return Some(tp.path.segments.last()?.ident.to_string());
    }
    None
}

fn is_passthrough(ty: &Type) -> bool {
    const PASSTHROUGH: &[&str] = &[
        "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "f32", "f64",
        "bool", "String",
    ];
    match ty {
        Type::Path(tp) => {
            let last = tp.path.segments.last().unwrap();
            let name = last.ident.to_string();
            if name == "Option" {
                if let PathArguments::AngleBracketed(args) = &last.arguments {
                    if let Some(GenericArgument::Type(inner)) = args.args.first() {
                        return is_passthrough(inner);
                    }
                }
                false
            } else {
                PASSTHROUGH.contains(&name.as_str())
            }
        }
        _ => false,
    }
}

fn is_date(ty: &Type) -> bool {
    const DATES: &[&str] = &["NaiveDate", "NaiveDateTime", "NaiveTime"];
    if let Type::Path(tp) = ty {
        if let Some(last) = tp.path.segments.last() {
            return DATES.contains(&last.ident.to_string().as_str());
        }
    }
    false
}

fn date_format(ty: &Type) -> &'static str {
    match get_type_name(ty).as_deref() {
        Some("NaiveDate") => "%Y-%m-%d",
        Some("NaiveDateTime") => "%Y-%m-%d %H:%M:%S",
        Some("NaiveTime") => "%H:%M:%S",
        _ => "%Y-%m-%d",
    }
}

fn is_option(ty: &Type) -> bool {
    if let Type::Path(tp) = ty {
        if let Some(last) = tp.path.segments.last() {
            return last.ident == "Option";
        }
    }
    false
}

fn get_option_inner(ty: &Type) -> Option<&Type> {
    if let Type::Path(tp) = ty {
        if let Some(last) = tp.path.segments.last() {
            if last.ident == "Option" {
                if let PathArguments::AngleBracketed(args) = &last.arguments {
                    if let Some(GenericArgument::Type(inner)) = args.args.first() {
                        return Some(inner);
                    }
                }
            }
        }
    }
    None
}