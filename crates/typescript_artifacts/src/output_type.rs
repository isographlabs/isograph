use common_lang_types::ConstExportName;
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, DeclaredField, DeclaredFieldTarget, SelectableDeclarationDirectiveSet,
};
use prelude::Postfix;

use crate::module::{
    DeclaredConst, Import, ImportKind, ImportSpecifier, IndexedAccess, TypeAlias, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
use crate::names::{
    CONSTRUCTED_FIELD, OUTPUT_TYPE, RESOLVER, RUNTIME, artifact_path, constructed_field_name,
    output_type_name, source_from_field_folder,
};
use crate::project::Project;

/// `<E>/<f>/output_type.ts`: the type of what the field's function returns. For a field declared
/// with `to`, the field's three functions as `<E>__<f>__constructed_field`.
pub(crate) fn output_type_module(
    project: &Project<'_>,
    field: &DeclaredField<ConstExportName>,
) -> TypeScriptModule {
    let resolver = Import::named(
        ImportKind::Type,
        ImportSpecifier::renamed(field.context.lookup(), RESOLVER.to_owned()).wrap_vec(),
        source_from_field_folder(project.source_from_artifact_folder(field.path).as_str()),
    );
    let returned = resolver_return_type(field.directive_set);
    let (imports, items) = match field.target {
        DeclaredFieldTarget::Opaque => (
            resolver.wrap_vec(),
            TypeScriptItem::ExportedTypeAlias(TypeAlias {
                name: output_type_name(field.key),
                aliased: returned,
            })
            .wrap_vec(),
        ),
        DeclaredFieldTarget::To(_) => (
            vec![
                Import::named(
                    ImportKind::Type,
                    vec![
                        ImportSpecifier::plain("CheckedConstructedField"),
                        ImportSpecifier::plain("ConstructedOnRecord"),
                    ],
                    RUNTIME.to_owned(),
                ),
                resolver,
            ],
            vec![
                TypeScriptItem::DeclaredConst(DeclaredConst {
                    name: CONSTRUCTED_FIELD.to_owned(),
                    type_: returned,
                }),
                TypeScriptItem::ExportedDeclaredConst(DeclaredConst {
                    name: constructed_field_name(field.key),
                    type_: checked_constructed_field(),
                }),
            ],
        ),
    };
    TypeScriptModule {
        path: ArtifactPath(artifact_path(field.key, OUTPUT_TYPE)),
        imports,
        items,
    }
}

/// `ReturnType<typeof resolver>`, and `[0]` of it for a field declared `@disposable`.
fn resolver_return_type(directive_set: SelectableDeclarationDirectiveSet) -> TypeScriptType {
    let returned = TypeScriptType::generic(
        "ReturnType",
        TypeScriptType::typeof_query(RESOLVER, &[], Vec::new()).wrap_vec(),
    );
    match directive_set {
        SelectableDeclarationDirectiveSet::None(_) => returned,
        SelectableDeclarationDirectiveSet::Disposable(_) => TypeScriptType::IndexedAccess(
            IndexedAccess {
                object: returned,
                index: 0,
            }
            .boxed(),
        ),
    }
}

/// `CheckedConstructedField<typeof constructedField, typeof
/// constructedField.mergedSelectionSet<ConstructedOnRecord>, typeof
/// constructedField.readerSelectionSet<ConstructedOnRecord, object>>`
fn checked_constructed_field() -> TypeScriptType {
    let on_record = || TypeScriptType::reference("ConstructedOnRecord");
    TypeScriptType::generic(
        "CheckedConstructedField",
        vec![
            TypeScriptType::typeof_query(CONSTRUCTED_FIELD, &[], Vec::new()),
            TypeScriptType::typeof_query(
                CONSTRUCTED_FIELD,
                &["mergedSelectionSet"],
                on_record().wrap_vec(),
            ),
            TypeScriptType::typeof_query(
                CONSTRUCTED_FIELD,
                &["readerSelectionSet"],
                vec![
                    on_record(),
                    TypeScriptType::Keyword(TypeScriptKeyword::Object),
                ],
            ),
        ],
    )
}
