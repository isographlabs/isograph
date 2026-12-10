use std::collections::BTreeMap;
use std::path::Path;

use common_lang_types::{ConstExportName, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use isograph_compiler::{DeclaredEntity, DeclaredField, SelectableKey, SourceDeclarations};

use crate::ArtifactError;

/// The declarations of a project, indexed for the builders.
pub(crate) struct Project<'a> {
    pub artifact_folder: &'a Path,
    pub declarations: &'a SourceDeclarations<ConstExportName>,
    entities: BTreeMap<EntityName, &'a DeclaredEntity<ConstExportName>>,
    fields: BTreeMap<SelectableKey, &'a DeclaredField<ConstExportName>>,
}

impl<'a> Project<'a> {
    pub(crate) fn new(
        artifact_folder: &'a Path,
        declarations: &'a SourceDeclarations<ConstExportName>,
    ) -> Self {
        Project {
            artifact_folder,
            declarations,
            entities: declarations
                .entities
                .iter()
                .map(|entity| (entity.name, entity))
                .collect(),
            fields: declarations
                .fields
                .iter()
                .map(|field| (field.key, field))
                .collect(),
        }
    }

    /// `EntityNotDeclared` when no `entity` literal declares `name`.
    pub(crate) fn entity(
        &self,
        name: EntityName,
    ) -> Result<&'a DeclaredEntity<ConstExportName>, ArtifactError> {
        self.entities
            .get(&name)
            .copied()
            .ok_or(ArtifactError::EntityNotDeclared(name))
    }

    /// `FieldNotDeclared` when no `field` literal declares `key`.
    pub(crate) fn field(
        &self,
        key: SelectableKey,
    ) -> Result<&'a DeclaredField<ConstExportName>, ArtifactError> {
        self.fields
            .get(&key)
            .copied()
            .ok_or(ArtifactError::FieldNotDeclared(key))
    }

    /// The specifier of the source file at `path` from `iso.ts`.
    pub(crate) fn source_from_artifact_folder(&self, path: RelativePathToSourceFile) -> String {
        let source = Path::new(path.lookup()).with_extension("");
        let relative = pathdiff::diff_paths(source.as_path(), self.artifact_folder)
            .map(|relative| relative.to_string_lossy().into_owned())
            .unwrap_or_else(|| source.to_string_lossy().trim_start_matches('/').to_owned())
            .replace('\\', "/");
        if relative.starts_with("../") {
            relative
        } else {
            format!("./{relative}")
        }
    }
}
