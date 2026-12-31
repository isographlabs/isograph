use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, DescriptionValue, Diagnostic, DiagnosticResult, EntityName, Location,
    RelativePathToSourceFile, SelectableName, TextSource,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter, FileSpan, IsoType, IsographDb,
    LoadablePlanKey, ParameterSource, PlanIndex, PlanStep, Plugin, PluginFile, PluginStep,
    SelectableDeclarationDirectiveSet, SelectableKey, StepIndex, Struct, WithFiles, file_contents,
    plugin_file, reached_plans, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

/// Defines the field `Root.silly to String`, whose value is the text of a file,
/// and the field `T.log(text: String) @disposable`, which prints its argument
/// and the ID of the record, if the record has one, when it is constructed and
/// at its cleanup. Each `!` in the file is an error. The first `?` is an error
/// of the two fields that read the file. The plan of each `fn` and
/// the plan of the records of `PresidentRef.fetch` start and end with a step
/// that calls the function of `log`. Also defines the entities `SillyPet`,
/// `SillyMood`, `SillyFood` and `Voice`, and the fields
/// `Root.sillyPet to SillyPet`, `SillyPet.shout(voice: Voice @global)` and
/// `SillyPet.bring<U>(toy: U)`, whose value is its argument.
/// The two fields that read the file have the whole text as their location.
#[derive(Debug)]
pub struct TestPlugin;

#[derive(Deserialize)]
pub struct TestConfig {
    file: PathBuf,
}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn files(config: &TestConfig) -> DiagnosticResult<Vec<PathBuf>> {
        config.file.clone().wrap_vec().wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        if owner == FieldOwner::EveryType && name == "log" {
            let file = log_file();
            let description = "Prints `text` when it is constructed and at its cleanup.";
            let field = Field {
                description: DescriptionValue::from(description.intern()).wrap_some(),
                parent: every_type(),
                type_parameters: Vec::new(),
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
                function: file.export("log"),
            };
            return WithFiles {
                value: field,
                files: file.wrap_vec(),
            }
            .wrap_some()
            .wrap_ok();
        }
        let FieldOwner::Entity(entity) = owner else {
            return None.wrap_ok();
        };
        let key = (entity.lookup(), name.lookup());
        let (type_parameters, parameters, target, file, imported_files) = match key {
            ("Root", "silly") => (
                Vec::new(),
                Vec::new(),
                string_type().wrap_some(),
                silly_file(),
                text_file(db, client, config)?.wrap_vec(),
            ),
            ("Root", "sillyPet") => (
                Vec::new(),
                Vec::new(),
                entity_type("SillyPet").wrap_some(),
                silly_file(),
                text_file(db, client, config)?.wrap_vec(),
            ),
            ("SillyPet", "shout") => {
                let voice = FieldParameter {
                    name: "voice".intern().to(),
                    type_: entity_type("Voice"),
                    source: ParameterSource::Global,
                };
                let shout = TypeScriptArtifact(SHOUT.to_owned());
                let file = PluginFile::hashed("functions/shout", shout);
                (Vec::new(), voice.wrap_vec(), None, file, Vec::new())
            }
            ("SillyPet", "bring") => {
                let type_parameter = "U".intern().to();
                let toy = FieldParameter {
                    name: "toy".intern().to(),
                    type_: IsoType::Parameter(type_parameter),
                    source: ParameterSource::Caller,
                };
                let bring = TypeScriptArtifact(BRING.to_owned());
                let file = PluginFile::hashed("functions/bring", bring);
                (
                    type_parameter.wrap_vec(),
                    toy.wrap_vec(),
                    None,
                    file,
                    Vec::new(),
                )
            }
            _ => return None.wrap_ok(),
        };
        let field = Field {
            description: None,
            parent: entity_type(entity.lookup()),
            type_parameters,
            parameters,
            target,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: file.export(name.lookup()),
        };
        WithFiles {
            value: field,
            files: std::iter::once(file).chain(imported_files).collect(),
        }
        .wrap_some()
        .wrap_ok()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        let names: &[&str] = match owner {
            FieldOwner::EveryType => &["log"],
            FieldOwner::Entity(entity) => match entity.lookup() {
                "Root" => &["silly", "sillyPet"],
                "SillyPet" => &["shout", "bring"],
                _ => &[],
            },
        };
        let names = names.iter().map(|name| name.intern().to());
        names.collect::<Vec<_>>().wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
        let (entity, files) = match name.lookup() {
            "Voice" => {
                let file = PluginFile::named("voice", TypeScriptArtifact(VOICE.to_owned()));
                (Entity::Opaque(file.export("Voice")), file.wrap_vec())
            }
            "SillyPet" => {
                let members = BTreeMap::from([
                    ("name".intern().to(), string_type()),
                    ("mood".intern().to(), entity_type("SillyMood")),
                ]);
                (Entity::Struct(Struct { id: None, members }), Vec::new())
            }
            "SillyMood" => {
                let variants = BTreeMap::from([
                    ("Happy".intern().to(), None),
                    ("Hungry".intern().to(), entity_type("SillyFood").wrap_some()),
                ]);
                (Entity::Enum(variants), Vec::new())
            }
            "SillyFood" => {
                let members = BTreeMap::from([("wants".intern().to(), string_type())]);
                (Entity::Struct(Struct { id: None, members }), Vec::new())
            }
            _ => return None.wrap_ok(),
        };
        WithFiles {
            value: entity,
            files,
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
    ) -> DiagnosticResult<Vec<EntityName>> {
        ["SillyPet", "SillyMood", "SillyFood", "Voice"]
            .map(|name| name.intern().to())
            .to_vec()
            .wrap_ok()
    }

    fn field_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        (owner == FieldOwner::Entity("Root".intern().to())
            && matches!(name.lookup(), "silly" | "sillyPet"))
        .to_option()?;
        let path = plugin_file(db, config.file.as_path());
        let text = file_contents(db, client, path).as_ref()?;
        DefinitionLocation {
            path,
            span: FileSpan(Span::from_usize(0, text.len())),
        }
        .wrap_some()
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
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
        let file = log_file();
        let log = |plan: PlanIndex, index: StepIndex, text: &str| {
            let text = ArgumentValue::String(text.intern().to());
            let step = PluginStep {
                function: file.export("log"),
                directive_set: SelectableDeclarationDirectiveSet::Disposable(
                    DisposableDirectiveSet::default(),
                ),
                arguments: BTreeMap::from([("text".intern().to(), text)]),
                globals: BTreeMap::new(),
            };
            Addition { plan, index, step }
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
        let steps = std::iter::once((PlanIndex(0), "fn"))
            .chain(fetched)
            .flat_map(|(plan, name)| {
                let end = StepIndex(plans[plan.0].nested.len());
                [
                    log(plan, StepIndex(0), name),
                    log(plan, end, format!("the last step of {name}").as_str()),
                ]
            })
            .collect();
        WithFiles {
            value: steps,
            files: file.wrap_vec(),
        }
        .wrap_ok()
    }
}

fn entity_type(name: &str) -> IsoType {
    IsoType::Entity(EntityType::new(name.intern().to(), Vec::new()))
}

/// The parent of a field that is defined on every type.
fn every_type() -> IsoType {
    IsoType::Parameter("T".intern().to())
}

fn log_file() -> PluginFile<TypeScriptHostLanguage> {
    PluginFile::hashed("functions/log", TypeScriptArtifact(LOG.to_owned()))
}

fn silly_file() -> PluginFile<TypeScriptHostLanguage> {
    PluginFile::hashed("functions/silly", TypeScriptArtifact(SILLY.to_owned()))
}

fn text_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &TestConfig,
) -> DiagnosticResult<PluginFile<TypeScriptHostLanguage>> {
    let path = plugin_file(db, config.file.as_path());
    let text = file_contents(db, client, path)
        .as_deref()
        .unwrap_or_default();
    if let Some(start) = text.find('?') {
        let source = TextSource {
            relative_path_to_source_file: path,
            span: None,
        };
        let location = Location::new(source, Span::from_usize(start, start + 1));
        return Diagnostic::new("The text cannot be a question.", location.wrap_some()).wrap_err();
    }
    let value = serde_json::Value::from(text);
    let text = TypeScriptArtifact(format!("export const text = {value};\n"));
    PluginFile::named("text", text).wrap_ok()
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
import { text } from '../text';

export const silly = () => applyDirectly(text);

export const sillyPet = () =>
  applyDirectly({
    name: 'Henry',
    mood: { kind: 'SillyMood.Hungry', value: { wants: 'a bone' } },
  });
";

const SHOUT: &str = "import type { SillyPet, Voice } from '../../../types';

type Input = {
  readonly self: SillyPet;
  readonly parameters: { readonly voice: Voice };
};

export const shout = ({ self, parameters: { voice } }: Input) =>
  voice(self.name);
";

const BRING: &str = "type Input<U> = { readonly parameters: { readonly toy: U } };

export const bring = <U>({ parameters: { toy } }: Input<U>) => toy;
";

const VOICE: &str = "export type Voice = (text: string) => string;

export const voice: Voice = (text) => `${text.toUpperCase()}!`;
";
