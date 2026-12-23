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
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn types_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let items = entity_names(db, client)
        .iter()
        .copied()
        .filter(|name| native_type(name.dereference()).is_none())
        .map(|name| {
            let entity = entity_host_shape(db, client, name)
                .map_err(|error| Diagnostic::new(error.to_string(), None))?;
            iso_type_alias(name, entity, &mut imports).map_err(Diagnostic::from)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let path = ArtifactPath::try_from("types.ts".to_owned())?;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, path)?,
        path,
        items,
    })
}
