use std::path::PathBuf;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, relative_path_from_absolute_and_working_directory,
};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, ConfigFile, HostLanguage, IsographDb,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;
use sha2::{Digest, Sha256};

struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

const CLIENT: ClientId = ClientId(1);

const HOME_PAGE: &str = "src/HomePage.tsx";

const FOUR_KINDS: &str = "
    export const User = iso(`entity User`)<null>();
    export const a = iso(`field Root.a`)(() => null);
    export const b = iso(`field Root.b @disposable`)(() => null);
    export const c = iso(`field Root.c to Array<User>`)(() => null);
    export const d = iso(`field Root.d to User @disposable`)(() => null);
    export const Page = iso(`field Root.Page { a, b, c, d }`)(() => null);
    iso(`fn() => Page`);
";

fn sources(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    let directory =
        AbsolutePath::try_from(PathBuf::from("/project")).expect("the test path is absolute");
    let directory =
        CurrentWorkingDirectory::try_from(directory.reference()).expect("the test path is UTF-8");
    db.set(directory);
    for (path, contents) in files {
        let path = AbsolutePath::try_from(directory.as_path().join(path))
            .expect("the test path is absolute");
        let path = relative_path_from_absolute_and_working_directory(directory, path.reference())
            .expect("the test path is UTF-8");
        db.insert_disk_file(path, contents.dereference().to_owned());
    }
    db
}

fn project(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = sources(files);
    db.set(ConfigFile::Json(
        r#"{"source_files":["src/**"],"output_directory":"src"}"#.to_owned(),
    ));
    db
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

/// The path of a file in the folder of the loadable `text`.
fn in_loadable(text: &str, file: &str) -> String {
    let hash = format!("{:x}", Sha256::digest(text));
    format!("loadables/{}/{file}", &hash[..16])
}

/// The text of the record plan that the file of the loadable `text` imports.
fn plan_of_loadable<'a>(artifacts: &'a [(ArtifactPath, String)], text: &str) -> &'a str {
    let loadable = text_at(artifacts, in_loadable(text, "loadable.ts").as_str());
    let hash = loadable
        .split("Root/record_plans/")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("a loadable imports its record plan");
    text_at(artifacts, format!("Root/record_plans/{hash}.ts").as_str())
}

/// Assertions compare text without whitespace so that they do not depend on
/// where the formatter breaks lines.
fn without_whitespace(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn position(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("the text contains {needle:?}:\n{text}"))
}

#[test]
fn tsconfig_json_is_upstreams_text_with_a_trailing_newline() {
    let artifacts = generated(&[]);
    assert_eq!(
        text_at(artifacts.as_slice(), "tsconfig.json"),
        "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n"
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
fn shared_types_name_the_entity_inside_generic_and_reader_wrappers() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Book__Record { pages: Number }`);
            export const a = iso(`field String.a to Option<Book__Record> @disposable`)(get);
            export const b = iso(`field String.b to Option<Book__Record> @disposable`)(get);
            export const value = iso(`field Option<Book__Record>.value to Book__Record`)(read);
            export const title = iso(`field Book__Record.title to String`)(read);
            export const page = iso(`field String.page { a { value { title } }, b { value { title } } }`)(render);
        ",
    )]);
    for path in ["iso.ts", "String/fields/page/param_type.ts"] {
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
fn the_type_of_root_is_null() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "export const a = iso(`field Root.a(other: Option<Root>)`)(() => null);",
    )]);
    let param = text_at(artifacts.as_slice(), "Root/fields/a/param_type.ts");
    assert!(param.contains("readonly self: null;"), "{param}");
    let parameters = text_at(artifacts.as_slice(), "Root/fields/a/parameters_type.ts");
    assert!(parameters.contains("other: Option<null>"), "{parameters}");
    let types = text_at(artifacts.as_slice(), "types.ts");
    assert!(!types.contains("Root"), "{types}");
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
            "Pet/fields/owner/output_type.ts",
            "from '../../../../pages/Home'",
        ),
        ("Pet/fields/owner/param_type.ts", "from '../../../types'"),
        ("types.ts", "from '../pages/Home'"),
    ] {
        let text = text_at(artifacts.as_slice(), path);
        assert!(text.contains(specifier), "{path}\n{text}");
    }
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
            "import type { Root__user__read } from '../../Root/fields/user/output_type';"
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
            export const Card = iso(`field Term.Card { number, root }`)(f);
            export const Page = iso(`field Connection<Term>.Page(id: String) { usePagination, convert<String>(id) }`)(f);
            export const List = iso(`field<Node> Connection<Node>.List { usePagination }`)(f);
        ",
    )]);
    for (path, selected) in [
        (
            "Term/fields/Card/param_type.ts",
            "number: ReturnType<typeof Term__number__read<number>>;",
        ),
        (
            "Term/fields/Card/param_type.ts",
            "root: ReturnType<typeof Term__root__read<null>>;",
        ),
        (
            "Connection/fields/Page$Term/param_type.ts",
            "usePagination: ReturnType<typeof Connection__usePagination__read<Term, Term>>;",
        ),
        (
            "Connection/fields/Page$Term/param_type.ts",
            "convert: ReturnType<typeof Connection__convert__read<Term, string, Connection<string>>>;",
        ),
        (
            "Connection/fields/List/param_type.ts",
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
            "Root/fields/a/output_type.ts",
            "ReturnType<typeof resolver>;",
        ),
        (
            "Root/fields/b/output_type.ts",
            "ReturnType<typeof resolver>[0];",
        ),
        (
            "Root/fields/c/output_type.ts",
            "ReturnType<typeof resolver>,",
        ),
        (
            "Root/fields/d/output_type.ts",
            "ReturnType<typeof resolver>[0],",
        ),
    ] {
        let output_type = text_at(artifacts.as_slice(), path);
        assert!(output_type.contains(returned), "{path}\n{output_type}");
    }
}

#[test]
fn data_is_null_without_a_selection_set_and_a_cell_of_an_empty_record_with_an_empty_selection_set()
{
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            export const b = iso(`field Root.b {}`)(() => null);
        ",
    )]);
    assert!(
        text_at(artifacts.as_slice(), "Root/fields/a/param_type.ts")
            .contains("readonly data: null;")
    );
    assert!(
        text_at(artifacts.as_slice(), "Root/fields/b/param_type.ts")
            .contains("readonly data: ReadonlyCell<Record<PropertyKey, never>>;")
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
            export const Page = iso(`field Root.Page { user, name: user { name } }`)(() => null);
            export const Nested = iso(`field Root.Nested { user { name } }`)(() => null);
            iso(`fn() => Page`);
            iso(`fn() => Nested`);
        ",
    )]);
    for (loadable, selection_sets) in [
        ("fn() => Page", "selectionSets:[readRecord,readFields("),
        ("fn() => Nested", "selectionSets:[readFields("),
    ] {
        let plan = plan_of_loadable(artifacts.as_slice(), loadable);
        let hash = plan
            .split("User/record_plans/")
            .nth(1)
            .and_then(|rest| rest.split('\'').next())
            .expect("the plan imports the record plan of `user`");
        assert!(
            plan.contains(format!("nested: User__record_plan__{hash}").as_str()),
            "{plan}"
        );
        let record_plan = without_whitespace(text_at(
            artifacts.as_slice(),
            format!("User/record_plans/{hash}.ts").as_str(),
        ));
        assert!(record_plan.contains(selection_sets), "{record_plan}");
    }
}

/// The paths of the record plans of `entity`.
fn record_plan_paths<'a>(artifacts: &'a [(ArtifactPath, String)], entity: &str) -> Vec<&'a str> {
    let folder = format!("{entity}/record_plans/");
    artifacts
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| path.starts_with(folder.as_str()))
        .collect()
}

#[test]
fn two_loadables_that_select_the_same_selection_set_share_one_record_plan_file() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            export const A = iso(`field Root.A { user { name } }`)(() => null);
            export const B = iso(`field Root.B { user { name } }`)(() => null);
            iso(`fn() => A`);
            iso(`fn() => B`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice(), "User");
    assert_eq!(record_plans.len(), 1, "{record_plans:?}");
    let import = format!("from '../../{}'", record_plans[0].trim_end_matches(".ts"));
    for loadable in ["fn() => A", "fn() => B"] {
        let plan = plan_of_loadable(artifacts.as_slice(), loadable);
        assert!(plan.contains(import.as_str()), "{import}\n{plan}");
    }
}

#[test]
fn the_step_of_a_loadable_in_a_field_holds_the_plan_of_the_field_under_it() {
    let literal = "fn(pageSize: Number) => Page(pageSize)";
    let page = format!(
        "
        export const termsAfter = iso(`field Root.termsAfter(after: Number, count: Number)`)(get);
        export const Page = iso(`
            field Root.Page(pageSize: Number) {{
                firstPage: fn(after: Number) => termsAfter(after, pageSize)
            }}
        `)(read);
        iso(`{literal}`);
    "
    );
    let artifacts = generated(&[(HOME_PAGE, page.as_str())]);
    let plan = without_whitespace(plan_of_loadable(artifacts.as_slice(), literal));
    let hash = plan
        .split("field:loadable(Root__record_plan__")
        .nth(1)
        .and_then(|rest| rest.split(')').next())
        .expect("the plan has a step for the `fn`");
    let step = format!(
        "{{kind:'ConstructDisposableOpaqueField',field:loadable(Root__record_plan__{hash}),args:[{{kind:'Variable',index:0,}},],data:null,}}"
    );
    assert!(plan.contains(step.as_str()), "{plan}");
    let record_plan = without_whitespace(text_at(
        artifacts.as_slice(),
        format!("Root/record_plans/{hash}.ts").as_str(),
    ));
    assert!(
        record_plan.contains("args:[{kind:'Variable',index:1,},{kind:'Variable',index:0,},]"),
        "{record_plan}"
    );
}

#[test]
fn a_unit_variant_dispatches_by_qualified_tag_and_has_a_nullable_empty_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`enum Mode { Off }`);
        export const mode = iso(`field Root.mode to Mode`)(get);
        export const page = iso(`field Root.page { mode { hidden: when Off {} } }`)(read);
        iso(`fn() => page`);
    ",
    )]);
    let records = record_plan_paths(artifacts.as_slice(), "Mode");
    let plan = without_whitespace(text_at(artifacts.as_slice(), records[0]));
    assert!(
        plan.contains("import{readFields,selectVariant}from'@isograph/runtime'"),
        "{plan}"
    );
    assert!(plan.contains("field:selectVariant('Mode.Off')"), "{plan}");
    let records = record_plan_paths(artifacts.as_slice(), "$any");
    let reader = without_whitespace(text_at(artifacts.as_slice(), records[0]));
    assert!(reader.contains("readFields([])"), "{reader}");
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyhidden:Record<PropertyKey,never>|null"),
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
        export const page = iso(`field Mode.page { active: when On { label } }`)(read);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "Mode/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyactive:{readonlylabel:String__label__output_type;}|null;"),
        "{params}"
    );
}

#[test]
fn option_plans_keep_distinct_payload_imports_for_the_same_empty_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        export const get = iso(`field Root.get<T> to Option<T>`)(getRecord);
        export const a = iso(`field Root.a { get<Number> { when Some {} } }`)(read);
        export const b = iso(`field Root.b { get<String> { when Some {} } }`)(read);
        iso(`fn() => a`);
        iso(`fn() => b`);
    ",
    )]);
    let imports = artifacts
        .iter()
        .filter(|(path, _)| path.as_str().starts_with("Option/record_plans/"))
        .map(|(_, text)| text)
        .collect::<Vec<_>>();
    assert_eq!(imports.len(), 2);
    for target in [
        "nested: Number__record_plan__",
        "nested: String__record_plan__",
    ] {
        assert!(
            imports.iter().any(|text| text.contains(target)),
            "{imports:?}"
        );
    }
}

#[test]
fn plans_importing_distinct_nested_targets_have_different_paths() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const start = iso(`field Root.start to String`)(go);
            export const source = iso(`field String.source<T> to T`)(get);
            export const a = iso(`field Root.a { start { source<Number> {} } }`)(read);
            export const b = iso(`field Root.b { start { source<Boolean> {} } }`)(read);
            iso(`fn() => a`);
            iso(`fn() => b`);
        ",
    )]);
    let paths = record_plan_paths(artifacts.as_slice(), "String");
    let [first, second] = paths.as_slice() else {
        panic!("{paths:?}");
    };
    assert_ne!(first, second);
}

#[test]
fn the_record_plan_file_of_a_field_that_selects_itself_imports_its_own_default_export() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            export const bestFriend = iso(`field User.bestFriend to User`)(() => null);
            export const Card = iso(`field User.Card { bestFriend { Card } }`)(() => null);
            export const Page = iso(`field Root.Page { user { Card } }`)(() => null);
            iso(`fn() => Page`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice(), "User");
    assert_eq!(record_plans.len(), 1, "{record_plans:?}");
    let import = format!(
        "from './{}'",
        record_plans[0]
            .trim_start_matches("User/record_plans/")
            .trim_end_matches(".ts")
    );
    let record_plan = text_at(artifacts.as_slice(), record_plans[0]);
    assert!(
        record_plan.contains(import.as_str()),
        "{import}\n{record_plan}"
    );
}

#[test]
fn a_selection_without_a_selection_set_has_no_record_plan_file() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    assert_eq!(
        artifacts
            .iter()
            .filter(|(path, _)| path.as_str().contains("/record_plans/"))
            .count(),
        1,
        "only the loadable has a record plan"
    );
}

#[test]
fn a_plan_has_no_comments() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Page");
    assert!(!plan.contains("//"), "{plan}");
}

#[test]
fn a_plan_without_a_selection_does_not_import_selection_name() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const lookup = iso(`field Root.lookup to Option<String>`)(fetch);
            export const page = iso(`field Root.page { match lookup { Some => {}, None => {} } }`)(read);
            iso(`fn() => page`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice(), "Option");
    let plan = text_at(artifacts.as_slice(), record_plans[0]);
    assert!(!plan.contains("SelectionName"), "{plan}");
    assert!(
        plan.contains("import type { NestedPlan } from '@isograph/runtime';"),
        "{plan}"
    );
}

#[test]
fn specifiers_keep_byte_order_by_local_name() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const bestFriend = iso(`field Root.bestFriend`)(() => null);
            export const bestFriendId = iso(`field Root.bestFriendId`)(() => null);
            export const Page = iso(`field Root.Page { bestFriend, bestFriendId }`)(() => null);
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
    let output_type = text_at(artifacts.as_slice(), "Root/fields/a/output_type.ts");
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
            export const Page = iso(`field Root.Page { a, B }`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "Root/fields/Page/param_type.ts");
    assert!(
        without_whitespace(param_type).contains(
            "readonlydata:ReadonlyCell<{readonlyB:Root__B__output_type;readonlya:Root__a__output_type;}>;"
        ),
        "{param_type}"
    );
}

#[test]
fn a_selection_set_with_one_selection_is_a_cell_of_an_object_type_with_one_member() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
            export const Page = iso(`field Root.Page { a }`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "Root/fields/Page/param_type.ts");
    assert!(
        without_whitespace(param_type)
            .contains("readonlydata:ReadonlyCell<{readonlya:Root__a__output_type;}>;"),
        "{param_type}"
    );
}

#[test]
fn the_input_of_a_field_without_arguments_has_an_empty_tuple_of_parameters() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "Root/fields/a/param_type.ts");
    assert!(
        without_whitespace(param_type).contains("readonlyparameters:readonly[];"),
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
    for expected in [
        "exportdefault(environment:Environment)=>environment.store.execute(",
        "().steps,[],null,)",
    ] {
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
fn parameters_type_ts_holds_one_labelled_member_for_each_argument_definition() {
    let artifacts = generated(&[(HOME_PAGE, ARGUMENTS)]);
    let parameters = text_at(artifacts.as_slice(), "Root/fields/a/parameters_type.ts");
    assert!(
        without_whitespace(parameters)
            .contains("exporttypeRoot__a__parameters=readonly[id:ID,size:Int]"),
        "{parameters}"
    );
    assert!(
        artifacts
            .iter()
            .all(|(path, _)| path.as_str() != "Root/fields/plain/parameters_type.ts")
    );
}

#[test]
fn the_input_of_a_field_with_arguments_has_their_tuple_type_as_parameters() {
    let artifacts = generated(&[(HOME_PAGE, ARGUMENTS)]);
    let param_type = text_at(artifacts.as_slice(), "Root/fields/a/param_type.ts");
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
        "field Root.Page(x: Number) { a(true, false, 1, [x], \"text\") }",
        "fn(x: Number) => Page(x)",
    );
    for expected in [
        "args:[{kind:'Literal',value:true",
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
    let plan = plan_of_page("value: Number", "field Root.Page { a(-7) }", "fn() => Page");
    assert!(plan.contains("args:[{kind:'Literal',value:-7"), "{plan}");
}

#[test]
fn negative_zero_is_printed_as_negative_zero() {
    let plan = plan_of_page("value: Number", "field Root.Page { a(-0) }", "fn() => Page");
    assert!(plan.contains("args:[{kind:'Literal',value:-0"), "{plan}");
}

#[test]
fn a_parameter_of_a_loadable_does_not_shadow_the_environment() {
    let literal = "fn(environment: Int) => a(environment)";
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
    for expected in [
        "(environment:Environment,...parameters:readonly[environment:Int])=>environment.store.execute(Root__record_plan__",
        "().steps,parameters,null,)",
    ] {
        assert!(loadable.contains(expected), "{loadable}");
    }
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
        "Foo/fields/all$$0$$0$$0/param_type.ts",
        "Foo/fields/outer$$0$$1$$0/param_type.ts",
        "Foo/fields/first$$0$$0$String/param_type.ts",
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
        without_whitespace(plan).contains("nested:User__record_plan__"),
        "{plan}"
    );
}

#[test]
fn the_function_of_a_loadable_has_its_type_parameters() {
    for (literal, function) in [
        (
            "fn<T, U>(items: Array<T>, key: U) => find<T, U>(items, key)",
            "exportdefault<T,U>(environment:Environment,...parameters:readonly[items:ReadonlyArray<T>,key:U])=>",
        ),
        (
            "fn<T>() => empty<T>",
            "exportdefault<T>(environment:Environment)=>",
        ),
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
            .contains("$any__pair__output_type<null,Option<number>,string>")
    );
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
        loadable.contains("$any__describe__output_type<null>"),
        "{loadable}"
    );
}

#[test]
fn reserved_argument_names_get_escaped_tuple_labels() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const a = iso(`field Root.a(class: Number, string: String)`)(() => null);
        ",
    )]);
    let parameters = text_at(artifacts.as_slice(), "Root/fields/a/parameters_type.ts");
    assert!(
        without_whitespace(parameters).contains("readonly[$class:number,string:string]"),
        "{parameters}"
    );
}

#[test]
fn two_selection_sets_that_differ_in_one_argument_value_have_two_record_plan_files() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Root.user to User`)(() => null);
            export const name = iso(`field User.name(length: Number)`)(() => null);
            export const A = iso(`field Root.A { user { name(1) } }`)(() => null);
            export const B = iso(`field Root.B { user { name(2) } }`)(() => null);
            iso(`fn() => A`);
            iso(`fn() => B`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice(), "User");
    assert_eq!(record_plans.len(), 2, "{record_plans:?}");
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
        "The `entity User` literal is not assigned to an exported const."
    );
}

#[test]
fn a_field_literal_that_is_not_exported_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            iso(`field Root.Only`)(() => null);
            iso(`fn() => Only`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "The `field Root.Only` literal is not assigned to an exported const."
    );
}

#[test]
fn a_database_without_a_config_or_without_an_artifact_folder_is_an_error() {
    let files = [(
        HOME_PAGE,
        "
            export const Only = iso(`field Root.Only`)(() => null);
            iso(`fn() => Only`);
        ",
    )];
    let mut db = sources(files.as_slice());
    assert_eq!(error_message(db.reference()), "The database has no config.");
    db.set(ConfigFile::Json(
        r#"{"source_files":["src/**"]}"#.to_owned(),
    ));
    assert_eq!(
        error_message(db.reference()),
        "The config has no `output_directory`."
    );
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
    db.set(ConfigFile::Json(
        r#"{"source_files":["src/**"],"output_directory":"../generated"}"#.to_owned(),
    ));
    let artifacts = artifacts_of(db.reference());
    let plan = plan_of_loadable(artifacts.as_slice(), "fn() => Only");
    assert!(
        plan.contains("'../../../../project/src/HomePage'"),
        "{plan}"
    );
}

#[test]
fn a_field_that_selects_a_field_that_is_not_defined_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const Page = iso(`field Root.Page { nope }`)(() => null);
            iso(`fn() => Page`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "Field `Root.nope` is not defined."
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
    let parameters = text_at(artifacts.as_slice(), "Page/fields/next/parameters_type.ts");
    assert!(
        without_whitespace(parameters).contains("readonly[after:Cursor]"),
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
        export const lookup = iso(`field Root.lookup to Option<Result<String, Number>>`)(fetch);
        export const label = iso(`field String.label`)(read);
        export const page = iso(`field Root.page {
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
        "Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyowner:ReturnType<typeofRoot__lookup__read<"),
        "{params}"
    );
    for expected in [
        "readonlykind:'Option.None';readonlyvalue:null;",
        "readonlykind:'Option.Some';readonlyvalue:",
        "readonlykind:'Result.Err';readonlyvalue:Record<PropertyKey,never>;",
        "readonlykind:'Result.Ok';readonlyvalue:{readonlylabel:String__label__output_type;};",
    ] {
        assert!(params.contains(expected), "{params}");
    }
    for name in ["Option", "Result"] {
        let (_, plan) = artifacts
            .iter()
            .find(|(path, _)| {
                path.as_str()
                    .starts_with(format!("{name}/record_plans/").as_str())
            })
            .expect("the fixture matches both Option and Result");
        let plan = without_whitespace(plan);
        assert!(plan.contains("selectionSets:[readMatch(["), "{plan}");
    }
}

#[test]
fn wildcard_arms_use_concrete_tags_and_generic_fields() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`enum Event { Closed, Moved(Number), Assigned(String) }`);
        export const event = iso(`field Root.event to Event`)(fetch);
        export const describe = iso(`field<T> T.describe`)(read);
        export const page = iso(`field Root.page {
            match event { Closed => {}, _ => { describe } }
        }`)(render);
        iso(`fn() => page`);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "Root/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlykind:'Event.Closed';readonlyvalue:null;"),
        "{params}"
    );
    for variant in ["Moved", "Assigned"] {
        assert!(
            params.contains(
                format!("readonlykind:'Event.{variant}';readonlyvalue:{{readonlydescribe:")
                    .as_str()
            ),
            "{params}"
        );
    }
    assert!(
        !artifacts
            .iter()
            .any(|(_, text)| text.contains("the wildcard payload"))
    );
}

#[test]
fn a_match_on_an_empty_enum_returns_never_inside_the_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        export const impossible = iso(`field String.impossible to Never`)(fetch);
        export const page = iso(`field String.page { match impossible {} }`)(render);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "String/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("String__impossible__read<never>"),
        "{params}"
    );
}

#[test]
fn arm_order_does_not_change_record_plan_files() {
    let plans = |arms: &str| {
        generated(&[(
            HOME_PAGE,
            format!(
                "
            export const lookup = iso(`field Root.lookup to Option<String>`)(fetch);
            export const page = iso(`field Root.page {{ match lookup {{ {arms} }} }}`)(read);
            iso(`fn() => page`);
        "
            )
            .as_str(),
        )])
        .into_iter()
        .filter(|(path, _)| path.as_str().contains("/record_plans/"))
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
    let page = "export const Page = iso(`field User.Page { details: { name }, empty: {} }`)(read);";
    let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page].concat().as_str())]);
    let text = without_whitespace(text_at(
        artifacts.as_slice(),
        "User/fields/Page/param_type.ts",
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
        export const Page = iso(`field Root.Page { details: { title } }`)(read);
        iso(`fn() => Page`);
    ";
    let artifacts = generated(&[(HOME_PAGE, page)]);
    let text = without_whitespace(plan_of_loadable(artifacts.as_slice(), "fn() => Page"));
    assert!(
        text.contains(
            "{kind:'ConstructOpaqueField',field:returnData,args:[],data:[{alias:'title'asSelectionName,valueIndex:0,},],}"
        ),
        "{text}"
    );
    assert!(
        text.contains("data:[{alias:'details'asSelectionName,valueIndex:1,},]"),
        "{text}"
    );
}

#[test]
fn a_selection_set_under_a_field_or_a_variant_has_the_same_type() {
    for page in [
        "friend { details: { name } }",
        "spouse { when Some { details: { name } } }",
        "match spouse { Some => { details: { name } }, None => {} }",
    ] {
        let page = format!("export const Page = iso(`field User.Page {{ {page} }}`)(read);");
        let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page.as_str()].concat().as_str())]);
        let text = without_whitespace(text_at(
            artifacts.as_slice(),
            "User/fields/Page/param_type.ts",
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
    export const Page = iso(`field Root.Page { all { edges { node { name } }, raw: edges, cursor } }`)(() => null);
    export const Generic = iso(`field<T> Edge<T>.Generic { node }`)(() => null);
    iso(`fn() => Page`);
";

#[test]
fn a_member_has_its_own_type_in_the_parameter_type() {
    let artifacts = generated(&[(HOME_PAGE, MEMBERS)]);
    let page = without_whitespace(text_at(
        artifacts.as_slice(),
        "Root/fields/Page/param_type.ts",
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
        "Edge/fields/Generic/param_type.ts",
    ));
    assert!(generic.contains("readonlynode:T;"), "{generic}");
}

#[test]
fn the_step_of_a_member_calls_a_function_of_the_runtime() {
    let artifacts = generated(&[(HOME_PAGE, MEMBERS)]);
    let plans = artifacts
        .iter()
        .filter(|(path, _)| path.as_str().contains("record_plans/"))
        .map(|(_, text)| without_whitespace(text))
        .collect::<String>();
    for expected in [
        "{kind:'ConstructField',field:selectMember('cursor'),args:[],data:null,nested:wholeRecord,}",
        "{kind:'ConstructField',field:selectListMember('edges'),args:[],data:null,nested:Edge__record_plan__",
        "{kind:'ConstructField',field:selectMember('node'),args:[],data:null,nested:President__record_plan__",
    ] {
        assert!(plans.contains(expected), "{expected}\n{plans}");
    }
}

#[test]
fn a_loadable_in_a_field_is_a_function_in_the_parameter_type() {
    let page = "
        export const photo = iso(`field User.photo(size: Number)`)(read);
        export const Page = iso(`
            field User.Page {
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
            field<T> Box<T>.Pair(left: T) { fn(right: T) => both<T>(left, right) }
        `)(read);
        export const Generic = iso(`
            field<T> Box<T>.Generic(left: T) {
                fn<U>(right: U) => fn() => both<U>(left, right)
            }
        `)(read);
        export const find = iso(`field User.find<K>(key: K) to Option<K>`)(read);
        export const Plain = iso(`
            field User.Plain { fn<U>(key: U) => find<U>(key) }
        `)(read);
    ";
    let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page].concat().as_str())]);
    for (path, expected) in [
        (
            "User/fields/Page/param_type.ts",
            "readonlydetails:(size:number)=>ItemCleanupPair<{readonlyphoto:User__photo__output_type;}>;readonlyempty:()=>ItemCleanupPair<Record<PropertyKey,never>>;readonlylater:()=>ItemCleanupPair<ReturnType<typeofUser__friend__read<User>>>;readonlyname:()=>ItemCleanupPair<User__name__output_type>;readonlyphoto:(size:number)=>ItemCleanupPair<User__photo__output_type>;readonlywithBraces:()=>ItemCleanupPair<ReturnType<typeofUser__friend__read<{readonlyname:User__name__output_type;readonlyphoto:(size:number,)=>ItemCleanupPair<User__photo__output_type>;}>>>;",
        ),
        (
            "Box/fields/Pair/param_type.ts",
            "readonlyboth:(right:T)=>ItemCleanupPair<Box__both__output_type<T,T>>;",
        ),
        (
            "Box/fields/Generic/param_type.ts",
            "readonlyboth:<U>(right:U,)=>ItemCleanupPair<()=>ItemCleanupPair<Box__both__output_type<T,U>>>;",
        ),
        (
            "User/fields/Plain/param_type.ts",
            "readonlyfind:<U>(key:U,)=>ItemCleanupPair<ReturnType<typeofUser__find__read<U,Option<U>>>>;",
        ),
    ] {
        let text = without_whitespace(text_at(artifacts.as_slice(), path));
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn an_alias_of_a_field_a_selection_set_and_a_loadable_have_different_record_plan_files() {
    let plan_paths = |selection: &str| {
        let page = format!(
            "export const user = iso(`field Root.user to User`)(get); export const Page = iso(`field Root.Page {{ user {{ {selection} }} }}`)(read); iso(`fn() => Page`);"
        );
        let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page.as_str()].concat().as_str())]);
        record_plan_paths(artifacts.as_slice(), "User")
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_ne!(plan_paths("details: name"), plan_paths("details: { name }"));
    assert_ne!(plan_paths("a: { name }"), plan_paths("b: { name }"));
    assert_ne!(plan_paths("a: name"), plan_paths("a: fn() => name"));
}
