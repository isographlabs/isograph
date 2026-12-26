use common_lang_types::{Diagnostic, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, entity_host_shape,
    entity_names,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::built_in::native_type;
use crate::imports::ModuleImports;
use crate::iso_type::iso_type_alias;
use crate::module::TypeScriptModule;
use crate::names::GeneratedModule;
use crate::{NpmPackage, TypeScriptLiteralContext, printed};

#[memo(raw)]
pub(crate) fn types_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, PluginLibrary = NpmPackage>,
{
    let mut imports = ModuleImports::default();
    let items = entity_names(db, client)
        .iter()
        .copied()
        .filter(|name| native_type(name.dereference()).is_none())
        .map(|name| {
            let entity = entity_host_shape(db, client, name)?;
            iso_type_alias(name, entity.reference(), &mut imports).map_err(Diagnostic::from)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let file = GeneratedModule::Types;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    })
}
