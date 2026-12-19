use crate::identifier::Identifier;
use crate::imports::{AliasOrigin, ModuleImports};
use crate::module::{
    TupleMember, TypeAlias, TypeParam, TypeScriptItem, TypeScriptModule, TypeScriptType,
};
use crate::names::{FieldArtifact, artifact_path, parameters_type_name};
use crate::output_type::field_type_parameters;
use crate::{TypeScriptLiteralContext, printed};
use common_lang_types::{Diagnostic, DiagnosticResult};
use iso_types::Field;
use iso_types_typescript::{TypeScriptTuple, typescript_parameters};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
    declared_iso_field, iso_declarations,
};
use pico_macros::memo;
use prelude::Postfix;

/// `None` when the field declares no argument.
#[memo]
pub(crate) fn parameters_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let declared = declared_iso_field(db, client, field)?;
    if declared.parameters().is_empty() {
        return None.wrap_ok();
    }
    printed(parameters_type_module(db, client, field, declared)?)?
        .wrap_some()
        .wrap_ok()
}

/// The module `<E>/fields/<f>/parameters_type.ts` exports the tuple type of
/// the arguments that the field's function receives as `parameters`, generic
/// over the field's type parameters.
fn parameters_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    declared: &Field,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let TypeScriptTuple(parameters) = typescript_parameters(
        iso_declarations(db, client)
            .validated
            .declarations
            .reference(),
        declared,
    );
    let members = parameters
        .iter()
        .map(|(name, type_)| {
            TupleMember {
                label: Identifier::try_from(name.0.as_str()).map_err(|error| {
                    Diagnostic::new(
                        format!(
                            "`{field}` declares an argument that cannot label an element of the tuple type of the field's arguments. {error}"
                        ),
                        None,
                    )
                })?,
                type_: imports.converted_type(type_, AliasOrigin::TypesModule)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: parameters_type_name(field)?,
        type_params: field_type_parameters(declared)?
            .into_iter()
            .map(TypeParam::plain)
            .collect(),
        aliased: TypeScriptType::Tuple(members),
    })
    .wrap_vec();
    let path = ArtifactPath::try_from(artifact_path(field, FieldArtifact::ParametersType))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}
