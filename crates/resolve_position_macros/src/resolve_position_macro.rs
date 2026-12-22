use std::collections::HashMap;

use prelude::Postfix;
use proc_macro::TokenStream;
use quote::quote;
use syn::{Error, parse_macro_input, spanned::Spanned};

use crate::map_generics::{replace_generics_in_type, validate_and_map_generics};

pub(crate) fn resolve_position_macro(item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as syn::DeriveInput);

    let resolve_position_args: ResolvePositionArgs = match deluxe::extract_attributes(&mut input) {
        Ok(resolve_position_args) => resolve_position_args,
        Err(e) => return e.into_compile_error().into(),
    };

    match input.data.reference() {
        syn::Data::Struct(data_struct) => handle_data_struct(
            input.ident.reference(),
            resolve_position_args.reference(),
            data_struct,
            input.generics.reference(),
        ),
        syn::Data::Enum(data_enum) => handle_data_enum(
            input.ident.reference(),
            resolve_position_args.reference(),
            data_enum,
        ),
        syn::Data::Union(_) => {
            Error::new(input.span(), "This derive only works on structs and enums")
                .to_compile_error()
                .into()
        }
    }
}

fn handle_data_struct(
    struct_name: &syn::Ident,
    resolve_position_args: &ResolvePositionArgs,
    data_struct: &syn::DataStruct,
    input_generics: &syn::Generics,
) -> TokenStream {
    let ResolvePositionArgs {
        parent_type,
        resolved_node,
        self_type_generics,
    } = resolve_position_args;

    let generics_map = match validate_and_map_generics(input_generics, self_type_generics.clone()) {
        Ok(map) => map,
        Err(e) => {
            return e.into();
        }
    };

    let (attributes_to_resolve, children): (Vec<_>, Vec<_>) = match data_struct
        .fields
        .iter()
        .map(|field| get_resolve_field_info(field, &generics_map))
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(field_infos) => field_infos
            .into_iter()
            .flatten()
            .map(|info| {
                let field_name = info.field_name;
                generate_resolve_code(
                    info.field_type.reference(),
                    struct_name,
                    &info.parent,
                    quote!(self.#field_name).reference(),
                )
            })
            .unzip(),
        Err(e) => return e.into(),
    };

    let walk = emit_walk(quote! {
        let node = Self::ResolvedNode::#struct_name(self.path(parent()).into());
        visit(::common_lang_types::WithSpanPostfix::with_span(node, span));
        #(#children)*
    });

    let output = quote! {
        impl ::resolve_position::ResolvePosition for #struct_name #self_type_generics {
            type Parent<'a> = #parent_type;
            type ResolvedNode<'a> = #resolved_node;

            fn resolve<'a>(
                &'a self,
                parent: Self::Parent<'a>,
                position: ::common_lang_types::Span
            ) -> Self::ResolvedNode<'a> {
                #(#attributes_to_resolve)*

                Self::ResolvedNode::#struct_name(self.path(parent).into())
            }

            #walk
        }
    };

    output.into()
}

fn emit_walk(body: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    quote! {
        fn for_each_path<'a>(
            &'a self,
            parent: &dyn Fn() -> Self::Parent<'a>,
            span: ::common_lang_types::Span,
            visit: &mut impl for<'p> FnMut(::common_lang_types::WithSpan<Self::ResolvedNode<'p>>),
        ) where Self: 'static {
            #body
        }
    }
}

fn handle_data_enum(
    enum_name: &syn::Ident,
    resolve_position_args: &ResolvePositionArgs,
    data_enum: &syn::DataEnum,
) -> TokenStream {
    let ResolvePositionArgs {
        parent_type,
        resolved_node,
        self_type_generics,
    } = resolve_position_args;

    let variants = data_enum
        .variants
        .iter()
        .map(|variant| match &variant.fields {
            syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => Ok(&variant.ident),
            _ => Err(Error::new_spanned(
                variant,
                "ResolvePosition only supports enum variants with a single unnamed field",
            )),
        })
        .collect::<syn::Result<Vec<_>>>();
    let variants = match variants {
        Ok(variants) => variants,
        Err(error) => return error.into_compile_error().into(),
    };
    let walk = emit_walk(quote! {
        match self {
            #(#enum_name::#variants(inner) => inner.item.for_each_path(parent, span, visit)),*
        }
    });

    let output = quote! {
        impl ::resolve_position::ResolvePosition for #enum_name #self_type_generics {
            type Parent<'a> = #parent_type;
            type ResolvedNode<'a> = #resolved_node;

            fn resolve<'a>(
                &'a self,
                parent: Self::Parent<'a>,
                position: ::common_lang_types::Span
            ) -> Self::ResolvedNode<'a> {
                match self {
                    #(#enum_name::#variants(inner) => inner.item.resolve(parent, position)),*
                }
            }

            #walk
        }
    };

    output.into()
}

#[derive(deluxe::ExtractAttributes)]
#[deluxe(attributes(resolve_position))]
struct ResolvePositionArgs {
    parent_type: syn::Type,
    resolved_node: syn::Type,
    self_type_generics: Option<syn::AngleBracketedGenericArguments>,
}

enum ResolveFieldInfoType {
    WithLocation(syn::Type),
    WithEmbeddedLocation(syn::Type),
    GraphQLTypeAnnotation(syn::Type),
}

enum ResolveFieldInfoTypeWrapper {
    None(Box<ResolveFieldInfoType>),
    IteratorWrapper(Box<ResolveFieldInfoTypeWrapper>),
}

enum ParentConstruction {
    Inline,
    Recursive,
}

struct ResolveFieldInfo {
    parent: ParentConstruction,
    field_name: syn::Ident,
    field_type: ResolveFieldInfoTypeWrapper,
}

// Attempts to extract the single generic type from angle bracketed path arguments, e.g. X<Inner>
fn extract_single_generic_type(segment: &syn::PathSegment) -> Option<&syn::Type> {
    match &segment.arguments {
        syn::PathArguments::AngleBracketed(args) => args.args.first().and_then(|arg| {
            if let syn::GenericArgument::Type(ty) = arg {
                Some(ty)
            } else {
                None
            }
        }),
        _ => None,
    }
}

fn handle_case(
    last_segment: &syn::PathSegment,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
    ctor: fn(syn::Type) -> ResolveFieldInfoType,
) -> Result<ResolveFieldInfoTypeWrapper, proc_macro2::TokenStream> {
    if let Some(inner_type) = extract_single_generic_type(last_segment) {
        ResolveFieldInfoTypeWrapper::None(Box::new(ctor(replace_generics_in_type(
            inner_type.clone(),
            generics_map,
        ))))
        .wrap_ok()
    } else {
        Err(Error::new_spanned(
            last_segment,
            format!("{} must have a type parameter", last_segment.ident),
        )
        .to_compile_error())
    }
}

fn parse_resolve_field_type(
    path: &syn::Path,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
) -> Result<ResolveFieldInfoTypeWrapper, proc_macro2::TokenStream> {
    if let Some(last_segment) = path.segments.last() {
        // Base cases: WithLocation<T>, WithEmbeddedLocation<T>, GraphQLTypeAnnotation
        match last_segment.ident.to_string().as_str() {
            "WithLocation" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithLocation,
                );
            }
            "WithGenericLocation" => {
                // NOTE: It has to be a WithGenericLocation<T, EmbeddedLocation> for
                // this to work.
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithEmbeddedLocation,
                );
            }
            "WithEmbeddedLocation" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithEmbeddedLocation,
                );
            }
            "GraphQLTypeAnnotation" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::GraphQLTypeAnnotation,
                );
            }
            _ => {}
        }

        // Container types: Vec<T> or Option<T>
        if (last_segment.ident == "Vec" || last_segment.ident == "Option")
            && let Some(syn::Type::Path(syn::TypePath {
                path: inner_path, ..
            })) = extract_single_generic_type(last_segment)
        {
            // Recursively parse the inner type
            let inner_wrapper = parse_resolve_field_type(inner_path, generics_map)?;

            return Ok(ResolveFieldInfoTypeWrapper::IteratorWrapper(Box::new(
                inner_wrapper,
            )));
        }
    }

    Err(Error::new_spanned(
        path,
        "Expected WithLocation<T>, WithGenericLocation<T>, GraphQLTypeAnnotation, \
        Vec<T>, or Option<T> where T is a valid resolve field type",
    )
    .to_compile_error())
}

fn get_resolve_field_info(
    field: &'_ syn::Field,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
) -> Result<Option<ResolveFieldInfo>, proc_macro2::TokenStream> {
    let Some(attribute) = field
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("resolve_field"))
    else {
        return Ok(None);
    };
    let parent = match &attribute.meta {
        syn::Meta::Path(_) => ParentConstruction::Inline,
        syn::Meta::List(_)
            if attribute
                .parse_args::<syn::Ident>()
                .is_ok_and(|id| id == "recursive") =>
        {
            ParentConstruction::Recursive
        }
        _ => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[resolve_field] or #[resolve_field(recursive)]",
            )
            .to_compile_error());
        }
    };

    let field_name = field.ident.clone().ok_or_else(|| {
        Error::new_spanned(field, "#[resolve_field] can only be used on named fields")
            .to_compile_error()
    })?;

    if let syn::Type::Path(syn::TypePath { path, .. }) = &field.ty {
        match parse_resolve_field_type(path, generics_map) {
            Ok(field_type) => ResolveFieldInfo {
                parent,
                field_name,
                field_type,
            }
            .wrap_some()
            .wrap_ok(),
            Err(e) => Err(e),
        }
    } else {
        Error::new_spanned(&field.ty, "#[resolve_field] fields must be path types")
            .to_compile_error()
            .wrap_err()
    }
}

fn generate_resolve_code(
    wrapper: &ResolveFieldInfoTypeWrapper,
    struct_name: &syn::Ident,
    parent: &ParentConstruction,
    field: &proc_macro2::TokenStream,
) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    let inner = match wrapper {
        ResolveFieldInfoTypeWrapper::None(inner) => inner,
        ResolveFieldInfoTypeWrapper::IteratorWrapper(inner) => {
            let (resolve, walk) =
                generate_resolve_code(inner, struct_name, parent, quote!(item).reference());
            return (
                quote!(for item in #field.iter() { #resolve }),
                quote!(for item in #field.iter() { #walk }),
            );
        }
    };
    let item = quote!(#field.item);
    let (ty, child, location) = match (**inner).reference() {
        ResolveFieldInfoType::WithLocation(ty) => (
            ty,
            item,
            quote!(#field.location.as_embedded_location().map(|location| location.span)),
        ),
        ResolveFieldInfoType::WithEmbeddedLocation(ty) => {
            (ty, item, quote!(Some(#field.location.span)))
        }
        ResolveFieldInfoType::GraphQLTypeAnnotation(ty) => {
            (ty, quote!(#field.inner()), quote!(Some(#field.span())))
        }
    };
    let variant = quote!(<#ty as ::resolve_position::ResolvePosition>::Parent::#struct_name);
    let cursor = quote! {
        if let Some(span) = #location && span.contains(position) {
            return #child.resolve(#variant(self.path(parent).into()), position);
        }
    };
    let descend = match parent {
        ParentConstruction::Recursive => quote! {
            let path = self.path(parent());
            #child.for_each_path(
                &|| #variant(::resolve_position::PathLink::Borrowed(&path)),
                span,
                visit,
            );
        },
        ParentConstruction::Inline => quote! {
            #child.for_each_path(&|| #variant(self.path(parent())), span, visit);
        },
    };
    (
        cursor,
        quote! { if let Some(span) = #location { #descend } },
    )
}
