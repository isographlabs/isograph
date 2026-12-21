# Resolving a recovered child

Upstream `../isograph/crates/resolve_position_macros/src/resolve_position_macro.rs:249-261` descends through an iterator for a container with a located child. i2 adds `WithSpan` and the two-sided `ResolvePosition for Result` in `crates/resolve_position/src/lib.rs:133-154`. A missing child has no location. An absent enum body, for example, should leave the enum name navigable and leave the parse error at the missing syntax.

A field marked `#[resolve_field(ok)]` requests traversal of the successful child in `Result<WithSpan<T>, E>`. The error type is opaque to the macro. The derive peels outer containers with the existing iterator expansion. At the result it requires a spanned success type and uses the same expansion for `Result::iter`. The parent attributes apply to the inner child. A bare `#[resolve_field]` on `WithSpan<Result<T, E>>` still resolves both sides.

The parser distinguishes an absent optional part, a failed parse with no child to traverse and a parsed child. A failed body retains whether the declaration required a struct body or an enum body. The parse diagnostic has its own location.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
#[resolve_field(ok)]
pub body: Option<Result<WithSpan<EntityBody>, MissingBody>>,
```

The type parameter list, type argument list and selectable target use the same attribute. The success type carries the only child span in each case.

## Before

```rust
// from crates/resolve_position_macros/src/resolve_position_macro.rs
enum ResolveFieldForm {
    Bare,
    Transparent,
}

fn parse_resolve_field_form(
    attr: &syn::Attribute,
) -> Result<ResolveFieldForm, proc_macro2::TokenStream> {
    match attr.meta.reference() {
        syn::Meta::Path(_) => ResolveFieldForm::Bare.wrap_ok(),
        syn::Meta::List(_) => {
            if let Ok(path) = attr.parse_args::<syn::Path>()
                && path.is_ident("transparent")
            {
                return ResolveFieldForm::Transparent.wrap_ok();
            }
            Error::new_spanned(
                attr.meta.reference(),
                "expected bare `#[resolve_field]` or `#[resolve_field(transparent)]`; parent wrapping is `#[parent_variant(SomeVariant)]`, parent conversion is `#[parent_from]`",
            )
            .to_compile_error()
            .wrap_err()
        }
        syn::Meta::NameValue(name_value) => Error::new_spanned(
            name_value,
            "expected bare `#[resolve_field]` or `#[resolve_field(transparent)]`; parent wrapping is `#[parent_variant(SomeVariant)]`, parent conversion is `#[parent_from]`",
        )
        .to_compile_error()
        .wrap_err(),
    }
}

fn parse_resolve_field_type(
    path: &syn::Path,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
) -> Result<ResolveFieldInfoTypeWrapper, proc_macro2::TokenStream> {
    if let Some(last_segment) = path.segments.last() {
        // Base cases: WithSpan<T>, WithLocation<T>, WithEmbeddedLocation<T>,
        // WithOptionalSpan<T>, GraphQLTypeAnnotation
        match last_segment.ident.to_string().as_str() {
            "WithSpan" => {
                return handle_case(last_segment, generics_map, ResolveFieldInfoType::WithSpan);
            }
            "WithLocation" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithLocation,
                );
            }
            "WithGenericLocation" => {
                // NOTE: It has to be a WithGenericLocation<T, EmbeddedLocation>
                // for this to work.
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
            "WithOptionalSpan" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithOptionalSpan,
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

        // Container types: Vec<T>, Option<T>, or NonEmpty<T>
        if (last_segment.ident == "Vec"
            || last_segment.ident == "Option"
            || last_segment.ident == "NonEmpty")
            && let Some(syn::Type::Path(syn::TypePath {
                path: inner_path, ..
            })) = extract_single_generic_type(last_segment)
        {
            // Recursively parse the inner type
            let inner_wrapper = parse_resolve_field_type(inner_path, generics_map)?;

            return ResolveFieldInfoTypeWrapper::IteratorWrapper(inner_wrapper.boxed()).wrap_ok();
        }
    }

    Error::new_spanned(
        path,
        "Expected WithSpan<T>, WithLocation<T>, WithGenericLocation<T>, WithOptionalSpan<T>, GraphQLTypeAnnotation, Vec<T>, Option<T>, or NonEmpty<T> where T is a valid resolve field type",
    )
    .to_compile_error()
    .wrap_err()
}

fn get_resolve_field_info(
    field: &'_ syn::Field,
    index: usize,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
) -> Result<Option<ResolveFieldInfo>, proc_macro2::TokenStream> {
    let FieldAttributes {
        resolve_field,
        parent_variant,
        parent_from,
    } = collect_field_attributes(field.attrs.reference())?;

    let Some(resolve_field) = resolve_field else {
        if let Some(attr) = parent_variant {
            return Error::new_spanned(attr, "`#[parent_variant]` requires `#[resolve_field]`")
                .to_compile_error()
                .wrap_err();
        }
        if let Some(attr) = parent_from {
            return Error::new_spanned(attr, "`#[parent_from]` requires `#[resolve_field]`")
                .to_compile_error()
                .wrap_err();
        }
        return None.wrap_ok();
    };

    let form = parse_resolve_field_form(resolve_field)?;

    let parent_construction = match form {
        ResolveFieldForm::Transparent => {
            if let Some(attr) = parent_variant {
                return Error::new_spanned(
                    attr,
                    "`#[resolve_field(transparent)]` cannot combine with `#[parent_variant]`",
                )
                .to_compile_error()
                .wrap_err();
            }
            if let Some(attr) = parent_from {
                return Error::new_spanned(
                    attr,
                    "`#[resolve_field(transparent)]` cannot combine with `#[parent_from]`",
                )
                .to_compile_error()
                .wrap_err();
            }
            ParentConstruction::Transparent
        }
        ResolveFieldForm::Bare => {
            if let (Some(_), Some(attr)) = (parent_variant, parent_from) {
                return Error::new_spanned(
                    attr,
                    "cannot combine `#[parent_variant]` and `#[parent_from]`",
                )
                .to_compile_error()
                .wrap_err();
            }
            if let Some(attr) = parent_from {
                parse_parent_from(attr)?;
                ParentConstruction::FromContainer
            } else {
                match parent_variant {
                    Some(attr) => ParentConstruction::EnumVariant(parse_parent_variant(attr)?),
                    None => ParentConstruction::ContainerPath,
                }
            }
        }
    };

    // A named field is accessed by name, a tuple field by index.
    let field_accessor = match field.ident.reference() {
        Some(ident) => quote!(#ident),
        None => {
            let index = syn::Index::from(index);
            quote!(#index)
        }
    };

    if matches!(parent_construction, ParentConstruction::Transparent) {
        if type_is_with_span(field.ty.reference()) {
            return Error::new_spanned(
                field.ty.reference(),
                "`#[resolve_field(transparent)]` on a `WithSpan<T>` field is a compile error: span-checked descent is the unmarked `#[resolve_field]` form",
            )
            .to_compile_error()
            .wrap_err();
        }
        return ResolveFieldInfo {
            field_accessor,
            field_type: ResolveFieldInfoTypeWrapper::Transparent,
            parent_construction,
        }
        .wrap_some()
        .wrap_ok();
    }

    if let syn::Type::Path(syn::TypePath { path, .. }) = field.ty.reference() {
        parse_resolve_field_type(path, generics_map).map(|field_type| {
            ResolveFieldInfo {
                field_accessor,
                field_type,
                parent_construction,
            }
            .wrap_some()
        })
    } else {
        Error::new_spanned(
            field.ty.reference(),
            "#[resolve_field] fields must be path types",
        )
        .to_compile_error()
        .wrap_err()
    }
}
```

## After

```rust
// from crates/resolve_position_macros/src/resolve_position_macro.rs
enum ResolveFieldForm {
    Spanned(SpannedFieldForm),
    Transparent,
}

enum SpannedFieldForm {
    Bare,
    Ok,
}

fn parse_resolve_field_form(
    attr: &syn::Attribute,
) -> Result<ResolveFieldForm, proc_macro2::TokenStream> {
    match attr.meta.reference() {
        syn::Meta::Path(_) => ResolveFieldForm::Spanned(SpannedFieldForm::Bare).wrap_ok(),
        syn::Meta::List(_) => {
            if let Ok(path) = attr.parse_args::<syn::Path>() {
                if path.is_ident("transparent") {
                    return ResolveFieldForm::Transparent.wrap_ok();
                }
                if path.is_ident("ok") {
                    return ResolveFieldForm::Spanned(SpannedFieldForm::Ok).wrap_ok();
                }
            }
            Error::new_spanned(
                attr.meta.reference(),
                "expected `#[resolve_field]`, `#[resolve_field(ok)]` or `#[resolve_field(transparent)]`; parent wrapping is `#[parent_variant(SomeVariant)]`, parent conversion is `#[parent_from]`",
            )
            .to_compile_error()
            .wrap_err()
        }
        syn::Meta::NameValue(name_value) => Error::new_spanned(
            name_value,
            "expected `#[resolve_field]`, `#[resolve_field(ok)]` or `#[resolve_field(transparent)]`; parent wrapping is `#[parent_variant(SomeVariant)]`, parent conversion is `#[parent_from]`",
        )
        .to_compile_error()
        .wrap_err(),
    }
}

fn parse_resolve_field_type(
    path: &syn::Path,
    form: SpannedFieldForm,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
) -> Result<ResolveFieldInfoTypeWrapper, proc_macro2::TokenStream> {
    if let Some(last_segment) = path.segments.last() {
        if (last_segment.ident == "Vec"
            || last_segment.ident == "Option"
            || last_segment.ident == "NonEmpty")
            && let Some(syn::Type::Path(syn::TypePath {
                path: inner_path, ..
            })) = extract_single_generic_type(last_segment)
        {
            let inner_wrapper = parse_resolve_field_type(inner_path, form, generics_map)?;

            return ResolveFieldInfoTypeWrapper::IteratorWrapper(inner_wrapper.boxed()).wrap_ok();
        }

        if matches!(form, SpannedFieldForm::Ok) {
            if last_segment.ident == "Result"
                && let Some(syn::Type::Path(child)) = extract_single_generic_type(last_segment)
                && let Some(span) = child.path.segments.last()
                && span.ident == "WithSpan"
            {
                let inner = handle_case(span, generics_map, ResolveFieldInfoType::WithSpan)?;
                return ResolveFieldInfoTypeWrapper::IteratorWrapper(inner.boxed()).wrap_ok();
            }
            return Error::new_spanned(
                path,
                "`#[resolve_field(ok)]` requires `Result<WithSpan<T>, E>`",
            )
            .to_compile_error()
            .wrap_err();
        }

        // Base cases: WithSpan<T>, WithLocation<T>, WithEmbeddedLocation<T>,
        // WithOptionalSpan<T>, GraphQLTypeAnnotation
        match last_segment.ident.to_string().as_str() {
            "WithSpan" => {
                return handle_case(last_segment, generics_map, ResolveFieldInfoType::WithSpan);
            }
            "WithLocation" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithLocation,
                );
            }
            "WithGenericLocation" => {
                // NOTE: It has to be a WithGenericLocation<T, EmbeddedLocation>
                // for this to work.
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
            "WithOptionalSpan" => {
                return handle_case(
                    last_segment,
                    generics_map,
                    ResolveFieldInfoType::WithOptionalSpan,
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
    }

    Error::new_spanned(
        path,
        "Expected WithSpan<T>, WithLocation<T>, WithGenericLocation<T>, WithOptionalSpan<T>, GraphQLTypeAnnotation, Vec<T>, Option<T>, or NonEmpty<T> where T is a valid resolve field type",
    )
    .to_compile_error()
    .wrap_err()
}

fn get_resolve_field_info(
    field: &'_ syn::Field,
    index: usize,
    generics_map: &HashMap<syn::Ident, syn::GenericArgument>,
) -> Result<Option<ResolveFieldInfo>, proc_macro2::TokenStream> {
    let FieldAttributes {
        resolve_field,
        parent_variant,
        parent_from,
    } = collect_field_attributes(field.attrs.reference())?;

    let Some(resolve_field) = resolve_field else {
        if let Some(attr) = parent_variant {
            return Error::new_spanned(attr, "`#[parent_variant]` requires `#[resolve_field]`")
                .to_compile_error()
                .wrap_err();
        }
        if let Some(attr) = parent_from {
            return Error::new_spanned(attr, "`#[parent_from]` requires `#[resolve_field]`")
                .to_compile_error()
                .wrap_err();
        }
        return None.wrap_ok();
    };

    let (field_type, parent_construction) = match parse_resolve_field_form(resolve_field)? {
        ResolveFieldForm::Transparent => {
            if let Some(attr) = parent_variant {
                return Error::new_spanned(
                    attr,
                    "`#[resolve_field(transparent)]` cannot combine with `#[parent_variant]`",
                )
                .to_compile_error()
                .wrap_err();
            }
            if let Some(attr) = parent_from {
                return Error::new_spanned(
                    attr,
                    "`#[resolve_field(transparent)]` cannot combine with `#[parent_from]`",
                )
                .to_compile_error()
                .wrap_err();
            }
            if type_is_with_span(field.ty.reference()) {
                return Error::new_spanned(
                field.ty.reference(),
                "`#[resolve_field(transparent)]` on a `WithSpan<T>` field is a compile error: span-checked descent is the unmarked `#[resolve_field]` form",
            )
            .to_compile_error()
            .wrap_err();
            }
            (
                ResolveFieldInfoTypeWrapper::Transparent,
                ParentConstruction::Transparent,
            )
        }
        ResolveFieldForm::Spanned(form) => {
            if let (Some(_), Some(attr)) = (parent_variant, parent_from) {
                return Error::new_spanned(
                    attr,
                    "cannot combine `#[parent_variant]` and `#[parent_from]`",
                )
                .to_compile_error()
                .wrap_err();
            }
            let parent = if let Some(attr) = parent_from {
                parse_parent_from(attr)?;
                ParentConstruction::FromContainer
            } else {
                match parent_variant {
                    Some(attr) => ParentConstruction::EnumVariant(parse_parent_variant(attr)?),
                    None => ParentConstruction::ContainerPath,
                }
            };
            let syn::Type::Path(child) = field.ty.reference() else {
                return Error::new_spanned(
                    field.ty.reference(),
                    "#[resolve_field] fields must be path types",
                )
                .to_compile_error()
                .wrap_err();
            };
            (
                parse_resolve_field_type(child.path.reference(), form, generics_map)?,
                parent,
            )
        }
    };

    // A named field is accessed by name, a tuple field by index.
    let field_accessor = match field.ident.reference() {
        Some(ident) => quote!(#ident),
        None => {
            let index = syn::Index::from(index);
            quote!(#index)
        }
    };

    ResolveFieldInfo {
        field_accessor,
        field_type,
        parent_construction,
    }
    .wrap_some()
    .wrap_ok()
}
```
