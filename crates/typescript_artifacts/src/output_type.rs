use common_lang_types::{
    DiagnosticResult, EntityName, EntityNameAndSelectableName, SelectableName,
};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, SelectableKind, field_directive_set,
    selectable_kind,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{IdentifierError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName};
use crate::module::{
    DeclaredConst, IndexedAccess, TypeAlias, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType,
};
use crate::names::{CONSTRUCTED_FIELD, FieldArtifact, artifact_path};
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn output_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(output_type_module(
        db,
        client,
        SelectableKey { entity, selectable },
    )?)
}

/// For a field declared without `to`, the module
/// `<E>/fields/<f>/output_type.ts` exports the type of the field's value. For a
/// field declared with `to`, the module exports `<E>__<f>__constructed_field`,
/// a declared const whose type is the `ConstructedField` that the field's
/// function returns.
pub(crate) fn output_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let kind = selectable_kind(db, client, field.entity, field.selectable).clone_err()?;
    let directives = field_directive_set(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .clone_err()?;
    let mut imports = ModuleImports::default();
    let returned = resolver_return_type(field, directives.dereference(), &mut imports)?;
    let items = match kind {
        SelectableKind::Opaque => TypeScriptItem::ExportedTypeAlias(TypeAlias {
            type_params: Vec::new(),
            name: imports.identifier(LocalName::OutputType(field))?,
            aliased: returned,
        })
        .wrap_vec(),
        SelectableKind::To(_) => vec![
            TypeScriptItem::DeclaredConst(DeclaredConst {
                name: imports.identifier(LocalName::Generated(CONSTRUCTED_FIELD))?,
                type_: returned,
            }),
            TypeScriptItem::ExportedDeclaredConst(DeclaredConst {
                name: imports.identifier(LocalName::ConstructedField(field))?,
                type_: checked_constructed_field(&mut imports)?,
            }),
        ],
    };
    let path = ArtifactPath::try_from(artifact_path(field, FieldArtifact::OutputType))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

/// The type is `ReturnType<typeof resolver>`, or
/// `ReturnType<typeof resolver>[0]` for a field declared `@disposable`.
fn resolver_return_type(
    field: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let returned = TypeScriptType::generic(
        imports.identifier(LocalName::Generated("ReturnType"))?,
        imports.resolver_type(field)?.wrap_vec(),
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
    .wrap_ok()
}

/// `CheckedConstructedField<typeof constructedField, typeof
/// constructedField.mergedSelectionSet<ConstructedOnRecord>, typeof
/// constructedField.readerSelectionSet<ConstructedOnRecord, object>>`
fn checked_constructed_field(
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let on_record = imports.runtime_type(RuntimeTypeName::ConstructedOnRecord)?;
    let constructed_field = imports.identifier(LocalName::Generated(CONSTRUCTED_FIELD))?;
    imports.generic_runtime_type(
        RuntimeTypeName::CheckedConstructedField,
        vec![
            TypeScriptType::typeof_query(constructed_field, Vec::new(), Vec::new()),
            TypeScriptType::typeof_query(
                constructed_field,
                PropertyName::try_from("mergedSelectionSet")?.wrap_vec(),
                on_record.clone().wrap_vec(),
            ),
            TypeScriptType::typeof_query(
                constructed_field,
                PropertyName::try_from("readerSelectionSet")?.wrap_vec(),
                vec![
                    on_record,
                    TypeScriptType::Keyword(TypeScriptKeyword::Object),
                ],
            ),
        ],
    )
}
