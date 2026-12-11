//! The `fictory::Factory` derive macro.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Expr, Field, Fields, LitStr, Type};

/// Derives a typed factory builder for a struct.
///
/// Add `#[factory(table = "users")]` to the struct. Fields can use
/// `sequence` with `format`, `default`, `with`, `assoc` or `belongs_to`.
/// Add `#[factory(primary_key)]` to the key field of a model that a
/// `belongs_to` field points to.
#[proc_macro_derive(Factory, attributes(factory))]
pub fn derive_factory(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(&input) {
        Ok(output) => output.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

enum Kind {
    Sequence { name: String, format: String },
    Default(Expr),
    With(Expr),
    Assoc(Type),
    BelongsTo(Type),
    Required,
}

struct Plan {
    ident: syn::Ident,
    ty: Type,
    kind: Kind,
    primary_key: bool,
}

const RESERVED: [&str; 5] = ["new", "build", "build_with", "create", "create_many"];

fn expand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "fictory::Factory does not support generic models",
        ));
    }

    let data = match &input.data {
        Data::Struct(data) => data,
        _ => {
            return Err(syn::Error::new_spanned(
                input,
                "fictory::Factory only works on structs",
            ))
        }
    };
    let fields = match &data.fields {
        Fields::Named(fields) => &fields.named,
        _ => {
            return Err(syn::Error::new_spanned(
                input,
                "fictory::Factory needs named fields",
            ))
        }
    };

    let table = table_name(input)?;
    let model = &input.ident;
    let vis = &input.vis;
    let builder_name = syn::Ident::new(&format!("{model}Factory"), model.span());
    let plans = fields
        .iter()
        .map(plan_field)
        .collect::<syn::Result<Vec<_>>>()?;

    if plans.iter().filter(|plan| plan.primary_key).count() > 1 {
        return Err(syn::Error::new_spanned(
            model,
            "only one field can have `#[factory(primary_key)]`",
        ));
    }

    let builder_fields = plans.iter().map(|plan| {
        let ident = &plan.ident;
        let ty = &plan.ty;
        quote! { #ident: ::std::option::Option<#ty>, }
    });

    let builder_init = plans.iter().map(|plan| {
        let ident = &plan.ident;
        quote! { #ident: ::std::option::Option::None, }
    });

    let setters = plans.iter().map(|plan| {
        let ident = &plan.ident;
        let ty = &plan.ty;
        quote! {
            /// Sets this field for the next build.
            pub fn #ident(mut self, value: impl ::std::convert::Into<#ty>) -> Self {
                self.#ident = ::std::option::Option::Some(value.into());
                self
            }
        }
    });

    let values = plans.iter().map(|plan| {
        let ident = &plan.ident;
        let model_name = model.to_string();
        let field_name = ident.to_string();
        let value = match &plan.kind {
            Kind::Sequence { name, format } => quote! {
                match self.#ident {
                    ::std::option::Option::Some(value) => value,
                    ::std::option::Option::None => ctx.sequence(#name, |n| ::std::format!(#format, n)),
                }
            },
            Kind::Default(expr) => quote! {
                match self.#ident {
                    ::std::option::Option::Some(value) => value,
                    ::std::option::Option::None => #expr,
                }
            },
            Kind::With(expr) => quote! {
                match self.#ident {
                    ::std::option::Option::Some(value) => value,
                    ::std::option::Option::None => (#expr)(ctx),
                }
            },
            Kind::Assoc(ty) => quote! {
                match self.#ident {
                    ::std::option::Option::Some(value) => value,
                    ::std::option::Option::None => ctx.create::<#ty>()?,
                }
            },
            Kind::BelongsTo(ty) => quote! {
                match self.#ident {
                    ::std::option::Option::Some(value) => value,
                    ::std::option::Option::None => {
                        ::fictory::HasKey::key(&ctx.create::<#ty>()?)
                    }
                }
            },
            Kind::Required => quote! {
                match self.#ident {
                    ::std::option::Option::Some(value) => value,
                    ::std::option::Option::None => return ::std::result::Result::Err(
                        ::fictory::Error::MissingField {
                            model: #model_name,
                            field: #field_name,
                        }
                    ),
                }
            },
        };
        quote! { #ident: #value, }
    });

    let key_impl = match plans.iter().find(|plan| plan.primary_key) {
        Some(plan) => {
            let key_field = &plan.ident;
            let key_ty = &plan.ty;
            quote! {
                impl ::fictory::HasKey for #model {
                    type Key = #key_ty;

                    fn key(&self) -> Self::Key {
                        ::std::clone::Clone::clone(&self.#key_field)
                    }
                }
            }
        }
        None => quote! {},
    };

    Ok(quote! {
        #[derive(Clone)]
        #vis struct #builder_name {
            #(#builder_fields)*
        }

        impl #builder_name {
            /// Makes a factory with the model's defaults.
            pub fn new() -> Self {
                Self {
                    #(#builder_init)*
                }
            }

            #(#setters)*

            /// Builds one record. An association that needs a store returns
            /// an error.
            pub fn build(self) -> ::fictory::Result<#model> {
                ::fictory::with_context(::std::option::Option::None, |ctx| self.build_with(ctx))
            }

            /// Builds one record with an existing context.
            pub fn build_with(
                self,
                ctx: &mut ::fictory::Context<'_, '_>,
            ) -> ::fictory::Result<#model> {
                ::std::result::Result::Ok(#model {
                    #(#values)*
                })
            }

            /// Builds one record and saves it with the store.
            pub fn create(self, store: &mut dyn ::fictory::Store) -> ::fictory::Result<#model> {
                ::fictory::with_context(::std::option::Option::Some(store), |ctx| {
                    let mut value = self.build_with(ctx)?;
                    ctx.insert(&mut value)?;
                    ::std::result::Result::Ok(value)
                })
            }

            /// Builds and saves `count` records with the same defaults.
            pub fn create_many(
                self,
                count: usize,
                store: &mut dyn ::fictory::Store,
            ) -> ::fictory::Result<::std::vec::Vec<#model>> {
                let mut values = ::std::vec::Vec::with_capacity(count);
                for _ in 0..count {
                    values.push(self.clone().create(&mut *store)?);
                }
                ::std::result::Result::Ok(values)
            }
        }

        impl ::std::default::Default for #builder_name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl ::fictory::Model for #model {
            const TABLE: &'static str = #table;
        }

        impl ::fictory::Factory for #model {
            fn factory_build(ctx: &mut ::fictory::Context<'_, '_>) -> ::fictory::Result<Self> {
                #builder_name::new().build_with(ctx)
            }
        }

        #key_impl
    })
}

fn table_name(input: &DeriveInput) -> syn::Result<LitStr> {
    let mut table = None;
    for attr in &input.attrs {
        if !attr.path().is_ident("factory") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("table") {
                if table.is_some() {
                    return Err(meta.error("duplicate `table`"));
                }
                table = Some(meta.value()?.parse::<LitStr>()?);
                Ok(())
            } else {
                Err(meta.error("unknown factory option; expected `table = \"...\"`"))
            }
        })?;
    }
    table.ok_or_else(|| {
        syn::Error::new_spanned(
            &input.ident,
            "add `#[factory(table = \"...\")]` to the struct",
        )
    })
}

fn plan_field(field: &Field) -> syn::Result<Plan> {
    let ident = field
        .ident
        .clone()
        .ok_or_else(|| syn::Error::new_spanned(field, "fictory::Factory needs named fields"))?;
    if RESERVED.contains(&ident.to_string().as_str()) {
        return Err(syn::Error::new_spanned(
            &ident,
            "this field name is also a generated method name; rename the field",
        ));
    }

    let mut sequence: Option<String> = None;
    let mut format: Option<String> = None;
    let mut mode: Option<Kind> = None;
    let mut primary_key = false;

    for attr in &field.attrs {
        if !attr.path().is_ident("factory") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("sequence") {
                if sequence.is_some() {
                    return Err(meta.error("duplicate `sequence`"));
                }
                sequence = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            } else if meta.path.is_ident("format") {
                if format.is_some() {
                    return Err(meta.error("duplicate `format`"));
                }
                format = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            } else if meta.path.is_ident("default") {
                if mode.is_some() {
                    return Err(meta.error(
                        "use only one of `default`, `with`, `assoc` or `belongs_to`",
                    ));
                }
                mode = Some(Kind::Default(meta.value()?.parse::<Expr>()?));
                Ok(())
            } else if meta.path.is_ident("with") {
                if mode.is_some() {
                    return Err(meta.error(
                        "use only one of `default`, `with`, `assoc` or `belongs_to`",
                    ));
                }
                mode = Some(Kind::With(meta.value()?.parse::<Expr>()?));
                Ok(())
            } else if meta.path.is_ident("assoc") {
                if mode.is_some() {
                    return Err(meta.error(
                        "use only one of `default`, `with`, `assoc` or `belongs_to`",
                    ));
                }
                mode = Some(Kind::Assoc(meta.value()?.parse::<Type>()?));
                Ok(())
            } else if meta.path.is_ident("belongs_to") {
                if mode.is_some() {
                    return Err(meta.error(
                        "use only one of `default`, `with`, `assoc` or `belongs_to`",
                    ));
                }
                mode = Some(Kind::BelongsTo(meta.value()?.parse::<Type>()?));
                Ok(())
            } else if meta.path.is_ident("primary_key") {
                primary_key = true;
                Ok(())
            } else {
                Err(meta.error(
                    "unknown field option; expected `sequence`, `format`, `default`, `with`, `assoc`, `belongs_to` or `primary_key`",
                ))
            }
        })?;
    }

    let kind = match (sequence, format, mode) {
        (Some(name), format, None) => Kind::Sequence {
            name,
            format: format.unwrap_or_else(|| "{}".to_owned()),
        },
        (None, None, Some(mode)) => mode,
        (None, Some(_), _) => {
            return Err(syn::Error::new_spanned(field, "`format` needs `sequence`"))
        }
        (Some(_), _, Some(_)) => {
            return Err(syn::Error::new_spanned(
                field,
                "`sequence` cannot be combined with `default`, `with`, `assoc` or `belongs_to`",
            ))
        }
        (None, None, None) => Kind::Required,
    };

    Ok(Plan {
        ident,
        ty: field.ty.clone(),
        kind,
        primary_key,
    })
}
