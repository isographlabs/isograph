use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common_lang_types::{
    ConstExportName, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectableName,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter, FileSpan, IsoType, IsographDb,
    LoadablePlanKey, ParameterSource, PlanIndex, PlanStep, Plugin,
    SelectableDeclarationDirectiveSet, SelectableKey, StepIndex, Struct, field_key, field_step,
    file_contents, plugin_file, reached_plans, string_type,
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
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field> {
        if owner == FieldOwner::EveryType && name == "log" {
            return Field {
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
                function: name.unchecked_conversion(),
            }
            .wrap_some();
        }
        let FieldOwner::Entity(entity) = owner else {
            return None;
        };
        let target = match (entity.lookup(), name.lookup()) {
            ("Root", "silly") => string_type().wrap_some(),
            ("Root", "sillyPet") => entity_type("SillyPet").wrap_some(),
            ("SillyPet", "shout") => None,
            _ => return None,
        };
        Field {
            parent: entity_type(entity.lookup()),
            parameters: Vec::new(),
            target,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: name.unchecked_conversion(),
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

    fn artifact<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        name: ConstExportName,
    ) -> Option<TypeScriptArtifact> {
        let text = match name.lookup() {
            "log" => format!(
                "type Input = {{
  readonly self: {{ readonly id?: unknown }} | null;
  readonly parameters: {{ readonly text: string }};
}};

export const {name} = ({{ self, parameters: {{ text }} }}: Input) => {{
  const subject = self?.id == null ? text : `${{text}} ${{self.id}}`;
  console.log(`created ${{subject}}`);
  return [text, () => console.log(`destroyed ${{subject}}`)] as const;
}};
"
            ),
            "silly" => {
                let path = plugin_file(db, config.file.as_path());
                let text = file_contents(db, client, path)
                    .as_deref()
                    .unwrap_or_default();
                let value = serde_json::Value::from(text);
                format!(
                    "import {{ applyDirectly }} from '@isograph/runtime';

export const {name} = () => applyDirectly({value});
"
                )
            }
            "sillyPet" => format!(
                "import {{ applyDirectly }} from '@isograph/runtime';

export const {name} = () =>
  applyDirectly({{
    name: 'Rex',
    mood: {{ kind: 'SillyMood.Hungry', value: {{ wants: 'a bone' }} }},
  }});
"
            ),
            "shout" => format!(
                "import type {{ SillyPet }} from '../../types';

export const {name} = ({{ self }}: {{ readonly self: SillyPet }}) =>
  `${{self.name.toUpperCase()}}!`;
"
            ),
            _ => return None,
        };
        TypeScriptArtifact(text).wrap_some()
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
