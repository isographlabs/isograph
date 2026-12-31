use std::collections::BTreeMap;
use std::path::PathBuf;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, DefinitionLocation, DescriptionValue, Diagnostic,
    DiagnosticResult, EntityName, FileSpan, LoadableText, RelativePathToSourceFile, SelectableName,
    relative_path_from_absolute_and_working_directory,
};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_compiler::{
    Addition, Additions, ClientId, CompilationProfile, ConfigFile, ConfigText, EmptyDirectiveSet,
    Entity, EntityBody, Field, FieldOwner, FieldParameter, IsographDb, Member, ParameterSource,
    PlanIndex, Plugin, PluginFile, PluginStep, SelectableDeclarationDirectiveSet, StepIndex,
    Struct, Variant, WithFiles, plans_of_entrypoint, root_type, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

use crate::hover_for_position;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

pub(crate) fn client() -> ClientId {
    ClientId(1)
}

pub(crate) fn config_directory() -> CurrentWorkingDirectory {
    let directory =
        AbsolutePath::try_from(PathBuf::from("/tmp/proj")).expect("the test path is absolute");
    CurrentWorkingDirectory::try_from(directory.reference()).expect("the test path is UTF-8")
}

pub(crate) fn source_path(path: &str) -> RelativePathToSourceFile {
    let directory = config_directory();
    let path =
        AbsolutePath::try_from(directory.as_path().join(path)).expect("the test path is absolute");
    relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the test path is UTF-8")
}

pub(crate) fn hover_text(
    db: &IsographDb<TestProfile>,
    file: &str,
    position: lsp_types::Position,
) -> Option<String> {
    let hover = hover_for_position(db, client(), source_path(file), position, |_| None)?;
    match hover.contents {
        lsp_types::HoverContents::Markup(markup) => markup.value.wrap_some(),
        contents => panic!("expected markup contents, got {contents:?}"),
    }
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    set_files(&mut db, files);
    db
}

fn set_files(db: &mut IsographDb<TestProfile>, files: &[(&str, &str)]) {
    db.set(config_directory());
    for (file, contents) in files {
        db.insert_disk_file(source_path(file), contents.dereference().to_owned());
    }
}

#[derive(Debug)]
struct SillyPlugin;

impl Plugin<TypeScriptHostLanguage> for SillyPlugin {
    const NAME: &'static str = "silly";

    type Config = ();

    fn files((): &()) -> DiagnosticResult<Vec<PathBuf>> {
        Vec::new().wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        let on_root = owner == FieldOwner::from(root_type().reference());
        let file = PluginFile::named("silly", TypeScriptArtifact("".to()));
        let field = Field {
            description: description("The *silly* text."),
            parent: root_type(),
            type_parameters: Vec::new(),
            parameters: FieldParameter {
                name: "text".intern().to(),
                type_: string_type(),
                source: ParameterSource::Caller,
                description: description("What it says."),
            }
            .wrap_vec(),
            target: string_type().wrap_some(),
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: file.export("silly"),
        };
        (on_root && name == "silly")
            .to_option()
            .map(|()| WithFiles {
                value: field,
                files: file.wrap_vec(),
            })
            .wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
        let entity = match name.lookup() {
            "SillyPet" => {
                let name = Member {
                    type_: string_type(),
                    description: description("What it is called."),
                };
                Entity {
                    description: description("A pet of the plugin."),
                    type_parameters: Vec::new(),
                    body: EntityBody::Struct(Struct {
                        id: None,
                        members: BTreeMap::from([("name".intern().to(), name)]),
                    }),
                }
            }
            "SillyMood" => {
                let hungry = Variant {
                    payload: string_type().wrap_some(),
                    description: description("It wants something."),
                };
                Entity {
                    description: None,
                    type_parameters: Vec::new(),
                    body: EntityBody::Enum(BTreeMap::from([("Hungry".intern().to(), hungry)])),
                }
            }
            "SillyError" => return Diagnostic::new("No.", None).wrap_err(),
            _ => return None.wrap_ok(),
        };
        WithFiles {
            value: entity,
            files: Vec::new(),
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
    ) -> DiagnosticResult<Vec<EntityName>> {
        ["SillyPet", "SillyMood", "SillyError"]
            .map(|name| name.intern().to())
            .to_vec()
            .wrap_ok()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        (): &(),
        entrypoints: &[LoadableText],
    ) -> Additions<TypeScriptHostLanguage> {
        let file = PluginFile::named("silly", TypeScriptArtifact("".to()));
        let step = PluginStep {
            function: file.export("silly"),
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            arguments: BTreeMap::new(),
            globals: BTreeMap::from([("cache".intern().to(), string_type())]),
        };
        let addition = Addition {
            plan: PlanIndex(0),
            index: StepIndex(0),
            step,
        };
        let plans = entrypoints
            .iter()
            .flat_map(|entrypoint| plans_of_entrypoint(db, client, entrypoint.dereference()))
            .flatten()
            .map(|plan| {
                let additions = WithFiles {
                    value: addition.clone().wrap_vec(),
                    files: Vec::new(),
                };
                (plan.clone(), additions.wrap_ok())
            })
            .collect();
        Additions {
            plans,
            files: file.wrap_vec().wrap_ok(),
        }
    }

    fn entity_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        entity: EntityName,
    ) -> Option<DefinitionLocation> {
        silly_location(entity.lookup())
    }

    fn field_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        _: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        silly_location(name.lookup())
    }
}

fn description(text: &str) -> Option<DescriptionValue> {
    DescriptionValue::from(text.intern()).wrap_some()
}

pub(crate) const SILLY_TEXT: &str = "silly SillyPet name SillyMood";

fn silly_location(name: &str) -> Option<DefinitionLocation> {
    let start = SILLY_TEXT.find(name)?;
    DefinitionLocation {
        path: source_path("silly.txt"),
        span: FileSpan(Span::from_usize(start, start + name.len())),
    }
    .wrap_some()
}

pub(crate) fn db_with_silly_plugin(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::new(&[&SillyPlugin]);
    set_files(&mut db, files);
    let config = r#"{ "source_files": ["src/**"], "plugins": { "silly": null } }"#;
    db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
    db
}
