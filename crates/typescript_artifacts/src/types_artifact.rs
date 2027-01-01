use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, entity_host_shape,
    entity_names, keys_for_entity, opaque_entity_export,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::generated_names::GeneratedModule;
use crate::imports::{EntityExport, ModuleImports};
use crate::iso_type_alias::iso_type_alias;
use crate::module::TypeScriptModule;
use crate::native_type::native_type;
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed};

#[memo(raw)]
pub(crate) fn types_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let mut imports = ModuleImports::default();
    let items = entity_names(db, client)
        .iter()
        .copied()
        .filter(|name| native_type(name.dereference()).is_none())
        .map(|name| {
            let entity = entity_host_shape(db, client, name)?;
            let export = match opaque_entity_export(db, client, name) {
                Some(_) => EntityExport::Type,
                None => EntityExport::Value,
            };
            let key_descriptions = keys_for_entity(db, client, name)
                .iter()
                .filter_map(|key| (key.name, key.description?).wrap_some())
                .collect::<BTreeMap<_, _>>();
            iso_type_alias(
                name,
                entity.reference(),
                export,
                key_descriptions.reference(),
                &mut imports,
            )
            .map_err(Diagnostic::from)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let file = GeneratedModule::Types;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    })
}
