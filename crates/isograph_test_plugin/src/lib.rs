use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile, SelectableName,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter, FileSpan, IsoType, IsographDb,
    LoadablePlanKey, ParameterSource, PlanIndex, PlanStep, Plugin, PluginExport, PluginFile,
    SelectableDeclarationDirectiveSet, SelectableKey, StepIndex, Struct, WithFiles, field_key,
    field_step, file_contents, plugin_file, reached_plans, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

/// Defines the field `Root.silly to String`, whose value is the text of a file,
/// and the field `T.log(text: String) @disposable`, which prints its argument
/// and the ID of the record, if the record has one, when it is constructed and
/// at its cleanup. Each `!` in the file is an error. The plan of each `fn` and
/// the plan of the records of `PresidentRef.fetch` start and end with a step of
/// `log`. Also defines the entities `SillyPet`, `SillyMood` and `SillyFood`,
/// and the fields `Root.sillyPet to SillyPet` and `SillyPet.shout`.
#[derive(Debug)]
pub struct TestPlugin;

#[derive(Deserialize)]
pub struct TestConfig {
    file: PathBuf,
}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn files(config: &TestConfig) -> Vec<PathBuf> {
        config.file.clone().wrap_vec()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<WithFiles<Field, TypeScriptHostLanguage>> {
        if owner == FieldOwner::EveryType && name == "log" {
            let field = Field {
                parent: every_type(),
                parameters: FieldParameter {
                    name: "text".intern().to(),
                    type_: string_type(),
                    source: ParameterSource::Caller,
                }
                .wrap_vec(),
                target: None,
                directive_set: SelectableDeclarationDirectiveSet::Disposable(
                    DisposableDirectiveSet::default(),
                ),
                function: PluginExport {
                    file: "log".intern().to(),
                    name: "log".intern().to(),
                },
            };
            return WithFiles {
                value: field,
                files: file("log", LOG).wrap_vec(),
            }
            .wrap_some();
        }
        let FieldOwner::Entity(entity) = owner else {
            return None;
        };
        let (target, function_file, files) = match (entity.lookup(), name.lookup()) {
            ("Root", "silly") => (
                string_type().wrap_some(),
                "silly",
                silly_files(db, client, config),
            ),
            ("Root", "sillyPet") => (
                entity_type("SillyPet").wrap_some(),
                "silly",
                silly_files(db, client, config),
            ),
            ("SillyPet", "shout") => (None, "shout", file("shout", SHOUT).wrap_vec()),
            _ => return None,
        };
        let field = Field {
            parent: entity_type(entity.lookup()),
            parameters: Vec::new(),
            target,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: PluginExport {
                file: function_file.intern().to(),
                name: name.unchecked_conversion(),
            },
        };
        WithFiles {
            value: field,
            files,
        }
        .wrap_some()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        let names: &[&str] = match owner {
            FieldOwner::EveryType => &["log"],
            FieldOwner::Entity(entity) => match entity.lookup() {
                "Root" => &["silly", "sillyPet"],
                "SillyPet" => &["shout"],
                _ => &[],
            },
        };
        names.iter().map(|name| name.intern().to()).collect()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        name: EntityName,
    ) -> Option<Entity> {
        match name.lookup() {
            "SillyPet" => Entity::Struct(Struct {
                id: None,
                members: BTreeMap::from([
                    ("name".intern().to(), string_type()),
                    ("mood".intern().to(), entity_type("SillyMood")),
                ]),
            }),
            "SillyMood" => Entity::Enum(BTreeMap::from([
                ("Happy".intern().to(), None),
                ("Hungry".intern().to(), entity_type("SillyFood").wrap_some()),
            ])),
            "SillyFood" => Entity::Struct(Struct {
                id: None,
                members: BTreeMap::from([("wants".intern().to(), string_type())]),
            }),
            _ => return None,
        }
        .wrap_some()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
    ) -> Vec<EntityName> {
        ["SillyPet", "SillyMood", "SillyFood"]
            .map(|name| name.intern().to())
            .to_vec()
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        _: &TestConfig,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        file_contents(db, client, path)
            .iter()
            .flat_map(|text| text.match_indices('!'))
            .map(|(start, mark)| {
                let span = FileSpan(Span::from_usize(start, start + mark.len()));
                Diagnostic::new("Unexpected `!`.", span)
            })
            .collect()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        _: &TestConfig,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<Vec<Addition>> {
        let log = |plan: PlanIndex, index: StepIndex, text: &str| -> DiagnosticResult<Addition> {
            let field = field_key("log".intern().to(), every_type().reference());
            let arguments = ArgumentValue::String(text.intern().to()).wrap_vec();
            let step = field_step(db, client, field, arguments)?;
            Addition { plan, index, step }.wrap_ok()
        };
        let fetch = SelectableKey::bare("PresidentRef".intern().to(), "fetch".intern().to());
        let plans = reached_plans(db, client, root.clone()).clone_err()?;
        let mut fetched = BTreeSet::new();
        for plan in plans {
            for (step, nested) in plan.steps(db, client)? {
                if matches!(step, PlanStep::Field(step) if step.field == fetch) {
                    fetched.extend(nested);
                }
            }
        }
        let fetched = fetched.into_iter().map(|plan| (plan, "PresidentRef.fetch"));
        std::iter::once((PlanIndex(0), "fn"))
            .chain(fetched)
            .flat_map(|(plan, name)| {
                let end = StepIndex(plans[plan.0].nested.len());
                [
                    log(plan, StepIndex(0), name),
                    log(plan, end, format!("the last step of {name}").as_str()),
                ]
            })
            .collect()
    }
}

fn entity_type(name: &str) -> IsoType {
    IsoType::Entity(EntityType::new(name.intern().to(), Vec::new()))
}

/// The parent of a field that is defined on every type.
fn every_type() -> IsoType {
    IsoType::Parameter("T".intern().to())
}

fn file(name: &str, text: impl Into<String>) -> PluginFile<TypeScriptHostLanguage> {
    PluginFile {
        name: name.intern().to(),
        content: TypeScriptArtifact(text.into()),
    }
}

fn silly_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &TestConfig,
) -> Vec<PluginFile<TypeScriptHostLanguage>> {
    let path = plugin_file(db, config.file.as_path());
    let text = file_contents(db, client, path)
        .as_deref()
        .unwrap_or_default();
    let value = serde_json::Value::from(text);
    vec![
        file("silly", SILLY),
        file("text", format!("export const text = {value};\n")),
    ]
}

const LOG: &str = "type Input = {
  readonly self: { readonly id?: unknown } | null;
  readonly parameters: { readonly text: string };
};

export const log = ({ self, parameters: { text } }: Input) => {
  const subject = self?.id == null ? text : `${text} ${self.id}`;
  console.log(`created ${subject}`);
  return [text, () => console.log(`destroyed ${subject}`)] as const;
};
";

const SILLY: &str = "import { applyDirectly } from '@isograph/runtime';
import { text } from './text';

export const silly = () => applyDirectly(text);

export const sillyPet = () =>
  applyDirectly({
    name: 'Rex',
    mood: { kind: 'SillyMood.Hungry', value: { wants: 'a bone' } },
  });
";

const SHOUT: &str = "import type { SillyPet } from '../../types';

export const shout = ({ self }: { readonly self: SillyPet }) =>
  `${self.name.toUpperCase()}!`;
";
