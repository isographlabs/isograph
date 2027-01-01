use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, DiagnosticResult, EntityName, ExportName,
    SelectableName, relative_path_from_absolute_and_working_directory,
};
use intern::string_key::Intern;
use iso_types::{EntityType, FieldType};
use isograph_compiler::{
    Addition, ArtifactPath, ClientId, CompilationProfile, ConfigFile, ConfigText, Entity,
    EntityBody, Field, FieldOwner, FieldParameter, HostLanguage, IsoType, IsographDb,
    LoadablePlanKey, ParameterSource, PlanIndex, PlanStep, Plugin, PluginFile, PluginStep,
    SelectableDeclarationDirectiveSet, SelectableFunction, StepIndex, WithFiles, field_function,
    reached_plans, selected_plugin_fields,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use sha2::{Digest, Sha256};
use typescript_artifacts::TypeScriptArtifact;

struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

#[derive(Debug)]
struct TestPlugin;

fn file((name, contents): &(String, String)) -> PluginFile<TypeScriptHostLanguage> {
    PluginFile::named(name, TypeScriptArtifact(contents.as_str().to()))
}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = BTreeMap<String, (String, String)>;

    fn files(_: &Self::Config) -> DiagnosticResult<Vec<PathBuf>> {
        Vec::new().wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        let FieldOwner::Entity(entity) = owner else {
            return None.wrap_ok();
        };
        let key = format!("{entity}.{name}");
        let Some(function) = config.get(key.as_str()) else {
            return None.wrap_ok();
        };
        let parameters = [
            ("parameter", ParameterSource::Caller),
            ("global", ParameterSource::Global),
        ];
        let parameters = parameters.into_iter().filter_map(|(key, source)| {
            let key = format!("{key} {entity}.{name}");
            let (name, type_) = config.get(key.as_str())?;
            let type_ = EntityType::new(type_.intern().to(), Vec::new());
            FieldParameter {
                name: name.intern().to(),
                type_: IsoType::Entity(type_),
                source,
                description: None,
            }
            .wrap_some()
        });
        let parent = IsoType::Entity(EntityType::new(entity, Vec::new()));
        let target = config.get(format!("target {key}").as_str());
        let field = Field {
            description: None,
            parent: parent.clone(),
            type_parameters: Vec::new(),
            parameters: parameters.collect(),
            target: target.map(|(entity, _)| {
                EntityType::new(entity.intern().to(), FieldType::Opaque(()).wrap_vec()).to()
            }),
            directive_set: SelectableDeclarationDirectiveSet::None,
            function: file(function).export(function.0.as_str()),
        };
        let files = [key.as_str(), format!("file {key}").as_str()]
            .into_iter()
            .filter_map(|key| config.get(key))
            .map(file)
            .collect();
        WithFiles {
            value: field,
            files,
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &Self::Config,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
        let Some(type_) = config.get(format!("opaque {name}").as_str()) else {
            return None.wrap_ok();
        };
        let file = file(type_);
        let type_parameter = config.get(format!("parameter {name}").as_str());
        let type_parameters = type_parameter
            .into_iter()
            .map(|(name, _)| name.intern().to());
        WithFiles {
            value: Entity {
                description: None,
                type_parameters: type_parameters.collect(),
                body: EntityBody::Opaque(file.export(type_.0.as_str())),
            },
            files: file.wrap_vec(),
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &Self::Config,
    ) -> DiagnosticResult<Vec<EntityName>> {
        let entities = config.keys().filter_map(|key| key.strip_prefix("opaque "));
        let names = entities.map(|name| name.intern().to());
        names.collect::<Vec<_>>().wrap_ok()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
        let mut additions = Vec::new();
        let mut add = |key: &str, plan: PlanIndex, index: StepIndex| {
            let Some(function) = config.get(key) else {
                return;
            };
            let global = config.get(format!("global {key}").as_str());
            let global = global.map(|(name, type_)| {
                let type_ = EntityType::new(type_.intern().to(), Vec::new());
                (name.intern().to(), IsoType::Entity(type_))
            });
            let step = PluginStep {
                function: file(function).export(function.0.as_str()),
                directive_set: SelectableDeclarationDirectiveSet::None,
                arguments: BTreeMap::new(),
                globals: global.into_iter().collect(),
            };
            additions.push(Addition { plan, index, step });
        };
        let plans = reached_plans(db, client, root.clone()).clone_err()?;
        let end = |plan: PlanIndex| StepIndex(plans[plan.0].nested.len());
        add("prepend", PlanIndex(0), StepIndex(0));
        add("last", PlanIndex(0), end(PlanIndex(0)));
        if plans[0].nested.len() == 1 {
            for plan in plans {
                for (step, nested) in plan.steps(db, client)? {
                    if let (PlanStep::Variant(_), Some(plan)) = (step, nested) {
                        add("append", plan, end(plan));
                    }
                }
            }
        }
        let files = ["prepend", "last", "append", "file fn"];
        let files = files.into_iter().filter_map(|key| config.get(key));
        WithFiles {
            value: additions,
            files: files.map(file).collect(),
        }
        .wrap_ok()
    }
}

const CLIENT: ClientId = ClientId(1);

const HOME_PAGE: &str = "src/HomePage.tsx";

const FOUR_KINDS: &str = "
    export const User = iso(`entity User`)<null>();
    export const a = iso(`field Root.a`)(() => null);
    export const b = iso(`field Root.b @disposable`)(() => null);
    export const c = iso(`field Root.c to Array<User>`)(() => null);
    export const d = iso(`field Root.d to User @disposable`)(() => null);
    export const Page = iso(`field Root.Page => { a, b, c, d }`)(() => null);
    iso(`fn() => Page`);
";

const OPAQUE_TYPES: &str = "
    iso(`struct Edge<T> { node: T }`);
    iso(`struct Both<A, B, C> { a: A, b: B, c: C }`);
    export const one = iso(`field Root.one to Option<_>`)(() => null);
    export const edge = iso(`field Root.edge to Edge<_>`)(() => null);
    export const two = iso(`field<T> Edge<T>.two to Both<Edge<_>, T, _> @disposable`)(() => null);
    export const page = iso(`field Root.page => { one, edge { two } }`)(() => null);
";

fn sources(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::new(&[&TestPlugin]);
    let directory =
        AbsolutePath::try_from(PathBuf::from("/project")).expect("the test path is absolute");
    let directory =
        CurrentWorkingDirectory::try_from(directory.reference()).expect("the test path is UTF-8");
    db.set(directory);
    for (path, contents) in files {
        write_source(&mut db, path, contents);
    }
    db
}

fn write_source(db: &mut IsographDb<TestProfile>, path: &str, contents: &str) {
    let directory = db
        .get_singleton::<CurrentWorkingDirectory>()
        .expect("`sources` sets the directory")
        .dereference();
    let path =
        AbsolutePath::try_from(directory.as_path().join(path)).expect("the test path is absolute");
    let path = relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the test path is UTF-8");
    db.insert_disk_file(path, contents.to_owned());
}

fn project(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = sources(files);
    db.set(ConfigFile::Readable(ConfigText::Json(
        r#"{"source_files":["src/**"],"output_directory":"src"}"#.to_owned(),
    )));
    db
}

fn project_with_plugin(fields: &str, contents: &str) -> IsographDb<TestProfile> {
    let mut db = sources(&[(HOME_PAGE, contents)]);
    set_plugin_config(&mut db, fields);
    db
}

fn set_plugin_config(db: &mut IsographDb<TestProfile>, fields: &str) {
    db.set(ConfigFile::Readable(ConfigText::Json(format!(
        r#"{{"source_files":["src/**"],"output_directory":"src","plugins":{{"test":{fields}}}}}"#
    ))));
}

fn plugin_files(artifacts: &[(ArtifactPath, String)]) -> Vec<(&str, &str)> {
    artifacts
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .filter(|(path, _)| path.starts_with("plugins/"))
        .collect()
}

fn generated(files: &[(&str, &str)]) -> Vec<(ArtifactPath, String)> {
    artifacts_of(project(files).reference())
}

fn artifacts_of(db: &IsographDb<TestProfile>) -> Vec<(ArtifactPath, String)> {
    TypeScriptHostLanguage::generate_artifacts(db, CLIENT)
        .expect("the test's project prints")
        .into_iter()
        .cloned()
        .collect()
}

fn error_message(db: &IsographDb<TestProfile>) -> String {
    TypeScriptHostLanguage::generate_artifacts(db, CLIENT)
        .expect_err("the test's project does not print")
        .message
        .to_string()
}

fn text_at<'a>(artifacts: &'a [(ArtifactPath, String)], path: &str) -> &'a str {
    artifacts
        .iter()
        .find(|(artifact_path, _)| artifact_path.as_str() == path)
        .map(|(_, text)| text.as_str())
        .expect("the test generated this artifact")
}

fn in_loadable(text: &str, file: &str) -> String {
    let hash = format!("{:x}", Sha256::digest(text));
    format!("loadables/{}/{file}", &hash[..16])
}

fn plan_of_loadable<'a>(artifacts: &'a [(ArtifactPath, String)], text: &str) -> &'a str {
    text_at(artifacts, in_loadable(text, "loadable.ts").as_str())
}

fn without_whitespace(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn position(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("the text contains {needle:?}:\n{text}"))
}

#[test]
fn tsconfig_json_accepts_the_imports_of_source_files() {
    let artifacts = generated(&[]);
    assert_eq!(
        text_at(artifacts.as_slice(), "tsconfig.json"),
        "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true,\n        \"allowImportingTsExtensions\": true,\n        \"noEmit\": true\n    }\n}\n"
    );
}

#[test]
fn an_empty_project_prints_iso_ts_without_imports_or_overloads() {
    let artifacts = generated(&[]);
    assert!(
        artifacts
            .iter()
            .all(|(path, _)| !path.as_str().contains('/')),
        "an empty project has no file in a field's folder"
    );
    let iso = text_at(artifacts.as_slice(), "iso.ts");
    assert!(!iso.contains("import"), "{iso}");
    assert!(!iso.contains("iso<T>"), "{iso}");
    assert!(
        iso.contains("export function iso(_literal: string): never"),
        "{iso}"
    );
}

#[test]
fn each_folder_has_only_fixed_names_or_only_the_keys_of_a_map() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Every_type(String)`);
            iso(`struct Loadables(String)`);
            export const fields = iso(`field Every_type.fields`)(read);
            export const all = iso(`field Loadables.all(count: Number)`)(read);
            export const first = iso(`field Option<Loadables>.first`)(read);
            export const foo = iso(`field<T> T.foo`)(read);
            iso(`fn() => foo`);
        ",
    )]);
    let mut paths = artifacts
        .iter()
        .map(|(path, _)| path.as_str())
        .collect::<Vec<_>>();
    paths.sort_unstable();
    assert_eq!(
        paths,
        [
            "entities/Every_type/fields/fields/output_type.ts",
            "entities/Every_type/fields/fields/param_type.ts",
            "entities/Loadables/fields/all/output_type.ts",
            "entities/Loadables/fields/all/param_type.ts",
            "entities/Loadables/fields/all/parameters_type.ts",
            "entities/Option/fields/first$Loadables/output_type.ts",
            "entities/Option/fields/first$Loadables/param_type.ts",
            "every_type/fields/foo/output_type.ts",
            "every_type/fields/foo/param_type.ts",
            "iso.ts",
            in_loadable("fn() => foo", "loadable.ts").as_str(),
            "tsconfig.json",
            "types.ts",
        ]
    );
}

#[test]
fn shared_types_name_the_entity_inside_generic_and_reader_wrappers() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Book__Record { pages: Number }`);
            export const a = iso(`field String.a to Option<Book__Record> @disposable`)(get);
            export const b = iso(`field String.b to Option<Book__Record> @disposable`)(get);
            export const value = iso(`field Option<Book__Record>.value to Book__Record`)(read);
            export const title = iso(`field Book__Record.title to String`)(read);
            export const page = iso(`field String.page => { a { value { title } }, b { value { title } } }`)(render);
        ",
    )]);
    for path in ["iso.ts", "entities/String/fields/page/param_type.ts"] {
        let text = text_at(artifacts.as_slice(), path);
        assert!(
            text.contains("type Type0__Book__Record ="),
            "{path}\n{text}"
        );
        assert_eq!(
            text.matches("Type0__Book__Record").count(),
            3,
            "{path}\n{text}"
        );
    }
}

#[test]
fn an_extracted_child_still_identifies_the_entity_of_its_parent() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Book(String)`);
            export const a = iso(`field String.a to Option<Book> @disposable`)(get);
            export const b = iso(`field String.b to Option<Book> @disposable`)(get);
            export const c = iso(`field String.c to Option<Book>`)(get);
        ",
    )]);
    let iso = text_at(artifacts.as_slice(), "iso.ts");
    assert!(
        iso.contains("type Type1__Book = ItemCleanupPair<Type0__Book>;"),
        "{iso}"
    );
}

#[test]
fn the_types_of_root_and_unit_are_null() {
    for entity in ["Root", "Unit"] {
        let field = format!(
            "export const a = iso(`field {entity}.a(other: Option<{entity}>)`)(() => null);"
        );
        let artifacts = generated(&[(HOME_PAGE, field.as_str())]);
        let folder = format!("entities/{entity}/fields/a");
        let param = text_at(
            artifacts.as_slice(),
            format!("{folder}/param_type.ts").as_str(),
        );
        assert!(param.contains("readonly self: null;"), "{param}");
        let parameters = text_at(
            artifacts.as_slice(),
            format!("{folder}/parameters_type.ts").as_str(),
        );
        assert!(parameters.contains("other: Option<null>"), "{parameters}");
        let types = text_at(artifacts.as_slice(), "types.ts");
        assert!(!types.contains(entity), "{types}");
    }
}

#[test]
fn a_longer_literal_text_is_tried_before_its_prefix() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const UserProfile = iso(`entity UserProfile`)<null>();
            export const bestFriend = iso(`field User.bestFriend`)(() => null);
            export const bestFriendId = iso(`field User.bestFriendId`)(() => null);
        ",
    )]);
    let iso = text_at(artifacts.as_slice(), "iso.ts");
    assert!(position(iso, "'field User.bestFriendId'") < position(iso, "'field User.bestFriend'"));
    assert!(position(iso, "'entity UserProfile'") < position(iso, "'entity User'"));
}

#[test]
fn a_source_file_is_imported_relative_to_each_artifact() {
    let artifacts = generated(&[(
        "src/pages/Home.tsx",
        "
            export const Pet = iso(`entity Pet`)<null>();
            export const owner = iso(`field Pet.owner to Pet`)(() => null);
        ",
    )]);
    for (path, specifier) in [
        (
            "entities/Pet/fields/owner/output_type.ts",
            "from '../../../../../pages/Home.tsx'",
        ),
        (
            "entities/Pet/fields/owner/param_type.ts",
            "from '../../../../types'",
        ),
        ("types.ts", "from '../pages/Home.tsx'"),
    ] {
        let text = text_at(artifacts.as_slice(), path);
        assert!(text.contains(specifier), "{path}\n{text}");
    }
}

#[test]
fn two_source_files_that_differ_only_in_the_extension_are_imported_separately() {
    let artifacts = generated(&[
        ("src/a.ts", "export const A = iso(`entity A`)<null>();"),
        ("src/a.tsx", "export const B = iso(`entity B`)<null>();"),
    ]);
    let types = text_at(artifacts.as_slice(), "types.ts");
    assert!(
        types.contains("{ A as A__entity } from '../a.ts'"),
        "{types}"
    );
    assert!(
        types.contains("{ B as B__entity } from '../a.tsx'"),
        "{types}"
    );
}

#[test]
fn a_loadable_returns_what_a_selection_of_its_field_without_a_selection_set_reads() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            iso(`fn() => user`);
        ",
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable("fn() => user", "loadable.ts").as_str(),
    );
    assert!(
        loadable.contains(
            "import type { Root__user__read } from '../../entities/Root/fields/user/output_type';"
        ),
        "{loadable}"
    );
    assert!(
        without_whitespace(loadable)
            .contains("asItemCleanupPair<ReturnType<typeofRoot__user__read<User>>>;"),
        "{loadable}"
    );
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => user");
    assert!(plan.contains("nested: wholeRecord"), "{plan}");

    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let page = text_at(
        artifacts.as_slice(),
        in_loadable("fn() => Page", "loadable.ts").as_str(),
    );
    assert!(
        without_whitespace(page).contains("asItemCleanupPair<Root__Page__output_type>;"),
        "{page}"
    );
}

#[test]
fn a_selection_without_a_selection_set_reads_the_record_that_its_field_points_to() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Term { start: Number }`);
            iso(`struct Connection<T> { nodes: Array<T> }`);
            export const number = iso(`field Term.number to Number`)(f);
            export const root = iso(`field Term.root to Root`)(f);
            export const usePagination = iso(`field<T> Connection<T>.usePagination to T`)(f);
            export const convert = iso(`field<T> Connection<T>.convert<U>(to: U) to Connection<U>`)(f);
            export const Card = iso(`field Term.Card => { number, root }`)(f);
            export const Page = iso(`field Connection<Term>.Page(id: String) => { usePagination, convert<String>(id) }`)(f);
            export const List = iso(`field<Node> Connection<Node>.List => { usePagination }`)(f);
        ",
    )]);
    for (path, selected) in [
        (
            "entities/Term/fields/Card/param_type.ts",
            "number: ReturnType<typeof Term__number__read<number>>;",
        ),
        (
            "entities/Term/fields/Card/param_type.ts",
            "root: ReturnType<typeof Term__root__read<null>>;",
        ),
        (
            "entities/Connection/fields/Page$Term/param_type.ts",
            "usePagination: ReturnType<typeof Connection__usePagination__read<Term, Term>>;",
        ),
        (
            "entities/Connection/fields/Page$Term/param_type.ts",
            "convert: ReturnType<typeof Connection__convert__read<Term, string, Connection<string>>>;",
        ),
        (
            "entities/Connection/fields/List/param_type.ts",
            "usePagination: ReturnType<typeof Connection__usePagination__read<Node, Node>>;",
        ),
    ] {
        let param = text_at(artifacts.as_slice(), path);
        assert!(
            without_whitespace(param).contains(without_whitespace(selected).as_str()),
            "{selected}\n{param}"
        );
    }
}

#[test]
fn each_text_of_a_loadable_has_an_overload_after_those_of_declarations() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const user = iso(`field Root.user`)(() => null);
            iso(`fn() => user`);
            iso(`fn() =>  user`);
        ",
    )]);
    let iso = text_at(artifacts.as_slice(), "iso.ts");
    let field = position(iso, "'field Root.user'");
    let two_spaces = position(iso, "MatchesExactString<`fn() =>  user`, T>");
    let one_space = position(iso, "MatchesExactString<`fn() => user`, T>");
    assert!(field < two_spaces, "{iso}");
    assert!(two_spaces < one_space, "{iso}");
}

#[test]
fn target_and_disposability_decide_what_the_overload_of_a_field_returns() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    for return_type in [
        "): IdentityWithInput<Root__a__param>;",
        "): DisposableIdentityWithInput<Root__b__param>;",
        "=> ConstructedField<never extends T ? ReadonlyArray<User> : never>",
        "=> ItemCleanupPair<ConstructedField<never extends T ? User : never>>",
    ] {
        assert!(
            iso.contains(without_whitespace(return_type).as_str()),
            "{return_type}\n{iso}"
        );
    }
}

#[test]
fn a_cell_at_the_outside_of_a_target_is_in_the_constructed_field() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Pet = iso(`entity Pet`)<null>();
            export const Kennel = iso(`entity Kennel`)<null>();
            export const name = iso(`field Pet.name`)(() => null);
            export const favoritePet = iso(`field Root.favoritePet to Cell<Pet>`)(() => null);
            export const weight = iso(`field Kennel.weight to Option<Cell<Number>>`)(() => null);
            export const HomePage = iso(`field Root.HomePage => Cell* { favoritePet { name } }`)(() => null);
            export const page = iso(`fn() => HomePage`);
        ",
    )]);
    let loadable = in_loadable("fn() => HomePage", "loadable.ts");
    for (file, text) in [
        (
            "iso.ts",
            "=> ConstructedField<never extends T ? ReadonlyCell<Pet> : never>",
        ),
        (
            "iso.ts",
            "=> ConstructedField<Option<ReadonlyCell<number>>>",
        ),
        (
            loadable.as_str(),
            "field: constructOnCellValue, selfKey: null",
        ),
        (
            "entities/Root/fields/favoritePet/output_type.ts",
            "readerSelectionSet<unknown, TRead>",
        ),
    ] {
        let found = text_at(artifacts.as_slice(), file);
        assert!(
            without_whitespace(found).contains(without_whitespace(text).as_str()),
            "{text}\n{found}"
        );
    }
}

#[test]
fn the_braces_after_a_type_with_lists_and_cells_are_on_the_value_inside_them() {
    for (target, selection, type_, steps) in [
        (
            "Array<Pet>",
            "value { name }",
            "Root__value__read<ReadonlyArray<{ readonly name: string; }>>",
            ["Items"].as_slice(),
        ),
        (
            "Cell<Array<Pet>>",
            "value { name }",
            "readonly value: ReadonlyArray<{ readonly name: string; }>;",
            ["CellValue", "Items"].as_slice(),
        ),
        (
            "Array<Cell<Pet>>",
            "value { name }",
            "readonly value: ReadonlyArray<{ readonly name: string; }>;",
            ["Items", "CellValue"].as_slice(),
        ),
        (
            "Array<Array<Pet>>",
            "value { name }",
            "Root__value__read<ReadonlyArray<ReadonlyArray<{ readonly name: string; }>>>",
            ["Items", "Items"].as_slice(),
        ),
        (
            "Result<Array<Pet>>",
            "value { when Ok { name } }",
            "readonly Ok: | ReadonlyArray<{ readonly name: string; }> | null;",
            ["Items"].as_slice(),
        ),
        (
            "Box<Cell<Pet>>",
            "value { content { name } }",
            "readonly content: { readonly name: string; };",
            ["CellValue"].as_slice(),
        ),
        (
            "Option<Cell<Pet>>",
            "value { when Some { name } }",
            "readonly Some: { readonly name: string; } | null;",
            ["CellValue"].as_slice(),
        ),
    ] {
        let source = format!(
            "
            iso(`struct Pet {{ name: String }}`);
            iso(`struct Box<T> {{ content: T }}`);
            export const value = iso(`field Root.value to {target}`)(get);
            export const page = iso(`field Root.page => Cell* {{ {selection} }}`)(read);
            iso(`fn() => page`);
            "
        );
        let artifacts = generated(&[(HOME_PAGE, source.as_str())]);
        let params = param_type(artifacts.as_slice(), "page");
        assert!(
            params.contains(without_whitespace(type_).as_str()),
            "{target}\n{params}"
        );
        let plan = plan_of_loadable(artifacts.as_slice(), "fn() => page");
        let in_plan = plan.split("field: constructOn").skip(1);
        let in_plan = in_plan.filter_map(|step| step.split_once(','));
        assert_eq!(
            in_plan.map(|(step, _)| step).collect::<Vec<_>>(),
            steps,
            "{target}\n{plan}"
        );
    }
}

#[test]
fn the_braces_after_a_member_with_a_cell_are_on_the_value_in_the_cell() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Pet { name: String }`);
            iso(`struct Kennel { favorite: Cell<Pet> }`);
            export const kennel = iso(`field Root.kennel to Kennel`)(() => null);
            export const HomePage = iso(`
                field Root.HomePage => Cell* { kennel { favorite { name } } }
            `)(() => null);
            export const page = iso(`fn() => HomePage`);
        ",
    )]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => HomePage");
    assert!(plan.contains("field: constructOnCellValue"), "{plan}");
    let param_type = param_type(artifacts.as_slice(), "HomePage");
    assert!(
        param_type.contains("readonlyfavorite:{readonlyname:string;};"),
        "{param_type}"
    );
}

#[test]
fn the_overload_of_a_field_with_an_opaque_type_takes_any_type_at_its_place() {
    let artifacts = generated(&[(HOME_PAGE, OPAQUE_TYPES)]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    for overload in [
        "<F extends (input: Root__one__param) => unknown>(
            field: & F & (F extends ((input: Root__one__param) => ConstructedField<Option<any>>)
                ? unknown
                : (input: Root__one__param) => ConstructedField<Option<unknown>>),
        ) => F;",
        "<F extends <T>(input: Edge__two__param<T>) => ItemCleanupPair<unknown>>(
            field: & F & (F extends (<T>(
                input: Edge__two__param<T>,
            ) => ItemCleanupPair<ConstructedField<Both<Edge<any>, T, any>>>)
                ? unknown
                : <T>(
                    input: Edge__two__param<T>,
                ) => ItemCleanupPair<ConstructedField<Both<Edge<unknown>, T, unknown>>>),
        ) => F;",
    ] {
        assert!(
            iso.contains(without_whitespace(overload).as_str()),
            "{overload}\n{iso}"
        );
    }
}

#[test]
fn each_opaque_type_inside_another_type_has_an_alias() {
    let artifacts = generated(&[(HOME_PAGE, OPAQUE_TYPES)]);
    for (path, text) in [
        (
            "entities/Root/fields/one/output_type.ts",
            "export type Root__one__opaque =
                Parameters<Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]>[0]
                extends Option<infer TOpaque> ? TOpaque : never;",
        ),
        (
            "entities/Edge/fields/two/output_type.ts",
            "export type Edge__two__opaque<T> =
                Parameters<Parameters<
                    ReturnType<typeof typed<T>>[0]['mergedSelectionSet']
                >[0]>[0]
                extends Both<Edge<infer TOpaque>, T, infer _TOpaque1> ? TOpaque : never;
            export type Edge__two__opaque_1<T> =
                Parameters<Parameters<
                    ReturnType<typeof typed<T>>[0]['mergedSelectionSet']
                >[0]>[0]
                extends Both<Edge<infer _TOpaque>, T, infer TOpaque1> ? TOpaque1 : never;",
        ),
        (
            "entities/Root/fields/page/param_type.ts",
            "readonly one: ReturnType<typeof Root__one__read<Option<Root__one__opaque>>>;",
        ),
        (
            "entities/Root/fields/page/param_type.ts",
            "readonly two: ReturnType<
                typeof Edge__two__read<
                    Root__edge__opaque,
                    Both<Edge<Edge__two__opaque<Root__edge__opaque>>, Root__edge__opaque, Edge__two__opaque_1<Root__edge__opaque>>
                >
            >;",
        ),
    ] {
        let found = without_whitespace(text_at(artifacts.as_slice(), path));
        assert!(
            found.contains(without_whitespace(text).as_str()),
            "{text}\n{found}"
        );
    }
}

#[test]
fn a_field_of_a_plugin_can_have_an_opaque_type_inside_its_target() {
    let db = project_with_plugin(
        r#"{ "Root.silly": ["silly", ""], "target Root.silly": ["Option", ""] }"#,
        "export const Page = iso(`field Root.Page => { silly }`)(() => null);",
    );
    let artifacts = artifacts_of(db.reference());
    position(
        text_at(
            artifacts.as_slice(),
            "entities/Root/fields/Page/param_type.ts",
        ),
        "typeof Root__silly__read<Option<Root__silly__opaque>>",
    );
}

#[test]
fn target_and_disposability_decide_the_step_kind() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    for step in [
        "kind:'ConstructOpaqueField',field:Root__a__resolver,",
        "kind:'ConstructDisposableOpaqueField',field:Root__b__resolver,",
        "kind:'ConstructField',field:Root__c__resolver,",
        "kind:'ConstructDisposableField',field:Root__d__resolver,",
    ] {
        assert!(plan.contains(step), "{step}\n{plan}");
    }
}

#[test]
fn the_output_type_of_a_disposable_field_is_the_first_element_of_what_its_function_returns() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    for (path, returned) in [
        (
            "entities/Root/fields/a/output_type.ts",
            "ReturnType<typeof resolver>;",
        ),
        (
            "entities/Root/fields/b/output_type.ts",
            "ReturnType<typeof resolver>[0];",
        ),
        (
            "entities/Root/fields/c/output_type.ts",
            "ReturnType<typeof resolver>,",
        ),
        (
            "entities/Root/fields/d/output_type.ts",
            "ReturnType<typeof resolver>[0],",
        ),
    ] {
        let output_type = text_at(artifacts.as_slice(), path);
        assert!(output_type.contains(returned), "{path}\n{output_type}");
    }
}

#[test]
fn data_is_null_without_a_selection_set_and_an_empty_record_with_an_empty_selection_set() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            export const b = iso(`field Root.b => {}`)(() => null);
        ",
    )]);
    assert!(
        text_at(artifacts.as_slice(), "entities/Root/fields/a/param_type.ts")
            .contains("readonly data: null;")
    );
    assert!(
        text_at(artifacts.as_slice(), "entities/Root/fields/b/param_type.ts")
            .contains("readonly data: Record<PropertyKey, never>;")
    );
}

#[test]
fn an_entity_that_no_to_clause_names_is_not_imported_in_iso_ts() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let iso = text_at(artifacts.as_slice(), "iso.ts");
    assert!(
        iso.contains("import type { User } from './types';"),
        "{iso}"
    );
}

#[test]
fn a_step_of_a_field_with_to_says_how_the_field_is_selected() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Page");
    assert!(plan.contains("nested: wholeRecord"), "{plan}");

    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            export const Page = iso(`field Root.Page => { user, name: user { name } }`)(() => null);
            export const Nested = iso(`field Root.Nested => { user { name } }`)(() => null);
            iso(`fn() => Page`);
            iso(`fn() => Nested`);
        ",
    )]);
    for (loadable, selection_sets) in [
        ("fn() => Page", "readRecord,readFields([{alias:'name'"),
        ("fn() => Nested", "readFields([{alias:'name'"),
    ] {
        let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), loadable));
        position(plan.as_str(), "nested:getRecordPlan1,");
        let name = "{kind:'ConstructOpaqueField',field:User__name__resolver,selfKey:null,args:[],data:null,}";
        let user = format!("(recordPlan1??={{steps:[{name},],selectionSets:[{selection_sets}");
        position(plan.as_str(), user.as_str());
    }
}

#[test]
fn the_step_of_a_loadable_in_a_field_holds_the_plan_of_the_field_under_it() {
    let literal = "fn(pageSize: Number) => Page(pageSize)";
    let page = format!(
        "
        export const termsAfter = iso(`field Root.termsAfter(after: Number, count: Number)`)(get);
        export const Page = iso(`
            field Root.Page(pageSize: Number) => {{
                firstPage: fn(after: Number) => termsAfter(after, pageSize)
            }}
        `)(read);
        iso(`{literal}`);
    "
    );
    let artifacts = generated(&[(HOME_PAGE, page.as_str())]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), literal));
    for expected in [
        "{kind:'Loadable',plan:getRecordPlan1,capturedVariables:[0asVariableIndex,],capturedValues:[],}",
        "(recordPlan1??={steps:[{kind:'ConstructOpaqueField',field:Root__termsAfter__resolver,",
        "args:[{name:'after'asArgumentName,value:{kind:'Variable',index:1asVariableIndex,},},{name:'count'asArgumentName,value:{kind:'Variable',index:0asVariableIndex,},},]",
    ] {
        position(plan.as_str(), expected);
    }
}

#[test]
fn the_step_of_a_fn_lists_the_positions_of_what_it_captures() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const id = iso(`field Root.id`)(get);
            export const name = iso(`field Root.name`)(get);
            export const Page = iso(`field Root.Page => { id, name, load: fn() => name }`)(read);
            iso(`fn() => Page`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(plan.contains("capturedValues:[1asValueIndex,],"), "{plan}");
}

#[test]
fn a_fn_captures_the_variables_inside_a_record_a_wrapper_and_a_variant() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Range { from: Number, until: Number }`);
            iso(`struct Id(Number)`);
            iso(`enum Size { Compact, Custom(Number) }`);
            export const f = iso(`field Root.f(range: Range, id: Id, size: Size)`)(get);
            export const Page = iso(`
                field Root.Page(x: Number, y: Number, z: Number) => {
                    load: fn(u: Number) => f(Range { from: x, until: u }, Id(y), Size.Custom(z))
                }
            `)(read);
            iso(`fn(x: Number, y: Number, z: Number) => Page(x, y, z)`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(
        artifacts.as_slice(),
        "fn(x: Number, y: Number, z: Number) => Page(x, y, z)",
    ));
    assert!(
        plan.contains("capturedVariables:[0asVariableIndex,1asVariableIndex,2asVariableIndex,],"),
        "{plan}"
    );
    assert!(
        plan.contains(
            "args:[\
             {name:'range'asArgumentName,value:{kind:'Object',value:[\
             {name:'from'asArgumentName,value:{kind:'Variable',index:0asVariableIndex,},},\
             {name:'until'asArgumentName,value:{kind:'Variable',index:3asVariableIndex,},},\
             ],},},\
             {name:'id'asArgumentName,value:{kind:'Variable',index:1asVariableIndex,},},\
             {name:'size'asArgumentName,value:{kind:'Object',value:[\
             {name:'kind'asArgumentName,value:{kind:'Literal',value:'Size.Custom',},},\
             {name:'value'asArgumentName,value:{kind:'Variable',index:2asVariableIndex,},},\
             ],},},\
             ],"
        ),
        "{plan}"
    );
}

#[test]
fn nested_fns_with_equal_selections_have_different_plans_if_they_capture_different_values() {
    let page = "
        export const a = iso(`field Root.a to User`)(get);
        export const b = iso(`field Root.b to User`)(get);
        export const Page = iso(`
            field Root.Page => {
                a { load: fn() => { x: friend { name }, y: friend {} }, friend { name } },
                b { load: fn() => { x: friend { name }, y: friend {} }, friend {} }
            }
        `)(read);
        iso(`fn() => Page`);
    ";
    let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page].concat().as_str())]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Page");
    assert_eq!(
        plan.matches("selectionSets: [").count(),
        7,
        "`Page`, `a`, `b`, both selections of `friend` and each nested `fn` have a plan"
    );
}

#[test]
fn a_rename_of_a_type_parameter_does_not_change_a_plan() {
    let plans = |wrapper: &str| {
        let open = "
            export const open = iso(`field Root.open(box: Box<Number>)`)(get);
            iso(`fn() => open(Box(1))`);
        ";
        generated(&[(HOME_PAGE, [wrapper, open].concat().as_str())])
            .into_iter()
            .filter(|(path, _)| path.as_str().starts_with("loadables/"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        plans("iso(`struct Box<T>(T)`);"),
        plans("iso(`struct Box<U>(U)`);")
    );
}

#[test]
fn the_order_of_declarations_and_selections_does_not_change_what_a_fn_captures() {
    let declarations = [
        "export const name = iso(`field Root.name`)(get);",
        "export const A = iso(`field Root.A => { name, f: fn() => { B, name } }`)(read);",
        "export const B = iso(`field Root.B => { name, g: fn() => { A, name } }`)(read);",
        "export const Page = iso(`field Root.Page => { A, B }`)(read);",
        "iso(`fn() => Page`);",
    ];
    let reordered = [
        "iso(`fn() => Page`);",
        "export const Page = iso(`field Root.Page => { B, A }`)(read);",
        "export const B = iso(`field Root.B => { g: fn() => { name, A }, name }`)(read);",
        "export const A = iso(`field Root.A => { f: fn() => { name, B }, name }`)(read);",
        "export const name = iso(`field Root.name`)(get);",
    ];
    let plans = |declarations: &[&str]| {
        generated(&[(HOME_PAGE, declarations.concat().as_str())])
            .into_iter()
            .filter(|(path, _)| path.as_str().starts_with("loadables/"))
            .collect::<Vec<_>>()
    };
    assert_eq!(plans(declarations.as_slice()), plans(reordered.as_slice()));
}

#[test]
fn an_edit_of_the_target_of_a_field_gives_the_files_of_a_new_compilation() {
    const NAME: &str = "src/name.ts";
    const OPAQUE: &str = "export const name = iso(`field User.name`)(get);";
    const TO: &str = "export const name = iso(`field User.name to String`)(get);";
    let page = |name: &str| {
        format!(
            "export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(get);
            export const Card = iso(`field User.Card => {{ name }}`)(read);
            export const Page = iso(`field Root.Page => {{
                user {{ {name}, Card, load: fn() => {name} }}
            }}`)(read);
            iso(`fn() => Page`);"
        )
    };
    let artifacts = |db: &IsographDb<TestProfile>| {
        TypeScriptHostLanguage::generate_artifacts(db, CLIENT)
            .map(|artifacts| artifacts.into_iter().cloned().collect::<Vec<_>>())
            .map_err(|error| error.message.to_string())
    };
    for (selection, before, after) in [
        ("name", OPAQUE, TO),
        ("name", TO, OPAQUE),
        ("name {}", TO, OPAQUE),
        ("name", OPAQUE, ""),
        ("name", TO, ""),
    ] {
        let page = page(selection);
        let mut db = project(&[(HOME_PAGE, page.as_str()), (NAME, before)]);
        artifacts_of(db.reference());
        write_source(&mut db, NAME, after);
        assert_eq!(
            artifacts(db.reference()),
            artifacts(project(&[(HOME_PAGE, page.as_str()), (NAME, after)]).reference()),
            "{selection}: {before} -> {after}"
        );
    }
}

#[test]
fn a_unit_variant_dispatches_by_qualified_tag_and_has_a_nullable_empty_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`enum Mode { Off }`);
        export const mode = iso(`field Root.mode to Mode`)(get);
        export const page = iso(`field Root.page => { mode { hidden: when Off {} } }`)(read);
        iso(`fn() => page`);
    ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => page"));
    assert!(
        plan.contains("import{execute,readFields,selectVariant}from'@isograph/runtime'"),
        "{plan}"
    );
    assert!(plan.contains("field:selectVariant('Mode.Off')"), "{plan}");
    assert!(plan.contains("readFields([])"), "{plan}");
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyhidden:Record<PropertyKey,never>|null"),
        "{params}"
    );
}

#[test]
fn braces_inside_removed_layers_are_the_value_of_the_field() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Pet { name: String }`);
        export const pet = iso(`field Root.pet(id: String) to Cell<Async<Result<Option<Pet>>>>`)(get);
        export const page = iso(`field Root.page(id: String) => Cell* Async* Result* Option* { pet(id) { name } }`)(read);
        iso(`fn(id: String) => page(id)`);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "page");
    assert!(
        type_.contains(
            "readonlydata:ReadonlyCell<Async<Result<Option<{readonlypet:{readonlyname:string;};}>>>>;"
        ),
        "{type_}"
    );
    let plan = without_whitespace(plan_of_loadable(
        artifacts.as_slice(),
        "fn(id: String) => page(id)",
    ));
    assert!(
        plan.contains(
            "selections:[{alias:'pet'asSelectionName,\
                layers:{kind:'Removed',unwrapped:0,index:0,\
                    payload:{kind:'Removed',unwrapped:0,index:1,\
                        payload:{kind:'Removed',unwrapped:0,index:2,\
                            payload:{kind:'Removed',unwrapped:0,index:3,payload:null,},},},},},]"
        ),
        "{plan}"
    );
    assert!(
        plan.contains(
            "field:selectVariant('Async.Pending'),selfKey:null,args:[],data:null,nested:wholeRecord"
        ),
        "{plan}"
    );
}

#[test]
fn the_body_of_a_when_has_no_layer_that_an_unwrap_removes() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Chart { weight: Number }`);
        export const chart = iso(`field Root.chart to Cell<Async<Result<Chart>>>`)(get);
        export const page = iso(`field Root.page => Cell* Result* { chart { when Ready { weight } } }`)(read);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "page");
    assert!(
        type_.contains(
            "readonlydata:ReadonlyCell<Result<{readonlychart:{readonlyReady:{readonlyweight:number;}|null;};}>>;"
        ),
        "{type_}"
    );
}

#[test]
fn an_unwrap_reaches_the_fields_inside_a_list() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Pet { weight: Async<Number> }`);
        iso(`struct Home { pets: Array<Pet> }`);
        export const home = iso(`field Root.home to Async<Home>`)(get);
        export const page = iso(`field Root.page => Async* { home { pets { weight, later: Async* { weight } } } }`)(read);
        iso(`fn() => page`);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "page");
    assert!(
        type_.contains(
            "readonlydata:Async<{readonlyhome:{readonlypets:ReadonlyArray<{\
                readonlylater:Async<{readonlyweight:number;}>;\
                readonlyweight:number;}>;};}>;"
        ),
        "{type_}"
    );
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => page"));
    assert!(
        plan.contains(
            "{alias:'pets'asSelectionName,layers:{kind:'List',payload:{kind:'Object',selections:["
        ),
        "{plan}"
    );
}

#[test]
fn a_layer_around_a_selection_set_is_removed_by_the_unwrap_further_out() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Chart { weight: Number }`);
        export const chart = iso(`field Root.chart to Async<Result<Chart>>`)(get);
        export const page = iso(`field Root.page => Result* { chart { later: Option* { when Ready { weight } } } }`)(read);
        iso(`fn() => page`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => page"));
    assert!(
        plan.contains(
            "kind:'Unwrapped',unwraps:[enumFunctions('Option.Some'),],payload:{kind:'Object',\
                selections:[{alias:'Ready'asSelectionName,\
                    layers:{kind:'Removed',unwrapped:0,index:0,payload:null,},},],},"
        ),
        "{plan}"
    );
}

#[test]
fn a_field_in_braces_on_a_layer_that_stays_is_on_the_type_of_the_value() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Chart { weight: Number }`);
        export const chart = iso(`field Root.chart to Cell<Async<Result<Chart>>>`)(get);
        export const unwrap = iso(`field<T> Async<T>.unwrap to T`)(get);
        export const look = iso(`field<T> T.look to T`)(get);
        export const page = iso(`field Root.page => Cell* Result* { chart {
          whole: unwrap
          unwrap { weight }
          look
          ready: look { when Ready { weight } }
        } }`)(read);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "page");
    assert!(
        type_.contains(
            "readonlydata:ReadonlyCell<Result<{readonlychart:{\
                readonlylook:Async<Chart>;\
                readonlyready:{readonlyReady:{readonlyweight:number;}|null;};\
                readonlyunwrap:{readonlyweight:number;};\
                readonlywhole:Chart;};}>>;"
        ),
        "{type_}"
    );
}

#[test]
fn a_cell_of_a_member_or_of_a_type_argument_is_removed_from_a_selection_without_braces() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Chart { weight: Number }`);
        iso(`struct Row { celled: Cell<Chart> }`);
        iso(`struct Box<T> { item: T }`);
        export const first = iso(`field<T> Box<T>.first to T`)(get);
        export const row = iso(`field Root.row to Row`)(get);
        export const box = iso(`field Root.box to Box<Cell<Chart>>`)(get);
        export const page = iso(`field Root.page => Cell* { row { celled }, box { first } }`)(read);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "page");
    assert!(
        type_.contains(
            "readonlydata:ReadonlyCell<{readonlybox:{readonlyfirst:Chart;};\
                readonlyrow:{readonlycelled:Chart;};}>;"
        ),
        "{type_}"
    );
}

#[test]
fn a_selection_set_in_the_braces_on_a_cell_removes_its_layers() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Chart { weight: Number }`);
        export const chart = iso(`field Root.chart to Cell<Chart>`)(get);
        export const outcome = iso(`field<T> T.outcome to Result<Number>`)(get);
        export const page = iso(`field Root.page => Option* { chart { later: Result* { outcome } } }`)(read);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "page");
    assert!(
        type_.contains(
            "readonlydata:Option<{readonlychart:\
                {readonlylater:Result<{readonlyoutcome:number;}>;};}>;"
        ),
        "{type_}"
    );
}

#[test]
fn a_cell_in_a_type_argument_is_in_the_type_of_a_selection_without_braces() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`struct Chart { weight: Number }`);
        iso(`struct Box<T> { item: T }`);
        export const first = iso(`field<T> Box<T>.first to T`)(get);
        export const box = iso(`field Root.box to Box<Cell<Chart>>`)(get);
        export const page = iso(`field Root.page => { box { first } }`)(read);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("Box__first__read<ReadonlyCell<Chart>,ReadonlyCell<Chart>>"),
        "{params}"
    );
}

#[test]
fn a_match_reads_the_fields_of_an_arm_without_a_payload() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        export const EmptyState = iso(`field Unit.EmptyState`)(read);
        export const choice = iso(`field Root.choice to Option<String>`)(get);
        export const page = iso(`field Root.page => {
          match choice { None => { EmptyState }, Some => {} }
        }`)(read);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains(
            "readonlykind:'Option.None';\
             readonlyvalue:{readonlyEmptyState:Unit__EmptyState__output_type;};"
        ),
        "{params}"
    );
}

#[test]
fn an_aliased_variant_has_a_required_nullable_payload_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`enum Mode { On(String) }`);
        export const label = iso(`field String.label`)(read);
        export const page = iso(`field Mode.page => { active: when On { label } }`)(read);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Mode/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyactive:{readonlylabel:String__label__output_type;}|null;"),
        "{params}"
    );
}

#[test]
fn records_of_two_entities_with_the_same_selections_have_one_plan_in_the_file() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const title = iso(`field Root.title to String`)(get);
            export const size = iso(`field Root.size to Number`)(get);
            export const label = iso(`field<T> T.label`)(read);
            iso(`fn() => { title { label }, size { label } }`);
        ",
    )]);
    let plan = plan_of_loadable(
        artifacts.as_slice(),
        "fn() => { title { label }, size { label } }",
    );
    assert_eq!(plan.matches("nested: getRecordPlan1,").count(), 2, "{plan}");
    assert_eq!(plan.matches("selectionSets: [").count(), 2, "{plan}");
}

#[test]
fn the_plan_of_a_field_that_selects_itself_points_to_itself() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            export const bestFriend = iso(`field User.bestFriend to User`)(() => null);
            export const Card = iso(`field User.Card => { bestFriend { Card } }`)(() => null);
            export const Page = iso(`field Root.Page => { user { Card } }`)(() => null);
            iso(`fn() => Page`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    let (page, card) = plan
        .split_once("constgetRecordPlan1=():NestedPlan=>(recordPlan1??={")
        .expect("the plan of `Card` is the second one");
    let nested = "nested:getRecordPlan1,";
    position(
        page,
        format!("field:Root__user__resolver,selfKey:null,args:[],data:null,{nested}").as_str(),
    );
    position(
        card,
        format!("field:User__bestFriend__resolver,selfKey:null,args:[],data:null,{nested}")
            .as_str(),
    );
}

#[test]
fn a_nested_fn_can_point_to_the_plan_of_the_top_level_fn() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Page = iso(`field Root.Page => { next: fn() => Page }`)(read);
            iso(`fn() => Page`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    position(
        plan.as_str(),
        "(recordPlan0??={steps:[{kind:'Loadable',plan:getRecordPlan0,",
    );
}

#[test]
fn a_field_that_selects_itself_has_a_finite_number_of_plans() {
    for (fields, literal, count) in [
        (
            "
                export const next = iso(`field<T> Box<T>.next to Box<Option<T>>`)(read);
                export const List = iso(`field<T> Box<T>.List => { next { List } }`)(read);
            ",
            "fn() => box { List }",
            2,
        ),
        (
            "export const Tree = iso(`field Node.Tree(paths: Array<Number>, path: Number) => { children { Tree(paths, path) } }`)(read);",
            "fn() => root { Tree([], 1) }",
            2,
        ),
        (
            "export const Tree = iso(`field Node.Tree(paths: Array<Number>, path: Number) => { children { Tree([path], path) } }`)(read);",
            "fn() => root { Tree([], 1) }",
            3,
        ),
        (
            "export const Results = iso(`field Root.Results(after: Number) => { nextPage: fn(next: Number) => Results(next) }`)(read);",
            "fn(after: Number) => Results(after)",
            1,
        ),
        (
            "export const Results = iso(`field Root.Results(all: Array<Number>, after: Number) => { nextPage: fn(next: Number) => Results([next], after) }`)(read);",
            "fn(after: Number) => Results([], after)",
            2,
        ),
    ] {
        let source = format!(
            "
                iso(`struct Box<T>(T)`);
                export const box = iso(`field Root.box to Box<String>`)(read);
                export const Node = iso(`entity Node`)<null>();
                export const root = iso(`field Root.root to Node`)(read);
                export const children = iso(`field Node.children to Node`)(read);
                {fields}
                iso(`{literal}`);
            "
        );
        let artifacts = generated(&[(HOME_PAGE, source.as_str())]);
        let plans = artifacts
            .iter()
            .map(|(_, text)| text.matches("selectionSets: [").count());
        assert_eq!(plans.sum::<usize>(), count, "{fields}");
    }
}

#[test]
fn a_plan_has_no_comments() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Page");
    assert!(!plan.contains("//"), "{plan}");
}

#[test]
fn specifiers_keep_byte_order_by_local_name() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const bestFriend = iso(`field Root.bestFriend`)(() => null);
            export const bestFriendId = iso(`field Root.bestFriendId`)(() => null);
            export const Page = iso(`field Root.Page => { bestFriend, bestFriendId }`)(() => null);
            iso(`fn() => Page`);
        ",
    )]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Page");
    assert!(
        position(plan, "bestFriendId as Root__bestFriendId__resolver")
            < position(plan, "bestFriend as Root__bestFriend__resolver"),
        "{plan}"
    );
}

#[test]
fn a_named_import_whose_imported_name_is_its_local_name_has_no_as() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const resolver = iso(`field Root.a`)(() => null);
        ",
    )]);
    let output_type = text_at(
        artifacts.as_slice(),
        "entities/Root/fields/a/output_type.ts",
    );
    assert!(
        output_type.contains("import type { resolver } from"),
        "{output_type}"
    );
}

#[test]
fn kind_is_the_first_property_of_a_step() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            iso(`fn() => a`);
        ",
    )]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => a");
    assert!(
        without_whitespace(plan).contains("[{kind:'ConstructOpaqueField',"),
        "{plan}"
    );
}

#[test]
fn the_members_of_an_object_type_are_in_byte_order_of_their_names() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            export const B = iso(`field Root.B`)(() => null);
            export const Page = iso(`field Root.Page => { a, B }`)(() => null);
        ",
    )]);
    let param_type = text_at(
        artifacts.as_slice(),
        "entities/Root/fields/Page/param_type.ts",
    );
    assert!(
        without_whitespace(param_type).contains(
            "readonlydata:{readonlyB:Root__B__output_type;readonlya:Root__a__output_type;};"
        ),
        "{param_type}"
    );
}

#[test]
fn a_key_has_the_description_of_the_field_the_parameter_or_the_record_key() {
    let artifacts = generated(&[(
        HOME_PAGE,
        r#"
            iso(`struct User { name: String @description("A name.") }`);
            export const user = iso(`
                field Root.user(id: Number @description("An ID.")) to User @description("A user.")
            `)(() => null);
            export const Page = iso(`field Root.Page => { friend: user(1) { name } }`)(() => null);
            iso(`fn() => { user(1) }`);
        "#,
    )]);
    let loadable = in_loadable("fn() => { user(1) }", "loadable.ts");
    for (path, comment, key) in [
        (
            "entities/Root/fields/Page/param_type.ts",
            "/** A user. */",
            "friend",
        ),
        (
            "entities/Root/fields/Page/param_type.ts",
            "/** A name. */",
            "name",
        ),
        (loadable.as_str(), "/** A user. */", "user"),
        (
            "entities/Root/fields/user/parameters_type.ts",
            "/** An ID. */",
            "id",
        ),
        ("types.ts", "/** A name. */", "name"),
    ] {
        let text = text_at(artifacts.as_slice(), path);
        let mut lines = text.lines().map(str::trim_start);
        assert!(lines.any(|line| line == comment), "{text}");
        let member = lines.next().expect("a member follows the comment");
        assert!(
            member.starts_with(format!("readonly {key}: ").as_str()),
            "{text}"
        );
    }
}

#[test]
fn a_selection_set_with_one_selection_is_an_object_type_with_one_member() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            export const Page = iso(`field Root.Page => { a }`)(() => null);
        ",
    )]);
    let param_type = text_at(
        artifacts.as_slice(),
        "entities/Root/fields/Page/param_type.ts",
    );
    assert!(
        without_whitespace(param_type).contains("readonlydata:{readonlya:Root__a__output_type;};"),
        "{param_type}"
    );
}

#[test]
fn the_input_of_a_field_without_arguments_has_an_empty_object_of_parameters() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "entities/Root/fields/a/param_type.ts");
    assert!(
        without_whitespace(param_type).contains("readonlyparameters:{};"),
        "{param_type}"
    );
}

#[test]
fn a_loadable_passes_an_empty_list_of_variables() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            iso(`fn() => a`);
        ",
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable("fn() => a", "loadable.ts").as_str(),
    );
    let loadable = without_whitespace(loadable);
    for expected in ["exportdefault(globals:{})=>execute(", "(),[],globals,null)"] {
        assert!(loadable.contains(expected), "{loadable}");
    }
}

const ARGUMENTS: &str = "
    export const User = iso(`entity User`)<null>();
    export const Int = iso(`entity Int`)<number>();
    export const ID = iso(`entity ID`)<string>();
    export const a = iso(`field Root.a(id: ID, size: Int)`)(() => null);
    export const c = iso(`field Root.c(id: Int) to User`)(() => null);
    export const plain = iso(`field Root.plain`)(() => null);
";

#[test]
fn parameters_type_ts_holds_one_member_for_each_argument_definition() {
    let artifacts = generated(&[(HOME_PAGE, ARGUMENTS)]);
    let parameters = text_at(
        artifacts.as_slice(),
        "entities/Root/fields/a/parameters_type.ts",
    );
    assert!(
        without_whitespace(parameters)
            .contains("exporttypeRoot__a__parameters={readonlyid:ID;readonlysize:Int;}"),
        "{parameters}"
    );
    assert!(
        artifacts
            .iter()
            .all(|(path, _)| path.as_str() != "entities/Root/fields/plain/parameters_type.ts")
    );
}

#[test]
fn the_input_of_a_field_with_arguments_has_their_type_as_parameters() {
    let artifacts = generated(&[(HOME_PAGE, ARGUMENTS)]);
    let param_type = text_at(artifacts.as_slice(), "entities/Root/fields/a/param_type.ts");
    assert!(
        without_whitespace(param_type).contains("readonlyparameters:Root__a__parameters;"),
        "{param_type}"
    );
}

fn plan_of_page(parameters: &str, page: &str, loadable: &str) -> String {
    let source = format!(
        "
            export const a = iso(`field Root.a({parameters})`)(() => null);
            export const Page = iso(`{page}`)(() => null);
            iso(`{loadable}`);
        "
    );
    let artifacts = generated(&[(HOME_PAGE, source.as_str())]);
    without_whitespace(plan_of_loadable(artifacts.as_slice(), loadable))
}

#[test]
fn a_step_prints_literal_list_and_variable_argument_values() {
    let plan = plan_of_page(
        "b: Boolean, f: Boolean, i: Number, l: Array<Number>, s: String",
        "field Root.Page(x: Number) => { a(true, false, 1, [x], \"text\") }",
        "fn(x: Number) => Page(x)",
    );
    for expected in [
        "args:[{name:'b'asArgumentName,value:{kind:'Literal',value:true",
        "{kind:'Literal',value:false",
        "{kind:'Literal',value:1",
        "{kind:'List',value:[{kind:'Variable',index:0",
        "{kind:'Literal',value:'text'",
    ] {
        assert!(plan.contains(expected), "{expected}\n{plan}");
    }
}

#[test]
fn a_negative_integer_argument_is_printed_with_its_sign() {
    let plan = plan_of_page(
        "value: Number",
        "field Root.Page => { a(-7) }",
        "fn() => Page",
    );
    assert!(
        plan.contains("args:[{name:'value'asArgumentName,value:{kind:'Literal',value:-7"),
        "{plan}"
    );
}

#[test]
fn two_spellings_of_one_number_are_one_argument() {
    let plan = plan_of_page(
        "value: Number",
        "field Root.Page => { a(1), other: a(1.0) }",
        "fn() => Page",
    );
    assert_eq!(plan.matches("kind:'Literal'").count(), 1, "{plan}");
}

#[test]
fn negative_zero_is_printed_as_negative_zero() {
    let plan = plan_of_page(
        "value: Number",
        "field Root.Page => { a(-0) }",
        "fn() => Page",
    );
    assert!(
        plan.contains("args:[{name:'value'asArgumentName,value:{kind:'Literal',value:-0"),
        "{plan}"
    );
}

#[test]
fn the_first_argument_of_a_loadable_has_the_globals_of_its_page() {
    let literal = "fn(own: Array<Int> @global) => { keep(own), b }";
    let artifacts = generated(&[(
        HOME_PAGE,
        format!(
            "
            export const Int = iso(`entity Int`)<number>();
            export const keep = iso(`field Root.keep(value: Array<Int>)`)(() => null);
            export const a = iso(`field Root.a(cache: Number @global)`)(() => null);
            export const b = iso(`field Root.b => {{ a }}`)(() => null);
            iso(`{literal}`);
        "
        )
        .as_str(),
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable(literal, "loadable.ts").as_str(),
    );
    let loadable = without_whitespace(loadable);
    let expected = "(globals:{readonlycache:number;readonlyown:ReadonlyArray<Int>;})=>execute(";
    assert!(loadable.contains(expected), "{loadable}");
}

#[test]
fn the_argument_for_a_global_names_a_property_of_the_globals() {
    let literal = "fn() => Page(1)";
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const term = iso(`field Root.term(cache: String @global, id: Number)`)(get);
            export const keep = iso(`field Root.keep(texts: Array<String>)`)(get);
            export const Page = iso(`
                field Root.Page(id: Number, name: String @global) => {
                    term(id)
                    keep([name])
                    load: fn(own: String @global, id: Number) => { term(id), keep([own, name]) }
                }
            `)(read);
            iso(`fn() => Page(1)`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), literal));
    let global = |name: &str| format!("{{kind:'Global',name:'{name}',}}");
    for expected in [
        format!(
            "args:[{{name:'cache'asArgumentName,value:{},}},{{name:'id'asArgumentName,value:{{kind:'Literal',value:1,}},}},]",
            global("cache")
        ),
        format!(
            "args:[{{name:'texts'asArgumentName,value:{{kind:'List',value:[{},],}},}},]",
            global("name")
        ),
        "capturedVariables:[],".to_owned(),
        format!(
            "args:[{{name:'cache'asArgumentName,value:{},}},{{name:'id'asArgumentName,value:{{kind:'Variable',index:0asVariableIndex,}},}},]",
            global("cache")
        ),
        format!(
            "args:[{{name:'texts'asArgumentName,value:{{kind:'List',value:[{},{},],}},}},]",
            global("own"),
            global("name")
        ),
    ] {
        position(plan.as_str(), expected.as_str());
    }
}

#[test]
fn a_parameter_of_a_loadable_does_not_shadow_the_globals() {
    let literal = "fn(globals: Int) => a(globals)";
    let artifacts = generated(&[(
        HOME_PAGE,
        format!(
            "
            export const Int = iso(`entity Int`)<number>();
            export const a = iso(`field Root.a(size: Int)`)(() => null);
            iso(`{literal}`);
        "
        )
        .as_str(),
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable(literal, "loadable.ts").as_str(),
    );
    let loadable = without_whitespace(loadable);
    position(
        loadable.as_str(),
        "(globals:{},...parameters:readonly[globals:Int])=>execute(getRecordPlan0(),parameters,globals,null)",
    );
}

#[test]
fn field_paths_distinguish_repeated_parameters_from_concrete_arguments() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Foo<A, B, C> { a: A, b: B, c: C }`);
            export const all = iso(`field<T> Foo<T, T, T>.all`)(f);
            export const outer = iso(`field<U, T> Foo<T, U, T>.outer`)(f);
            export const first = iso(`field<T> Foo<T, T, String>.first`)(f);
        ",
    )]);
    for path in [
        "entities/Foo/fields/all$$0$$0$$0/param_type.ts",
        "entities/Foo/fields/outer$$0$$1$$0/param_type.ts",
        "entities/Foo/fields/first$$0$$0$String/param_type.ts",
    ] {
        assert!(
            artifacts.iter().any(|(file, _)| file.as_str() == path),
            "{path}"
        );
    }
}

#[test]
fn a_loadable_with_a_selection_set_returns_the_object_of_the_set() {
    let literal = "fn(id: Number) => user(id) { name }";
    let artifacts = generated(&[(
        HOME_PAGE,
        format!(
            "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user(id: Number) to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            iso(`{literal}`);
        "
        )
        .as_str(),
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable(literal, "loadable.ts").as_str(),
    );
    assert!(
        without_whitespace(loadable).contains(
            "asItemCleanupPair<ReturnType<typeofRoot__user__read<{readonlyname:User__name__output_type;}>>>;"
        ),
        "{loadable}"
    );
    let plan = plan_of_loadable(artifacts.as_slice(), literal);
    assert!(
        without_whitespace(plan).contains("nested:getRecordPlan1,"),
        "{plan}"
    );
}

#[test]
fn the_function_of_a_loadable_has_its_type_parameters() {
    for (literal, function) in [
        (
            "fn<T, U>(items: Array<T>, key: U) => find<T, U>(items, key)",
            "exportdefault<T,U>(globals:{},...parameters:readonly[items:ReadonlyArray<T>,key:U])=>",
        ),
        ("fn<T>() => empty<T>", "exportdefault<T>(globals:{})=>"),
    ] {
        let artifacts = generated(&[(
            HOME_PAGE,
            format!(
                "
            export const find = iso(`field Root.find<T, U>(items: Array<T>, key: U)`)(() => null);
            export const empty = iso(`field Root.empty<T> to Array<T>`)(() => []);
            iso(`{literal}`);
        "
            )
            .as_str(),
        )]);
        let loadable = text_at(
            artifacts.as_slice(),
            in_loadable(literal, "loadable.ts").as_str(),
        );
        assert!(
            without_whitespace(loadable).contains(function),
            "{loadable}"
        );
    }
}

#[test]
fn a_loadable_with_a_set_returns_an_object() {
    for (literal, result) in [
        (
            "fn() => { a, b }",
            "{readonlya:Root__a__output_type;readonlyb:Root__b__output_type;}",
        ),
        ("fn() => {}", "Record<PropertyKey,never>"),
    ] {
        let artifacts = generated(&[(
            HOME_PAGE,
            format!(
                "
            export const a = iso(`field Root.a`)(() => null);
            export const b = iso(`field Root.b`)(() => null);
            iso(`{literal}`);
        "
            )
            .as_str(),
        )]);
        let loadable = text_at(
            artifacts.as_slice(),
            in_loadable(literal, "loadable.ts").as_str(),
        );
        assert!(
            without_whitespace(loadable).contains(format!("asItemCleanupPair<{result}>").as_str()),
            "{loadable}"
        );
    }
}

#[test]
fn the_type_arguments_of_a_loadable_reach_its_result() {
    let literal = "fn(first: Option<Number>) => pair<Option<Number>, String>(first, \"x\")";
    let artifacts = generated(&[(
        HOME_PAGE,
        format!(
            "
            export const pair = iso(`field<T> T.pair<U, V>(first: U, second: V)`)(f);
            iso(`{literal}`);
        "
        )
        .as_str(),
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable(literal, "loadable.ts").as_str(),
    );
    assert!(
        without_whitespace(loadable)
            .contains("every_type__pair__output_type<null,Option<number>,string>")
    );
}

#[test]
fn the_self_of_a_field_on_every_type_is_unknown() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "export const describe = iso(`field<T> T.describe`)(read);",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "every_type/fields/describe/param_type.ts",
    ));
    assert!(params.contains("readonlyself:unknown;"), "{params}");
}

#[test]
fn a_loadable_of_a_field_on_every_type_has_the_type_argument_null() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const describe = iso(`field<T> T.describe`)(read);
            iso(`fn() => describe`);
        ",
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable("fn() => describe", "loadable.ts").as_str(),
    );
    assert!(
        loadable.contains("every_type__describe__output_type<null>"),
        "{loadable}"
    );
}

#[test]
fn reserved_argument_names_are_not_escaped() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a(class: Number, string: String)`)(() => null);
        ",
    )]);
    let parameters = text_at(
        artifacts.as_slice(),
        "entities/Root/fields/a/parameters_type.ts",
    );
    assert!(
        without_whitespace(parameters).contains("{readonlyclass:number;readonlystring:string;}"),
        "{parameters}"
    );
}

#[test]
fn an_import_has_the_name_with_which_the_file_exports_the_literal() {
    let artifacts = generated(&[
        (
            HOME_PAGE,
            "
                const a = iso(`field Root.a`)(() => null);
                const b = iso(`field Root.b`)(() => null);
                export { a as renamed };
                export default b;
            ",
        ),
        ("src/User.ts", "export default iso(`entity User`)<null>();"),
    ]);
    for (path, import) in [
        (
            "entities/Root/fields/a/output_type.ts",
            "import type { renamed as resolver } from",
        ),
        (
            "entities/Root/fields/b/output_type.ts",
            "import type { default as resolver } from",
        ),
        ("types.ts", "import type { default as User__entity } from"),
    ] {
        let text = text_at(artifacts.as_slice(), path);
        assert!(text.contains(import), "{path}: {text}");
    }
}

#[test]
fn an_entity_literal_that_is_not_exported_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            iso(`entity User`)<null>();
            export const a = iso(`field User.a`)(() => null);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "The `entity User` literal is not exported."
    );
}

#[test]
fn a_field_literal_that_is_not_exported_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            iso(`field<T> T.Only`)(() => null);
            iso(`fn() => Only`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "The `field T.Only` literal is not exported."
    );
}

#[test]
fn a_database_without_a_config_is_an_error() {
    let files = [(
        HOME_PAGE,
        "
            export const Only = iso(`field Root.Only`)(() => null);
            iso(`fn() => Only`);
        ",
    )];
    let db = sources(files.as_slice());
    assert_eq!(error_message(db.reference()), "The database has no config.");
}

#[test]
fn an_output_directory_outside_the_config_directory_is_supported() {
    let files = [(
        HOME_PAGE,
        "
            export const Only = iso(`field Root.Only`)(() => null);
            iso(`fn() => Only`);
        ",
    )];
    let mut db = sources(files.as_slice());
    db.set(ConfigFile::Readable(ConfigText::Json(
        r#"{"source_files":["src/**"],"output_directory":"../generated"}"#.to_owned(),
    )));
    let artifacts = artifacts_of(db.reference());
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Only");
    assert!(
        plan.contains("'../../../../project/src/HomePage.tsx'"),
        "{plan}"
    );
}

#[test]
fn a_field_that_selects_a_field_that_is_not_defined_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const Page = iso(`field Root.Page => { nope }`)(() => null);
            iso(`fn() => Page`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "Field `Root.nope` is not defined."
    );
}

#[test]
fn an_error_of_a_plan_two_levels_below_a_loadable_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            export const bestFriend = iso(`field User.bestFriend to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            export const Page = iso(`field Root.Page => { user { bestFriend { name(1) } } }`)(() => null);
            iso(`fn() => Page`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "A selection in the declaration of `Root.Page` passes arguments that have an error."
    );
}

#[test]
fn a_struct_literal_has_an_overload_keyed_by_its_header_that_returns_void() {
    let artifacts = generated(&[(HOME_PAGE, "iso(`struct Cursor(String)`);")]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(
        iso.contains("MatchesWhitespaceAndString<'structCursor',T>,):void;"),
        "{iso}"
    );
}

#[test]
fn an_enum_literal_has_an_overload_keyed_by_its_header_that_returns_void() {
    let artifacts = generated(&[(HOME_PAGE, "iso(`enum Size { Compact, Full }`);")]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(
        iso.contains("MatchesWhitespaceAndString<'enumSize',T>,):void;"),
        "{iso}"
    );
}

#[test]
fn a_field_accepts_a_standalone_struct_but_only_embedded_structs_get_overloads() {
    let artifacts = generated(&[
        ("src/types.iso", "struct Cursor(String)"),
        (
            HOME_PAGE,
            "
                iso(`struct Page(Number)`);
                export const next = iso(`field Page.next(after: Cursor)`)(() => null);
            ",
        ),
    ]);
    let parameters = text_at(
        artifacts.as_slice(),
        "entities/Page/fields/next/parameters_type.ts",
    );
    assert!(
        without_whitespace(parameters).contains("{readonlyafter:Cursor;}"),
        "{parameters}"
    );
    let iso = text_at(artifacts.as_slice(), "iso.ts");
    assert!(iso.contains("'struct Page'"), "{iso}");
    assert!(!iso.contains("'struct Cursor'"), "{iso}");
}

#[test]
fn a_nested_match_wraps_the_selected_tagged_union_once() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        export const lookup = iso(`field Root.lookup to Option<Result<String>>`)(fetch);
        export const label = iso(`field String.label`)(read);
        export const page = iso(`field Root.page => {
            owner: match lookup {
                Some => match { Ok => { label }, Err => {} }
                None => {}
            }
        }`)(render);
        iso(`fn() => page`);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyowner:ReturnType<typeofRoot__lookup__read<"),
        "{params}"
    );
    for expected in [
        "typeType0__Record=Record<PropertyKey,never>;",
        "readonlykind:'Option.None';readonlyvalue:Type0__Record;",
        "readonlykind:'Option.Some';readonlyvalue:",
        "readonlykind:'Result.Err';readonlyvalue:Type0__Record;",
        "readonlykind:'Result.Ok';readonlyvalue:{readonlylabel:String__label__output_type;};",
    ] {
        assert!(params.contains(expected), "{params}");
    }
    assert_eq!(
        artifacts
            .iter()
            .map(|(_, text)| {
                without_whitespace(text)
                    .matches("selectionSets:[readMatch([")
                    .count()
            })
            .sum::<usize>(),
        2,
        "the plans of the `Option` and the `Result` read a match"
    );
}

#[test]
fn wildcard_arms_use_concrete_tags_and_generic_fields() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`enum Event { Closed, Moved(Number), Assigned(String) }`);
        export const event = iso(`field Root.event to Event`)(fetch);
        export const describe = iso(`field<T> T.describe`)(read);
        export const page = iso(`field Root.page => {
            match event { Closed => {}, _ => { describe } }
        }`)(render);
        iso(`fn() => page`);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains(
            "readonlyevent:ReturnType<typeofRoot__event__read<\
             {readonlykind:'Event.Assigned';\
             readonlyvalue:{readonlydescribe:every_type__describe__output_type<string>;};}\
             |{readonlykind:'Event.Closed';readonlyvalue:Record<PropertyKey,never>;}\
             |{readonlykind:'Event.Moved';\
             readonlyvalue:{readonlydescribe:every_type__describe__output_type<number>;};}\
             >>;"
        ),
        "{params}"
    );
}

#[test]
fn a_match_on_an_empty_enum_returns_never_inside_the_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        export const impossible = iso(`field String.impossible to Never`)(fetch);
        export const page = iso(`field String.page => { match impossible {} }`)(render);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/String/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("String__impossible__read<never>"),
        "{params}"
    );
}

#[test]
fn arm_order_does_not_change_a_plan() {
    let plans = |arms: &str| {
        generated(&[(
            HOME_PAGE,
            format!(
                "
            export const lookup = iso(`field Root.lookup to Option<String>`)(fetch);
            export const page = iso(`field Root.page => {{ match lookup {{ {arms} }} }}`)(read);
            iso(`fn() => page`);
        "
            )
            .as_str(),
        )])
        .into_iter()
        .filter(|(path, _)| path.as_str().starts_with("loadables/"))
        .collect::<Vec<_>>()
    };
    let original = plans("None => {}, Some => {}");
    assert!(!original.is_empty());
    assert_eq!(original, plans("Some => {}, None => {}"));
}

const PEOPLE: &str = "
    export const User = iso(`entity User`)<null>();
    export const name = iso(`field User.name`)(() => null);
    export const spouse = iso(`field User.spouse to Option<User>`)(get);
    export const friend = iso(`field User.friend to User`)(get);
";

#[test]
fn a_selection_set_on_the_same_record_is_an_object_in_the_parameter_type() {
    let page =
        "export const Page = iso(`field User.Page => { details: { name }, empty: {} }`)(read);";
    let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page].concat().as_str())]);
    let text = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/User/fields/Page/param_type.ts",
    ));
    assert!(
        text.contains(
            "readonlydetails:{readonlyname:User__name__output_type;};readonlyempty:Record<PropertyKey,never>;"
        ),
        "{text}"
    );
}

#[test]
fn the_step_of_a_selection_set_returns_its_data() {
    let page = "
        export const title = iso(`field Root.title`)(read);
        export const Page = iso(`field Root.Page => { details: { title } }`)(read);
        iso(`fn() => Page`);
    ";
    let artifacts = generated(&[(HOME_PAGE, page)]);
    let text = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(
        text.contains(
            "{kind:'ConstructOpaqueField',field:returnData,selfKey:null,args:[],data:[{alias:'title'asSelectionName,valueIndex:0asValueIndex,},],}"
        ),
        "{text}"
    );
    assert!(
        text.contains("data:[{alias:'details'asSelectionName,valueIndex:1asValueIndex,},]"),
        "{text}"
    );
}

#[test]
fn unwraps_put_the_layers_of_the_fields_around_data() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Pet { id: String }`);
            export const pet = iso(`field Root.pet to Pet`)(get);
            export const nicknames = iso(`field Pet.nicknames to Cell<Async<Result<Array<String>>>>`)(get);
            export const favoritePhrase = iso(`field Pet.favoritePhrase to Cell<Async<Result<Option<String>>>>`)(get);
            export const PetDetails = iso(`
                field Pet.PetDetails => Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }
            `)(read);
            iso(`fn() => pet { PetDetails }`);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "PetDetails");
    assert!(
        type_.contains(
            "readonlydata:ReadonlyCell<Async<Result<{readonlyfavoritePhrase:Async<Option<string>>;readonlynicknames:ReadonlyArray<string>;}>>>;"
        ),
        "{type_}"
    );
    let plan = without_whitespace(plan_of_loadable(
        artifacts.as_slice(),
        "fn() => pet { PetDetails }",
    ));
    assert!(
        plan.contains(
            "field:removeLayers({kind:'Unwrapped',\
                unwraps:[cellFunctions,enumFunctions('Async.Ready','Async.Pending'),enumFunctions('Result.Ok'),],\
                payload:{kind:'Object',selections:[\
                    {alias:'favoritePhrase'asSelectionName,\
                        layers:{kind:'Removed',unwrapped:0,index:0,\
                            payload:{kind:'Variants',arms:[{kind:'Async.Ready',\
                                payload:{kind:'Removed',unwrapped:0,index:2,payload:null,},},],},},},\
                    {alias:'nicknames'asSelectionName,\
                        layers:{kind:'Removed',unwrapped:0,index:0,\
                            payload:{kind:'Removed',unwrapped:0,index:1,\
                                payload:{kind:'Removed',unwrapped:0,index:2,payload:null,},},},},\
                ],},},Pet__PetDetails__resolver)"
        ),
        "{plan}"
    );
}

#[test]
fn an_infallible_promise_has_the_type_of_the_runtime() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "iso(`enum Access { Pending(InfalliblePromise<Unit>), Granted }`); iso(`fn() => {}`);",
    )]);
    let types = without_whitespace(text_at(artifacts.as_slice(), "types.ts"));
    assert!(
        types.contains("readonlykind:'Access.Pending';readonlyvalue:InfalliblePromise<null>;"),
        "{types}"
    );
}

#[test]
fn an_enum_with_unwrappable_puts_its_layer_around_data() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Promise = iso(`entity Promise`)<PromiseLike<void>>();
            iso(`enum Access<T> @unwrappable { Pending(Promise), Granted(T) }`);
            iso(`struct Pet { chart: Access<String>, name: String }`);
            export const pet = iso(`field Root.pet to Pet`)(get);
            export const PetChart = iso(`field Pet.PetChart => Access* { chart, name }`)(read);
            iso(`fn() => pet { PetChart }`);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "PetChart");
    assert!(
        type_.contains("readonlydata:Access<{readonlychart:string;readonlyname:string;}>;"),
        "{type_}"
    );
    let plan = without_whitespace(plan_of_loadable(
        artifacts.as_slice(),
        "fn() => pet { PetChart }",
    ));
    assert!(
        plan.contains(
            "field:removeLayers({kind:'Unwrapped',\
                unwraps:[enumFunctions('Access.Granted'),],\
                payload:{kind:'Object',selections:[\
                    {alias:'chart'asSelectionName,\
                        layers:{kind:'Removed',unwrapped:0,index:0,payload:null,},},\
                    {alias:'name'asSelectionName,layers:null,},\
                ],},},Pet__PetChart__resolver)"
        ),
        "{plan}"
    );
}

#[test]
fn the_unwrap_of_an_enum_with_an_infallible_promise_has_both_variants() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`enum Access<T> @unwrappable { Requested(InfalliblePromise<Unit>), Granted(T) }`);
            export const chart = iso(`field Root.chart to Access<String>`)(get);
            export const Page = iso(`field Root.Page => Access* { chart }`)(read);
            iso(`fn() => Page`);
        ",
    )]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(
        plan.contains("unwraps:[enumFunctions('Access.Granted','Access.Requested'),]"),
        "{plan}"
    );
}

#[test]
fn unwraps_of_the_braces_of_a_fn_put_the_layers_around_the_value_of_a_call() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const weight = iso(`field Root.weight to Async<Number>`)(get);
            export const Page = iso(`field Root.Page => { load: fn() => Async* { weight } }`)(read);
            iso(`fn() => Page`);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "Page");
    assert!(
        type_.contains("readonlyload:()=>ItemCleanupPair<Async<{readonlyweight:number;}>>;"),
        "{type_}"
    );
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(
        plan.contains(
            "readWithoutLayers({kind:'Object',\
                selections:[{alias:'value'asSelectionName,layers:{kind:'Unwrapped',\
                    unwraps:[enumFunctions('Async.Ready','Async.Pending'),],\
                    payload:{kind:'Object',selections:[{alias:'weight'asSelectionName,\
                        layers:{kind:'Removed',unwrapped:0,index:0,payload:null,},},],},},},],},\
                readFields("
        ),
        "{plan}"
    );
}

#[test]
fn unwraps_before_a_field_put_the_layers_around_its_value() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Pet { weight: Async<Number> }`);
            export const pet = iso(`field Root.pet to Cell<Async<Option<Pet>>>`)(get);
            export const Page = iso(`field Root.Page => { Cell* Async* Option(*nonNull) *nonNull pet { weight } }`)(read);
            iso(`fn() => Page`);
        ",
    )]);
    let type_ = param_type(artifacts.as_slice(), "Page");
    assert!(
        type_.contains("readonlypet:ReadonlyCell<Async<Option<{readonlyweight:number;}>>>;"),
        "{type_}"
    );
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(
        plan.contains(
            "removeLayers({kind:'Object',selections:[{alias:'pet'asSelectionName,\
                layers:{kind:'Unwrapped',unwraps:[cellFunctions,enumFunctions('Async.Ready','Async.Pending'),enumFunctions('Option.Some'),],\
                    payload:{kind:'Removed',unwrapped:0,index:0,\
                        payload:{kind:'Removed',unwrapped:0,index:1,\
                            payload:{kind:'Removed',unwrapped:0,index:2,\
                                payload:{kind:'Object',selections:[{alias:'weight'asSelectionName,\
                                    layers:{kind:'Removed',unwrapped:0,index:1,payload:null,},},],},},},},},},],},"
        ),
        "{plan}"
    );
}

#[test]
fn a_selection_set_under_a_field_or_a_variant_has_the_same_type() {
    for page in [
        "friend { details: { name } }",
        "spouse { when Some { details: { name } } }",
        "match spouse { Some => { details: { name } }, None => {} }",
    ] {
        let page = format!("export const Page = iso(`field User.Page => {{ {page} }}`)(read);");
        let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page.as_str()].concat().as_str())]);
        let text = without_whitespace(text_at(
            artifacts.as_slice(),
            "entities/User/fields/Page/param_type.ts",
        ));
        assert!(
            text.contains("readonlydetails:{readonlyname:User__name__output_type;}"),
            "{text}"
        );
    }
}

const MEMBERS: &str = "
    iso(`struct Name(String)`);
    iso(`struct President { name: Name }`);
    iso(`struct Edge<T> { node: T }`);
    iso(`struct Connection<T> { edges: Array<Edge<T>>, cursor: Option<Name> }`);
    export const all = iso(`field Root.all to Connection<President>`)(() => null);
    export const Page = iso(`field Root.Page => { all { edges { node { name } }, raw: edges, cursor } }`)(() => null);
    export const Generic = iso(`field<T> Edge<T>.Generic => { node }`)(() => null);
    iso(`fn() => Page`);
";

#[test]
fn a_member_has_its_own_type_in_the_parameter_type() {
    let artifacts = generated(&[(HOME_PAGE, MEMBERS)]);
    let page = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Root/fields/Page/param_type.ts",
    ));
    for expected in [
        "readonlycursor:Option<Name>;",
        "readonlyedges:ReadonlyArray<{readonlynode:{readonlyname:Name;};}>;",
        "readonlyraw:ReadonlyArray<Edge<President>>;",
    ] {
        assert!(page.contains(expected), "{expected}\n{page}");
    }
    let generic = without_whitespace(text_at(
        artifacts.as_slice(),
        "entities/Edge/fields/Generic/param_type.ts",
    ));
    assert!(generic.contains("readonlynode:T;"), "{generic}");
}

#[test]
fn the_step_of_a_member_calls_a_function_of_the_runtime() {
    let artifacts = generated(&[(HOME_PAGE, MEMBERS)]);
    let plans = artifacts
        .iter()
        .filter(|(path, _)| path.as_str().starts_with("loadables/"))
        .map(|(_, text)| without_whitespace(text))
        .collect::<String>();
    for expected in [
        "{kind:'ConstructField',field:selectMember('cursor'),selfKey:null,args:[],data:null,nested:wholeRecord,}",
        "{kind:'ConstructField',field:selectMember('edges'),selfKey:null,args:[],data:null,nested:getRecordPlan",
        "{kind:'ConstructField',field:selectMember('node'),selfKey:null,args:[],data:null,nested:getRecordPlan",
    ] {
        assert!(plans.contains(expected), "{expected}\n{plans}");
    }
}

#[test]
fn a_loadable_in_a_field_is_a_function_in_the_parameter_type() {
    let page = "
        export const photo = iso(`field User.photo(size: Number)`)(read);
        export const Page = iso(`
            field User.Page => {
                fn() => name
                later: fn() => friend
                fn(size: Number) => photo(size)
                details: fn(size: Number) => { photo(size) }
                empty: fn() => {}
                withBraces: fn() => friend {
                    name
                    fn(size: Number) => photo(size)
                }
            }
        `)(read);
        export const Box = iso(`struct Box<T> { value: T }`);
        export const both = iso(`field<T> Box<T>.both<U>(left: T, right: U)`)(read);
        export const Pair = iso(`
            field<T> Box<T>.Pair(left: T) => { fn(right: T) => both<T>(left, right) }
        `)(read);
        export const Generic = iso(`
            field<T> Box<T>.Generic(left: T) => {
                fn<U>(right: U) => fn() => both<U>(left, right)
            }
        `)(read);
        export const find = iso(`field User.find<K>(key: K) to Option<K>`)(read);
        export const Plain = iso(`
            field User.Plain => { fn<U>(key: U) => find<U>(key) }
        `)(read);
    ";
    let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page].concat().as_str())]);
    for (path, expected) in [
        (
            "entities/User/fields/Page/param_type.ts",
            "readonlydetails:(size:number)=>ItemCleanupPair<{readonlyphoto:User__photo__output_type;}>;readonlyempty:()=>ItemCleanupPair<Record<PropertyKey,never>>;readonlylater:()=>ItemCleanupPair<ReturnType<typeofUser__friend__read<User>>>;readonlyname:()=>ItemCleanupPair<User__name__output_type>;readonlyphoto:(size:number)=>ItemCleanupPair<User__photo__output_type>;readonlywithBraces:()=>ItemCleanupPair<ReturnType<typeofUser__friend__read<{readonlyname:User__name__output_type;readonlyphoto:(size:number,)=>ItemCleanupPair<User__photo__output_type>;}>>>;",
        ),
        (
            "entities/Box/fields/Pair/param_type.ts",
            "readonlyboth:(right:T)=>ItemCleanupPair<Box__both__output_type<T,T>>;",
        ),
        (
            "entities/Box/fields/Generic/param_type.ts",
            "readonlyboth:<U>(right:U,)=>ItemCleanupPair<()=>ItemCleanupPair<Box__both__output_type<T,U>>>;",
        ),
        (
            "entities/User/fields/Plain/param_type.ts",
            "readonlyfind:<U>(key:U,)=>ItemCleanupPair<ReturnType<typeofUser__find__read<U,Option<U>>>>;",
        ),
    ] {
        let text = without_whitespace(text_at(artifacts.as_slice(), path));
        assert!(text.contains(expected), "{text}");
    }
}

const WITH_IDS: &str = "
    iso(`struct UserId(String)`);
    iso(`struct User { name: String, id: UserId @id }`);
    iso(`struct Row<T> { key: T @id, value: String }`);
    iso(`struct Blank { value: String }`);
    export const user = iso(`field Root.user to User`)(() => null);
    export const row = iso(`field Root.row to Row<Number>`)(() => null);
    export const blank = iso(`field Root.blank to Blank`)(() => null);
    export const Card = iso(`field User.Card => { name }`)(() => null);
    export const OfNumber = iso(`field Row<Number>.OfNumber`)(() => null);
    export const OfAny = iso(`field<T> Row<T>.OfAny`)(() => null);
    export const Text = iso(`field Blank.Text`)(() => null);
    export const Every = iso(`field<T> T.Every`)(() => null);
    export const Page = iso(`field Root.Page => {
        user { Card, Every, loadCard: fn() => Card }
        row { OfNumber, OfAny }
        blank { Text }
    }`)(() => null);
    iso(`fn() => Page`);
";

fn param_type(artifacts: &[(ArtifactPath, String)], name: &str) -> String {
    artifacts
        .iter()
        .find(|(path, _)| path.as_str().contains(name) && path.as_str().ends_with("/param_type.ts"))
        .map(|(_, text)| without_whitespace(text))
        .expect("the field has a parameter type")
}

#[test]
fn the_type_of_self_is_the_type_of_the_id() {
    let artifacts = generated(&[(HOME_PAGE, WITH_IDS)]);
    for (field, self_type) in [
        ("Card", "readonlyself:UserId;"),
        ("OfNumber", "readonlyself:number;"),
        ("OfAny", "readonlyself:T;"),
        ("Text", "readonlyself:Blank;"),
        ("Page", "readonlyself:null;"),
    ] {
        let param = param_type(artifacts.as_slice(), field);
        assert!(param.contains(self_type), "{field}\n{param}");
    }
}

#[test]
fn a_step_names_the_id_of_the_record_of_its_field() {
    let artifacts = generated(&[(HOME_PAGE, WITH_IDS)]);
    let plans = artifacts
        .iter()
        .filter(|(path, _)| path.as_str().starts_with("loadables/"))
        .map(|(_, text)| without_whitespace(text))
        .collect::<String>();
    for (field, self_key) in [
        ("User__Card__resolver", "'id'"),
        ("Row__OfAny__resolver", "'key'"),
        ("Row__OfNumber$Number__resolver", "'key'"),
        ("Blank__Text__resolver", "null"),
        ("every_type__Every__resolver", "null"),
        ("selectMember('name')", "null"),
        ("Root__Page__resolver", "null"),
    ] {
        let step = format!("field:{field},selfKey:{self_key},");
        assert!(plans.contains(step.as_str()), "{step}\n{plans}");
    }
}

#[test]
fn a_selected_field_of_a_plugin_imports_its_function_from_a_file_of_the_plugin() {
    let db = project_with_plugin(
        r#"{
            "Root.silly": ["constructSilly", "export const constructSilly = () => 1;\n"],
            "Root.unselected": ["unselected", ""]
        }"#,
        "iso(`fn() => silly`);",
    );
    let artifacts = artifacts_of(db.reference());
    assert_eq!(
        plugin_files(artifacts.as_slice()),
        [(
            "plugins/test/constructSilly.ts",
            "export const constructSilly = () => 1;\n"
        )]
    );
    assert_eq!(
        text_at(
            artifacts.as_slice(),
            "entities/Root/fields/silly/output_type.ts"
        ),
        "import type { constructSilly as resolver } from '../../../../plugins/test/constructSilly';

export type Root__silly__output_type = ReturnType<typeof resolver>;
"
    );
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => silly");
    position(
        plan,
        "import { constructSilly as Root__silly__resolver } from '../../plugins/test/constructSilly';",
    );
    position(plan, "field: Root__silly__resolver,");
}

#[test]
fn an_opaque_entity_of_a_plugin_is_a_type_that_a_file_of_the_plugin_exports() {
    let db = project_with_plugin(
        r#"{ "opaque Theme": ["Dark", "export type Dark = 'dark';\n"] }"#,
        "",
    );
    let artifacts = artifacts_of(db.reference());
    assert_eq!(
        plugin_files(artifacts.as_slice()),
        [("plugins/test/Dark.ts", "export type Dark = 'dark';\n")]
    );
    let types = text_at(artifacts.as_slice(), "types.ts");
    position(
        types,
        "import type { Dark as Theme__entity } from './plugins/test/Dark';",
    );
    position(types, "export type Theme = Theme__entity;");
}

#[test]
fn an_opaque_entity_of_a_plugin_passes_its_type_parameters_to_the_type() {
    let db = project_with_plugin(
        r#"{ "opaque Stream": ["Stream", ""], "parameter Stream": ["Item", ""] }"#,
        "",
    );
    let artifacts = artifacts_of(db.reference());
    position(
        text_at(artifacts.as_slice(), "types.ts"),
        "export type Stream<Item> = Stream__entity<Item>;",
    );
}

#[test]
fn a_field_that_selects_a_field_of_a_plugin_imports_a_generated_output_type() {
    let db = project_with_plugin(
        r#"{ "Root.silly": ["silly", ""] }"#,
        "export const Page = iso(`field Root.Page => { silly }`)(() => null);",
    );
    let artifacts = artifacts_of(db.reference());
    position(
        text_at(
            artifacts.as_slice(),
            "entities/Root/fields/Page/param_type.ts",
        ),
        "from '../../../../entities/Root/fields/silly/output_type';",
    );
    position(
        text_at(
            artifacts.as_slice(),
            "entities/Root/fields/silly/output_type.ts",
        ),
        "from '../../../../plugins/test/silly';",
    );
    assert_eq!(
        plugin_files(artifacts.as_slice()),
        [("plugins/test/silly.ts", "")]
    );
}

#[test]
fn the_function_of_a_field_of_a_plugin_receives_the_id_of_the_record() {
    let db = project_with_plugin(
        r#"{ "User.silly": ["silly", ""] }"#,
        "
            iso(`struct User { id: String @id }`);
            export const user = iso(`field Root.user to User`)(() => null);
            iso(`fn() => user { silly }`);
        ",
    );
    let artifacts = artifacts_of(db.reference());
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => user { silly }");
    position(plan, "selfKey: 'id'");
}

#[test]
fn the_function_of_a_field_of_a_plugin_receives_its_arguments_and_its_globals() {
    let literal = "fn() => silly(1)";
    let db = project_with_plugin(
        r#"{ "Root.silly": ["silly", ""], "parameter Root.silly": ["size", "Number"], "global Root.silly": ["theme", "String"] }"#,
        format!("iso(`{literal}`);").as_str(),
    );
    let artifacts = artifacts_of(db.reference());
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable(literal, "loadable.ts").as_str(),
    );
    position(loadable, "readonly theme: string");
    let plan = plan_of_loadable(artifacts.as_slice(), literal);
    position(
        without_whitespace(plan).as_str(),
        "args:[{name:'size'asArgumentName,value:{kind:'Literal',value:1,},},{name:'theme'asArgumentName,value:{kind:'Global',name:'theme',},},],",
    );
}

static FUNCTION_READS: AtomicUsize = AtomicUsize::new(0);

#[memo]
fn function_of_a_selected_field(db: &IsographDb<TestProfile>) -> Option<ExportName> {
    FUNCTION_READS.fetch_add(1, Ordering::SeqCst);
    let field = selected_plugin_fields(db, CLIENT).first()?;
    match field_function(db, CLIENT, field.dereference()) {
        Ok(SelectableFunction::Plugin(function)) => function.export.name().wrap_some(),
        Ok(_) | Err(_) => None,
    }
}

#[test]
fn an_edit_of_the_text_of_a_function_does_not_run_a_reader_of_its_field_again() {
    let mut db = project_with_plugin(
        r#"{ "Root.silly": ["silly", ""] }"#,
        "iso(`fn() => silly`);",
    );
    assert_eq!(
        function_of_a_selected_field(db.reference()),
        &"silly".intern().to::<ExportName>().wrap_some()
    );
    artifacts_of(db.reference());
    set_plugin_config(&mut db, r#"{ "Root.silly": ["silly", "other"] }"#);
    function_of_a_selected_field(db.reference());
    assert_eq!(FUNCTION_READS.load(Ordering::SeqCst), 1);
    assert_eq!(
        plugin_files(artifacts_of(db.reference()).as_slice()),
        [("plugins/test/silly.ts", "other")]
    );
}

#[test]
fn a_field_of_a_plugin_can_need_several_files() {
    let db = project_with_plugin(
        r#"{ "Root.silly": ["silly", "import './helper';"], "file Root.silly": ["helper", "export {};"] }"#,
        "iso(`fn() => silly`);",
    );
    assert_eq!(
        plugin_files(artifacts_of(db.reference()).as_slice()),
        [
            ("plugins/test/helper.ts", "export {};"),
            ("plugins/test/silly.ts", "import './helper';"),
        ]
    );
}

#[test]
#[should_panic(expected = "The plugin `test` returned two files `same` with different contents.")]
fn two_files_of_a_field_with_one_name_have_equal_contents() {
    let db = project_with_plugin(
        r#"{ "Root.silly": ["same", "1"], "file Root.silly": ["same", "2"] }"#,
        "iso(`fn() => silly`);",
    );
    artifacts_of(db.reference());
}

#[test]
#[should_panic(expected = "The plugin `test` returned two files `same` with different contents.")]
fn a_file_of_a_field_and_one_of_a_step_with_one_name_have_equal_contents() {
    let db = project_with_plugin(
        r#"{ "Root.silly": ["same", "1"], "prepend": ["same", "2"] }"#,
        "iso(`fn() => silly`);",
    );
    artifacts_of(db.reference());
}

#[test]
fn a_plugin_can_prepend_a_step_to_the_plan_of_a_literal() {
    let db = project_with_plugin(
        r#"{ "prepend": ["log", "export const log = () => null;"] }"#,
        "
            export const Page = iso(`field Root.Page`)(() => null);
            iso(`fn() => Page`);
        ",
    );
    let artifacts = artifacts_of(db.reference());
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(
        position(plan.as_str(), "field:log,")
            < position(plan.as_str(), "field:Root__Page__resolver")
    );
    assert_eq!(
        plugin_files(artifacts.as_slice())
            .into_iter()
            .map(|(_, contents)| contents)
            .collect::<Vec<_>>(),
        ["export const log = () => null;"]
    );
}

#[test]
fn a_file_for_a_fn_is_written_also_without_a_step() {
    let db = project_with_plugin(
        r#"{ "file fn": ["helper", "export {};"] }"#,
        "
            export const Page = iso(`field Root.Page`)(() => null);
            iso(`fn() => Page`);
        ",
    );
    assert_eq!(
        plugin_files(artifacts_of(db.reference()).as_slice()),
        [("plugins/test/helper.ts", "export {};")]
    );
}

#[test]
fn an_added_step_does_not_change_what_the_plan_reads() {
    let db = project_with_plugin(
        r#"{ "prepend": ["log", ""] }"#,
        "
            export const name = iso(`field Root.name`)(() => null);
            iso(`fn() => { name }`);
        ",
    );
    let artifacts = artifacts_of(db.reference());
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => { name }"));
    position(
        plan.as_str(),
        "{alias:'name'asSelectionName,valueIndex:1asValueIndex,}",
    );
}

#[test]
fn a_step_after_the_last_one_does_not_change_the_value_of_a_fn() {
    let db = project_with_plugin(
        r#"{ "last": ["log", ""] }"#,
        "
            export const name = iso(`field Root.name`)(() => null);
            iso(`fn() => name`);
        ",
    );
    let artifacts = artifacts_of(db.reference());
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => name"));
    position(plan.as_str(), "field:log,");
    position(
        plan.as_str(),
        "readFields([{alias:'value'asSelectionName,valueIndex:0asValueIndex,},])",
    );
}

#[test]
fn an_added_step_does_not_move_a_captured_value() {
    let literal = "fn() => { name, load: fn() => { name } }";
    let db = project_with_plugin(
        r#"{ "prepend": ["log", ""] }"#,
        format!("export const name = iso(`field Root.name`)(() => null); iso(`{literal}`);")
            .as_str(),
    );
    let artifacts = artifacts_of(db.reference());
    let plan = plan_of_loadable(artifacts.as_slice(), literal);
    position(
        without_whitespace(plan).as_str(),
        "{alias:'name'asSelectionName,valueIndex:0asValueIndex,}",
    );
}

#[test]
fn a_loadable_receives_a_global_that_only_an_added_step_uses() {
    let literal = "fn() => Page";
    let db = project_with_plugin(
        r#"{ "prepend": ["log", ""], "global prepend": ["theme", "String"] }"#,
        format!("export const Page = iso(`field Root.Page`)(() => null); iso(`{literal}`);")
            .as_str(),
    );
    let artifacts = artifacts_of(db.reference());
    let loadable = text_at(
        artifacts.as_slice(),
        in_loadable(literal, "loadable.ts").as_str(),
    );
    position(loadable, "readonly theme: string");
}

#[test]
fn a_plugin_can_append_a_step_to_the_plan_of_a_variant() {
    let db = project_with_plugin(
        r#"{ "append": ["log", ""] }"#,
        "
            export const User = iso(`entity User`)<null>();
            export const name = iso(`field User.name`)(() => null);
            export const user = iso(`field Root.user to Option<User>`)(() => null);
            iso(`fn() => user { x: when Some { name } }`);
        ",
    );
    let artifacts = artifacts_of(db.reference());
    let plan = without_whitespace(plan_of_loadable(
        artifacts.as_slice(),
        "fn() => user { x: when Some { name } }",
    ));
    assert!(
        position(plan.as_str(), "field:User__name__resolver")
            < position(plan.as_str(), "field:log,")
    );
}

#[test]
fn equal_plans_in_two_roots_can_get_different_additions() {
    let literals = [
        "fn() => user { x: when Some { name } }",
        "fn() => { user { x: when Some { name } }, other }",
    ];
    let [one_step, two_steps] = literals;
    let db = project_with_plugin(
        r#"{ "append": ["log", ""] }"#,
        format!(
            "
                export const User = iso(`entity User`)<null>();
                export const name = iso(`field User.name`)(() => null);
                export const user = iso(`field Root.user to Option<User>`)(() => null);
                export const other = iso(`field Root.other`)(() => null);
                iso(`{one_step}`);
                iso(`{two_steps}`);
            "
        )
        .as_str(),
    );
    let artifacts = artifacts_of(db.reference());
    let has_log = literals
        .map(|literal| plan_of_loadable(artifacts.as_slice(), literal).contains("field: log,"));
    assert_eq!(has_log, [true, false]);
}

thread_local! {
    static EXPORT_LOOKUPS: Cell<usize> = const { Cell::new(0) };
}

struct CountExportLookups;

impl tracing::Subscriber for CountExportLookups {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        metadata.name() == "field_export"
    }

    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        EXPORT_LOOKUPS.set(EXPORT_LOOKUPS.get() + 1);
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, _: &tracing::Event<'_>) {}
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

#[test]
fn a_literal_above_a_field_does_not_generate_the_output_type_of_the_field_again() {
    const FIELD: &str = "export const a = iso(`field Root.a`)(() => null);";
    // A subscriber of one thread misses the spans that another thread reached
    // first.
    tracing::subscriber::set_global_default(CountExportLookups)
        .expect("no other test sets the subscriber of the process");
    tracing::callsite::rebuild_interest_cache();
    let mut db = project(&[(HOME_PAGE, FIELD)]);
    artifacts_of(db.reference());
    assert_eq!(EXPORT_LOOKUPS.get(), 1);
    let with_literal = format!("iso(`struct Name(String)`); {FIELD}");
    write_source(&mut db, HOME_PAGE, with_literal.as_str());
    artifacts_of(db.reference());
    assert_eq!(EXPORT_LOOKUPS.get(), 1);
}
