use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, RelativePathToSourceFile};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
};
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;
use crate::module::{Import, ImportKind, ImportSpecifier};
use crate::names::{RUNTIME, resolver_alias};
use crate::project::{field_export, source_from_artifact_folder};

#[derive(Default)]
pub(crate) struct ModuleImports(BTreeSet<ImportedName>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ImportedName {
    /// `import type { <name> } from '@isograph/runtime'`
    RuntimeType(RuntimeTypeName),
    Resolver(SelectableKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RuntimeTypeName {
    ExecutionPlan,
    SelectionName,
}

impl RuntimeTypeName {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            RuntimeTypeName::ExecutionPlan => "ExecutionPlan",
            RuntimeTypeName::SelectionName => "SelectionName",
        }
    }
}

impl ModuleImports {
    pub(crate) fn add(&mut self, name: ImportedName) {
        self.0.insert(name);
    }
}

/// The derived `Ord` orders import statements. Packages come before relative modules, and the
/// specifiers of one variant are in byte order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedModule {
    Package(&'static str),
    Relative(String),
}

struct ImportedBinding {
    from: ImportedModule,
    kind: ImportKind,
    specifier: ImportSpecifier,
}

/// Returns the import statements that the module at `importer` needs for `imports`, one
/// statement for each module and kind. Statements from packages come first and statements from
/// relative modules after, and each group is in byte order of the specifier. The names in a
/// statement are in byte order of their local names. Returns `Err` when an imported field has
/// no exported const, or when no relative path leads from the artifact folder to a source file.
pub(crate) fn import_statements<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
    imports: ModuleImports,
) -> DiagnosticResult<Vec<Import>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    imports
        .0
        .into_iter()
        .map(|name| imported_binding(db, client, importer, name))
        .try_fold(
            BTreeMap::<(ImportedModule, ImportKind), BTreeMap<String, ImportSpecifier>>::new(),
            |mut statements, binding| {
                let binding = binding?;
                statements
                    .entry((binding.from, binding.kind))
                    .or_default()
                    .insert(binding.specifier.local_name().to_owned(), binding.specifier);
                statements.wrap_ok::<Diagnostic>()
            },
        )?
        .into_iter()
        .map(|((from, kind), specifiers)| Import {
            kind,
            specifiers: specifiers.into_values().collect(),
            from: match from {
                ImportedModule::Package(package) => package.to_owned(),
                ImportedModule::Relative(specifier) => specifier,
            },
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

fn imported_binding<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
    name: ImportedName,
) -> DiagnosticResult<ImportedBinding>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    match name {
        ImportedName::RuntimeType(name) => ImportedBinding {
            from: ImportedModule::Package(RUNTIME),
            kind: ImportKind::Type,
            specifier: ImportSpecifier::plain(name.as_str()),
        }
        .wrap_ok(),
        ImportedName::Resolver(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            ImportedBinding {
                from: source_module(db, importer, export.path)?,
                kind: ImportKind::Value,
                specifier: ImportSpecifier::renamed(export.name.lookup(), resolver_alias(key)),
            }
            .wrap_ok()
        }
    }
}

/// Returns the specifier with which the module at `importer` imports the module at `target`.
/// `target` is a path from the artifact folder without an extension. The specifier is one `..`
/// for each folder between the artifact folder and `importer`, followed by `target`.
fn relative_module(importer: &ArtifactPath, target: &str) -> ImportedModule {
    let from_importer = importer
        .0
        .split('/')
        .skip(1)
        .map(|_| "..")
        .chain(std::iter::once(target))
        .collect::<Vec<_>>()
        .join("/");
    ImportedModule::Relative(if from_importer.starts_with("../") {
        from_importer
    } else {
        format!("./{from_importer}")
    })
}

fn source_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    importer: &ArtifactPath,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<ImportedModule> {
    relative_module(
        importer,
        source_from_artifact_folder(db, path).clone_err()?.as_str(),
    )
    .wrap_ok()
}
