// srparams-derive - derive of srparams
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `#[derive(SrParams)]`: nice-plug parameters whose ids come from the
//! structure of the code (plan 03, D34-C, D35-A). Use it through
//! `srparams::SrParams`; the documentation is there.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{
    Data, DeriveInput, Error, Expr, Fields, Ident, LitStr, Result, Token, Type, bracketed,
    parse_macro_input,
};

/// Derives `srparams::ModuleParams` for a module (its fields are parameters)
/// or, with `#[srparams(root)]`, nice-plug's `Params` for the root (its fields
/// are modules). See `srparams::SrParams`.
#[proc_macro_derive(SrParams, attributes(srparams))]
pub fn derive_sr_params(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(input: &DeriveInput) -> Result<TokenStream2> {
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &input.generics,
            "SrParams: generic structs are not supported",
        ));
    }
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => {
                return Err(Error::new_spanned(
                    &input.ident,
                    "SrParams: only structs with named fields",
                ));
            }
        },
        _ => {
            return Err(Error::new_spanned(
                &input.ident,
                "SrParams: only structs with named fields",
            ));
        }
    };

    let mut root = false;
    for attr in input.attrs.iter().filter(|a| a.path().is_ident("srparams")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("root") {
                root = true;
                Ok(())
            } else {
                Err(meta.error("SrParams: on the struct only `#[srparams(root)]`"))
            }
        })?;
    }

    let mut parsed = Vec::new();
    for field in fields {
        parsed.push(FieldAttrs::parse(field, root)?);
    }
    let parsed: Vec<FieldAttrs> = parsed.into_iter().filter(|f| !f.skip).collect();
    check_unique(&parsed)?;

    if root {
        expand_root(input, &parsed)
    } else {
        expand_module(input, &parsed)
    }
}

/// A field and its `#[srparams(...)]`.
struct FieldAttrs {
    ident: Ident,
    ty: Type,
    /// The key part: the field name, or `name = "..."`.
    name: String,
    name_span: Span,
    skip: bool,
    /// Root only: `group = "..."` (single module).
    group: Option<LitStr>,
    /// Root only: `groups = ["...", ...]` (array of modules).
    groups: Option<Vec<LitStr>>,
}

impl FieldAttrs {
    fn parse(field: &syn::Field, root: bool) -> Result<Self> {
        let ident = field.ident.clone().expect("named field");
        let mut name: Option<LitStr> = None;
        let mut skip = false;
        let mut group: Option<LitStr> = None;
        let mut groups: Option<Vec<LitStr>> = None;
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("srparams")) {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("name") {
                    name = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("skip") {
                    skip = true;
                } else if root && meta.path.is_ident("group") {
                    group = Some(meta.value()?.parse()?);
                } else if root && meta.path.is_ident("groups") {
                    let content;
                    let value = meta.value()?;
                    bracketed!(content in value);
                    let list = Punctuated::<LitStr, Token![,]>::parse_terminated(&content)?;
                    groups = Some(list.into_iter().collect());
                } else if root {
                    return Err(meta.error(
                        "SrParams: on a module field `name = \"...\"`, `group = \"...\"`, \
                         `groups = [...]` or `skip`",
                    ));
                } else {
                    return Err(
                        meta.error("SrParams: on a parameter field `name = \"...\"` or `skip`")
                    );
                }
                Ok(())
            })?;
        }
        let (name, name_span) = match &name {
            Some(lit) => (lit.value(), lit.span()),
            None => (ident.unraw().to_string(), ident.span()),
        };
        if !skip && !valid_part(&name) {
            return Err(Error::new(
                name_span,
                format!(
                    "SrParams: `{name}` is not a valid key part ([a-z][a-z0-9_]*); \
                     rename the field or use #[srparams(name = \"...\")]"
                ),
            ));
        }
        for g in group.iter().chain(groups.iter().flatten()) {
            if g.value().contains('/') {
                return Err(Error::new(g.span(), "SrParams: a group name without '/'"));
            }
        }
        Ok(Self {
            ident,
            ty: field.ty.clone(),
            name,
            name_span,
            skip,
            group,
            groups,
        })
    }

    /// `level` -> `LEVEL`: the associated constant of the field.
    fn const_ident(&self) -> Ident {
        format_ident!("{}", self.ident.unraw().to_string().to_uppercase())
    }
}

/// The convention of srparams' keys, checked again here so that the error
/// points at the field.
fn valid_part(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some('a'..='z'))
        && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

fn check_unique(fields: &[FieldAttrs]) -> Result<()> {
    for (i, f) in fields.iter().enumerate() {
        if fields[..i].iter().any(|g| g.name == f.name) {
            return Err(Error::new(
                f.name_span,
                format!("SrParams: `{}` is used twice", f.name),
            ));
        }
    }
    Ok(())
}

/// A module: the parameters' names and how they enter `param_map()`.
fn expand_module(input: &DeriveInput, fields: &[FieldAttrs]) -> Result<TokenStream2> {
    let ty = &input.ident;
    for f in fields {
        if f.group.is_some() || f.groups.is_some() {
            return Err(Error::new_spanned(
                &f.ident,
                "SrParams: groups belong to the root",
            ));
        }
    }
    let consts = fields.iter().map(|f| {
        let c = f.const_ident();
        let name = &f.name;
        let doc = format!("The key part of `{}`.", f.ident.unraw());
        quote! {
            #[doc = #doc]
            pub const #c: ::srparams::ParamName<#ty> = ::srparams::ParamName::new(#name);
        }
    });
    let names = fields.iter().map(|f| &f.name);
    let pushes = fields.iter().map(|f| {
        let field = &f.ident;
        let name = &f.name;
        quote! {
            out.push((
                ::srparams::param_id(module, index, #name),
                self.#field.as_ptr(),
                ::std::string::String::from(group),
            ));
        }
    });
    Ok(quote! {
        impl #ty {
            #(#consts)*
        }

        impl ::srparams::ModuleParams for #ty {
            const NAMES: &'static [&'static str] = &[#(#names),*];

            fn append_params(
                &self,
                module: &str,
                index: u8,
                group: &str,
                out: &mut ::std::vec::Vec<(
                    ::std::string::String,
                    ::srparams::__private::nice_plug::prelude::ParamPtr,
                    ::std::string::String,
                )>,
            ) {
                use ::srparams::__private::nice_plug::prelude::Param as _;
                #(#pushes)*
            }
        }
    })
}

/// The root: one constant per module, and nice-plug's `Params`.
fn expand_root(input: &DeriveInput, fields: &[FieldAttrs]) -> Result<TokenStream2> {
    let ty = &input.ident;
    let mut consts = Vec::new();
    let mut asserts = Vec::new();
    let mut capacity = Vec::new();
    let mut appends = Vec::new();
    for f in fields {
        let c = f.const_ident();
        let name = &f.name;
        let field = &f.ident;
        match &f.ty {
            Type::Array(array) => {
                if f.group.is_some() {
                    return Err(Error::new_spanned(
                        &f.ident,
                        "SrParams: an array of modules takes `groups = [...]`, one per instance",
                    ));
                }
                let elem = &array.elem;
                let len: &Expr = &array.len;
                let doc = format!("The instances of module `{name}`, numbered from 1.");
                consts.push(quote! {
                    #[doc = #doc]
                    pub const #c: ::srparams::ModuleArray<#elem> =
                        ::srparams::ModuleArray::new(#name, (#len) as u8);
                });
                let msg = format!("SrParams: `{name}` needs 1 to 255 instances");
                asserts.push(quote! {
                    const _: () = ::std::assert!((#len) >= 1 && (#len) <= 255, #msg);
                });
                capacity.push(quote! {
                    <#elem as ::srparams::ModuleParams>::NAMES.len() * (#len)
                });
                // A list of the wrong length does not compile.
                let groups = match &f.groups {
                    Some(list) => quote! { [#(#list),*] },
                    None => quote! { [""; #len] },
                };
                appends.push(quote! {
                    let groups: [&str; #len] = #groups;
                    for (i, (m, g)) in self.#field.iter().zip(groups).enumerate() {
                        ::srparams::ModuleParams::append_params(m, #name, (i + 1) as u8, g, &mut out);
                    }
                });
            }
            ty_field => {
                if f.groups.is_some() {
                    return Err(Error::new_spanned(
                        &f.ident,
                        "SrParams: a single module takes `group = \"...\"`",
                    ));
                }
                let doc = format!("Module `{name}` (single instance).");
                consts.push(quote! {
                    #[doc = #doc]
                    pub const #c: ::srparams::ModuleKey<#ty_field> =
                        ::srparams::ModuleKey::single(#name);
                });
                capacity.push(quote! {
                    <#ty_field as ::srparams::ModuleParams>::NAMES.len()
                });
                let group = match &f.group {
                    Some(g) => quote! { #g },
                    None => quote! { "" },
                };
                appends.push(quote! {
                    ::srparams::ModuleParams::append_params(&self.#field, #name, 0, #group, &mut out);
                });
            }
        }
    }
    Ok(quote! {
        impl #ty {
            #(#consts)*
        }

        #(#asserts)*

        // SAFETY: the pointers point to fields of `self`, as nice-plug's own
        // derive does; they are valid as long as `self` is.
        unsafe impl ::srparams::__private::nice_plug::prelude::Params for #ty {
            fn param_map(
                &self,
            ) -> ::std::vec::Vec<(
                ::std::string::String,
                ::srparams::__private::nice_plug::prelude::ParamPtr,
                ::std::string::String,
            )> {
                let mut out = ::std::vec::Vec::with_capacity(0 #(+ #capacity)*);
                #(#appends)*
                out
            }
        }
    })
}
