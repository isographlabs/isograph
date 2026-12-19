use common_lang_types::DiagnosticResult;
use iso_types_typescript::typescript_declaration;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, iso_declarations,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::identifier::{Identifier, IdentifierError};
use crate::imports::{AliasOrigin, ModuleImports};
use crate::module::{TypeAlias, TypeParam, TypeScriptItem, TypeScriptModule};
use crate::names::TYPES;
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn types_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(types_module(db, client)?)
}

/// The module `types.ts` exports the alias of each entity whose declaration
/// has no error, and of `Option`, `Result` and `Never`, in name order.
pub(crate) fn types_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let declarations = iso_declarations(db, client)
        .validated
        .declarations
        .reference();
    let mut imports = ModuleImports::default();
    let items = declarations
        .names()
        .filter_map(|name| typescript_declaration(declarations, name))
        .map(|declaration| {
            TypeScriptItem::ExportedTypeAlias(TypeAlias {
                name: Identifier::try_from(declaration.name.0.as_str())?,
                type_params: declaration
                    .type_parameters
                    .iter()
                    .map(|parameter| {
                        Identifier::try_from(parameter.0.as_str()).map(TypeParam::plain)
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                aliased: imports
                    .converted_type(declaration.aliased.reference(), AliasOrigin::ThisModule)?,
            })
            .wrap_ok::<IdentifierError>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let path = ArtifactPath::try_from(format!("{TYPES}.ts"))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}
