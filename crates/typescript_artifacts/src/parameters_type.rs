use crate::identifier::Identifier;
use crate::imports::{LocalName, ModuleImports};
use crate::module::{TupleMember, TypeAlias, TypeScriptItem, TypeScriptModule, TypeScriptType};
use crate::names::{FieldArtifact, artifact_path};
use crate::{TypeScriptLiteralContext, printed};
use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName};
use intern::Lookup;
use isograph_compiler::{
    ArgumentDefinition, ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    SelectableKey, field_argument_definitions,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

/// `None` when the field declares no argument.
#[memo]
pub(crate) fn parameters_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let definitions = field_argument_definitions(db, client, entity, selectable).clone_err()?;
    if definitions.is_empty() {
        return None.wrap_ok();
    }
    printed(parameters_type_module(
        db,
        client,
        SelectableKey { entity, selectable },
        definitions.as_slice(),
    )?)?
    .wrap_some()
    .wrap_ok()
}

/// The module `<E>/fields/<f>/parameters_type.ts` exports the tuple type of
/// the arguments that the field's function receives as `parameters`.
fn parameters_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    definitions: &[ArgumentDefinition],
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::ParametersType(field))?;
    let members = definitions
        .iter()
        .map(|definition| {
            TupleMember {
                label: Identifier::try_from(definition.name.lookup()).map_err(|error| {
                    Diagnostic::new(
                        format!(
                            "`{field}` declares an argument that cannot label an element of the tuple type of the field's arguments. {error}"
                        ),
                        None,
                    )
                })?,
                type_: imports.bare_entity_type(db, client, definition.type_?)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params: Vec::new(),
        name,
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
