use common_lang_types::RelativePathToArtifactFolder;
use intern::string_key::Intern;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, CompilerConfig, FileMembership, HostLanguage,
    IncludeFile, IsographDb,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;

struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

const CLIENT: ClientId = ClientId(1);

const HOME_PAGE: &str = "src/HomePage.tsx";

const SOURCE_FILE: FileMembership = FileMembership {
    source_file: IncludeFile::Include,
};

const FOUR_KINDS: &str = "
    export const Query = iso(`entity Query`)<null>();
    export const User = iso(`entity User`)<null>();
    export const a = iso(`field Query.a`)(() => null);
    export const b = iso(`field Query.b @disposable`)(() => null);
    export const c = iso(`field Query.c to Array<User>`)(() => null);
    export const d = iso(`field Query.d to User @disposable`)(() => null);
    export const Page = iso(`field Query.Page { a, b, c, d }`)(() => null);
    iso(`loadable Query.Page`);
";

fn sources(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    for (path, contents) in files {
        db.insert_disk_file(
            path.intern().to(),
            SOURCE_FILE,
            contents.dereference().to_owned(),
        );
    }
    db
}

fn project(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = sources(files);
    db.set(CompilerConfig {
        source_files: "src/**".to_owned().wrap_vec(),
        artifact_folder: "src/__isograph"
            .intern()
            .to::<RelativePathToArtifactFolder>()
            .wrap_some(),
    });
    db
}

fn generated(files: &[(&str, &str)]) -> Vec<(ArtifactPath, String)> {
    let db = project(files);
    TypeScriptHostLanguage::generate_artifacts(db.reference(), CLIENT)
        .expect("the test's project prints")
        .into_iter()
        .cloned()
        .collect()
}

fn error_message(db: &IsographDb<TestProfile>) -> String {
    TypeScriptHostLanguage::generate_artifacts(db, CLIENT)
        .expect_err("the test's project does not print")
        .message
}

fn text_at<'a>(artifacts: &'a [(ArtifactPath, String)], path: &str) -> &'a str {
    artifacts
        .iter()
        .find(|(artifact_path, _)| artifact_path.as_str() == path)
        .map(|(_, text)| text.as_str())
        .expect("the test generated this artifact")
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
            iso(`struct Book__Record { title: String }`);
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
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            iso(`loadable Query.user`);
        ",
    )]);
    let loadable = text_at(artifacts.as_slice(), "Query/loadables/user/loadable.ts");
    assert!(
        loadable.contains(
            "import type { Query__user__no_selection_set } from '../../../Query/fields/user/output_type';"
        ),
        "{loadable}"
    );
    assert!(
        without_whitespace(loadable)
            .contains("asItemCleanupPair<ReturnType<typeofQuery__user__no_selection_set>>;"),
        "{loadable}"
    );
    let plan = text_at(
        artifacts.as_slice(),
        "Query/loadables/user/execution_plan.ts",
    );
    assert!(plan.contains("selectedWithoutSelectionSet: true"), "{plan}");

    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let page = text_at(artifacts.as_slice(), "Query/loadables/Page/loadable.ts");
    assert!(
        without_whitespace(page).contains("asItemCleanupPair<Query__Page__output_type>;"),
        "{page}"
    );
}

#[test]
fn target_and_disposability_decide_what_the_overload_of_a_field_returns() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    for return_type in [
        "): IdentityWithInput<Query__a__param>;",
        "): DisposableIdentityWithInput<Query__b__param>;",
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
    let plan = without_whitespace(text_at(
        artifacts.as_slice(),
        "Query/loadables/Page/execution_plan.ts",
    ));
    for step in [
        "kind:'ConstructOpaqueField',field:Query__a__resolver,",
        "kind:'ConstructDisposableOpaqueField',field:Query__b__resolver,",
        "kind:'ConstructField',field:Query__c__resolver,",
        "kind:'ConstructDisposableField',field:Query__d__resolver,",
    ] {
        assert!(plan.contains(step), "{step}\n{plan}");
    }
}

#[test]
fn the_output_type_of_a_disposable_field_is_the_first_element_of_what_its_function_returns() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    for (path, returned) in [
        (
            "Query/fields/a/output_type.ts",
            "ReturnType<typeof resolver>;",
        ),
        (
            "Query/fields/b/output_type.ts",
            "ReturnType<typeof resolver>[0];",
        ),
        (
            "Query/fields/c/output_type.ts",
            "ReturnType<typeof resolver>,",
        ),
        (
            "Query/fields/d/output_type.ts",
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
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
            export const b = iso(`field Query.b {}`)(() => null);
        ",
    )]);
    assert!(
        text_at(artifacts.as_slice(), "Query/fields/a/param_type.ts")
            .contains("readonly data: null;")
    );
    assert!(
        text_at(artifacts.as_slice(), "Query/fields/b/param_type.ts")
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
    let plan = text_at(
        artifacts.as_slice(),
        "Query/loadables/Page/execution_plan.ts",
    );
    assert!(plan.contains("selectedWithoutSelectionSet: true"), "{plan}");
    assert!(plan.contains("nested: null"), "{plan}");
    assert!(!plan.contains("selectionSets"), "{plan}");

    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            export const Page = iso(`field Query.Page { user, name: user { name } }`)(() => null);
            export const Nested = iso(`field Query.Nested { user { name } }`)(() => null);
            iso(`loadable Query.Page`);
            iso(`loadable Query.Nested`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/loadables/Page/execution_plan.ts",
    );
    for expected in [
        "selectedWithoutSelectionSet: true",
        "nested: User__record_plan__",
    ] {
        assert!(plan.contains(expected), "{expected}\n{plan}");
    }

    let nested = text_at(
        artifacts.as_slice(),
        "Query/loadables/Nested/execution_plan.ts",
    );
    assert!(
        nested.contains("selectedWithoutSelectionSet: false"),
        "{nested}"
    );
}

fn record_plan_paths(artifacts: &[(ArtifactPath, String)]) -> Vec<&str> {
    artifacts
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| path.contains("/record_plans/"))
        .collect()
}

#[test]
fn two_loadables_that_select_the_same_selection_set_share_one_record_plan_file() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            export const A = iso(`field Query.A { user { name } }`)(() => null);
            export const B = iso(`field Query.B { user { name } }`)(() => null);
            iso(`loadable Query.A`);
            iso(`loadable Query.B`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice());
    assert_eq!(record_plans.len(), 1, "{record_plans:?}");
    let import = format!(
        "from '../../../{}'",
        record_plans[0].trim_end_matches(".ts")
    );
    for loadable in [
        "Query/loadables/A/execution_plan.ts",
        "Query/loadables/B/execution_plan.ts",
    ] {
        let plan = text_at(artifacts.as_slice(), loadable);
        assert!(plan.contains(import.as_str()), "{import}\n{plan}");
    }
}

#[test]
fn a_unit_variant_dispatches_by_qualified_tag_and_has_a_nullable_empty_reader() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
        iso(`enum Mode { Off }`);
        export const page = iso(`field Mode.page { hidden: as Off {} }`)(read);
        iso(`loadable Mode.page`);
    ",
    )]);
    let plan = without_whitespace(text_at(
        artifacts.as_slice(),
        "Mode/loadables/page/execution_plan.ts",
    ));
    assert!(
        plan.contains("import{selectVariant}from'@isograph/runtime'"),
        "{plan}"
    );
    assert!(plan.contains("field:selectVariant('Mode.Off')"), "{plan}");
    let records = record_plan_paths(artifacts.as_slice());
    let reader = without_whitespace(text_at(artifacts.as_slice(), records[0]));
    assert!(reader.contains("readFields([])"), "{reader}");
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "Mode/fields/page/param_type.ts",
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
        export const page = iso(`field Mode.page { active: as On { label } }`)(read);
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
        export const get = iso(`field String.get<T> to Option<T>`)(getRecord);
        export const a = iso(`field String.a { get<Number> { as Some {} } }`)(read);
        export const b = iso(`field String.b { get<String> { as Some {} } }`)(read);
        iso(`loadable String.a`);
        iso(`loadable String.b`);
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
            export const start = iso(`field Boolean.start to String`)(go);
            export const source = iso(`field String.source<T> to T`)(get);
            export const a = iso(`field Boolean.a { start { source<Number> {} } }`)(read);
            export const b = iso(`field Boolean.b { start { source<Boolean> {} } }`)(read);
            iso(`loadable Boolean.a`);
            iso(`loadable Boolean.b`);
        ",
    )]);
    let paths = record_plan_paths(artifacts.as_slice());
    let mut parents = paths.iter().filter(|path| path.starts_with("String/"));
    let first = parents.next().expect("the first page selects start");
    let second = parents.next().expect("the second page selects start");
    assert_ne!(first, second);
}

#[test]
fn the_record_plan_file_of_a_field_that_selects_itself_imports_its_own_default_export() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            export const bestFriend = iso(`field User.bestFriend to User`)(() => null);
            export const Card = iso(`field User.Card { bestFriend { Card } }`)(() => null);
            export const Page = iso(`field Query.Page { user { Card } }`)(() => null);
            iso(`loadable Query.Page`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice());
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
fn a_program_without_a_nested_selection_set_has_no_record_plan_file() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    assert_eq!(record_plan_paths(artifacts.as_slice()), Vec::<&str>::new());
}

#[test]
fn a_plan_has_no_comments() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/loadables/Page/execution_plan.ts",
    );
    assert!(!plan.contains("//"), "{plan}");
}

#[test]
fn a_plan_without_a_selection_does_not_import_selection_name() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Only = iso(`field Query.Only`)(() => null);
            iso(`loadable Query.Only`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/loadables/Only/execution_plan.ts",
    );
    assert!(!plan.contains("SelectionName"), "{plan}");
    assert!(
        plan.contains("import type { ExecutionPlan } from '@isograph/runtime';"),
        "{plan}"
    );
}

#[test]
fn specifiers_keep_byte_order_by_local_name() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const User = iso(`entity User`)<null>();
            export const bestFriend = iso(`field User.bestFriend`)(() => null);
            export const bestFriendId = iso(`field User.bestFriendId`)(() => null);
            export const Page = iso(`field User.Page { bestFriend, bestFriendId }`)(() => null);
            iso(`loadable User.Page`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "User/loadables/Page/execution_plan.ts",
    );
    assert!(
        position(plan, "bestFriendId as User__bestFriendId__resolver")
            < position(plan, "bestFriend as User__bestFriend__resolver"),
        "{plan}"
    );
}

#[test]
fn a_named_import_whose_imported_name_is_its_local_name_has_no_as() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const resolver = iso(`field Query.a`)(() => null);
        ",
    )]);
    let output_type = text_at(artifacts.as_slice(), "Query/fields/a/output_type.ts");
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
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
            iso(`loadable Query.a`);
        ",
    )]);
    let plan = text_at(artifacts.as_slice(), "Query/loadables/a/execution_plan.ts");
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
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
            export const B = iso(`field Query.B`)(() => null);
            export const Page = iso(`field Query.Page { a, B }`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "Query/fields/Page/param_type.ts");
    assert!(
        without_whitespace(param_type).contains(
            "readonlydata:{readonlyB:Query__B__output_type;readonlya:Query__a__output_type;};"
        ),
        "{param_type}"
    );
}

#[test]
fn a_selection_set_with_one_selection_is_an_object_type_with_one_member() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
            export const Page = iso(`field Query.Page { a }`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "Query/fields/Page/param_type.ts");
    assert!(
        without_whitespace(param_type).contains("readonlydata:{readonlya:Query__a__output_type;};"),
        "{param_type}"
    );
}

#[test]
fn the_input_of_a_field_without_arguments_has_an_empty_tuple_of_parameters() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
        ",
    )]);
    let param_type = text_at(artifacts.as_slice(), "Query/fields/a/param_type.ts");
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
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
            iso(`loadable Query.a`);
        ",
    )]);
    let loadable = text_at(artifacts.as_slice(), "Query/loadables/a/loadable.ts");
    assert!(
        without_whitespace(loadable).contains("executeLoadable(executionPlan(),[],record)"),
        "{loadable}"
    );
}

const ARGUMENTS: &str = "
    export const Query = iso(`entity Query`)<null>();
    export const User = iso(`entity User`)<null>();
    export const Int = iso(`entity Int`)<number>();
    export const ID = iso(`entity ID`)<string>();
    export const a = iso(`field Query.a(id: ID, size: Int)`)(() => null);
    export const c = iso(`field Query.c(id: Int) to User`)(() => null);
    export const plain = iso(`field Query.plain`)(() => null);
";

#[test]
fn parameters_type_ts_holds_one_labelled_member_for_each_argument_definition() {
    let artifacts = generated(&[(HOME_PAGE, ARGUMENTS)]);
    let parameters = text_at(artifacts.as_slice(), "Query/fields/a/parameters_type.ts");
    assert!(
        without_whitespace(parameters)
            .contains("exporttypeQuery__a__parameters=readonly[id:ID,size:Int]"),
        "{parameters}"
    );
    assert!(
        artifacts
            .iter()
            .all(|(path, _)| path.as_str() != "Query/fields/plain/parameters_type.ts")
    );
}

#[test]
fn the_input_of_a_field_with_arguments_has_their_tuple_type_as_parameters() {
    let artifacts = generated(&[(HOME_PAGE, ARGUMENTS)]);
    let param_type = text_at(artifacts.as_slice(), "Query/fields/a/param_type.ts");
    assert!(
        without_whitespace(param_type).contains("readonlyparameters:Query__a__parameters;"),
        "{param_type}"
    );
}

fn plan_of_page(parameters: &str, page: &str) -> String {
    let source = format!(
        "
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a({parameters})`)(() => null);
            export const Page = iso(`{page}`)(() => null);
            iso(`loadable Query.Page`);
        "
    );
    let artifacts = generated(&[(HOME_PAGE, source.as_str())]);
    without_whitespace(text_at(
        artifacts.as_slice(),
        "Query/loadables/Page/execution_plan.ts",
    ))
}

#[test]
fn a_step_prints_literal_list_and_variable_argument_values() {
    let plan = plan_of_page(
        "b: Boolean, f: Boolean, i: Number, l: Array<Number>, s: String",
        "field Query.Page(x: Number) { a(true, false, 1, [x], \"text\") }",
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
    let plan = plan_of_page("value: Number", "field Query.Page { a(-7) }");
    assert!(plan.contains("args:[{kind:'Literal',value:-7"), "{plan}");
}

#[test]
fn negative_zero_is_printed_as_negative_zero() {
    let plan = plan_of_page("value: Number", "field Query.Page { a(-0) }");
    assert!(plan.contains("args:[{kind:'Literal',value:-0"), "{plan}");
}

#[test]
fn a_loadable_of_a_field_with_arguments_takes_them_after_the_record() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Int = iso(`entity Int`)<number>();
            export const a = iso(`field Query.a(size: Int)`)(() => null);
            iso(`loadable Query.a`);
        ",
    )]);
    let loadable = text_at(artifacts.as_slice(), "Query/loadables/a/loadable.ts");
    assert!(
        without_whitespace(loadable).contains(
            "(record:Query,...parameters:Query__a__parameters)=>executeLoadable(executionPlan(),parameters,record)"
        ),
        "{loadable}"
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
fn a_generic_loadable_uses_the_record_arguments_before_the_field_arguments() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const pair = iso(`field<T> Array<T>.pair<U>(value: U)`)(f);
            iso(`loadable Array<Option<Number>>.pair<String>`);
        ",
    )]);
    let loadable = text_at(
        artifacts.as_slice(),
        "Array/loadables/pair$Option$Number$String/loadable.ts",
    );
    assert!(
        without_whitespace(loadable).contains("Array__pair__parameters<Option<number>,string>")
    );
}

#[test]
fn reserved_argument_names_get_escaped_tuple_labels() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a(class: Number, string: String)`)(() => null);
        ",
    )]);
    let parameters = text_at(artifacts.as_slice(), "Query/fields/a/parameters_type.ts");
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
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            export const name = iso(`field User.name(length: Number)`)(() => null);
            export const A = iso(`field Query.A { user { name(1) } }`)(() => null);
            export const B = iso(`field Query.B { user { name(2) } }`)(() => null);
            iso(`loadable Query.A`);
            iso(`loadable Query.B`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice());
    assert_eq!(record_plans.len(), 2, "{record_plans:?}");
}

#[test]
fn a_field_whose_parent_has_no_entity_literal_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "export const a = iso(`field Query.a`)(() => null);",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "Entity `Query` is not defined."
    );
}

#[test]
fn an_entity_literal_that_is_not_exported_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "The declaration of `Query` has an error."
    );
}

#[test]
fn a_field_literal_that_is_not_exported_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            iso(`field Query.Only`)(() => null);
            iso(`loadable Query.Only`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "The `field Query.Only` literal is not assigned to an exported const."
    );
}

#[test]
fn a_database_without_a_config_or_without_an_artifact_folder_is_an_error() {
    let files = [(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Only = iso(`field Query.Only`)(() => null);
            iso(`loadable Query.Only`);
        ",
    )];
    let mut db = sources(files.as_slice());
    assert_eq!(error_message(db.reference()), "The database has no config.");
    db.set(CompilerConfig {
        source_files: "src/**".to_owned().wrap_vec(),
        artifact_folder: None,
    });
    assert_eq!(
        error_message(db.reference()),
        "The config has no `output_directory`."
    );
}

#[test]
fn a_source_file_with_no_path_from_the_artifact_folder_is_an_error() {
    let files = [(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Only = iso(`field Query.Only`)(() => null);
            iso(`loadable Query.Only`);
        ",
    )];
    let mut db = sources(files.as_slice());
    db.set(CompilerConfig {
        source_files: "src/**".to_owned().wrap_vec(),
        artifact_folder: "../generated"
            .intern()
            .to::<RelativePathToArtifactFolder>()
            .wrap_some(),
    });
    assert_eq!(
        error_message(db.reference()),
        "The source file `src/HomePage.tsx` has no relative path from the artifact folder `../generated`."
    );
}

#[test]
fn a_field_that_selects_a_field_that_is_not_defined_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Page = iso(`field Query.Page { nope }`)(() => null);
            iso(`loadable Query.Page`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "Field `Query.nope` is not defined."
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
        export const lookup = iso(`field String.lookup to Option<Result<String, Number>>`)(fetch);
        export const label = iso(`field String.label`)(read);
        export const page = iso(`field String.page {
            owner: match lookup {
                Some => match { Ok => { label }, Err => {} }
                None => {}
            }
        }`)(render);
        iso(`loadable String.page`);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "String/fields/page/param_type.ts",
    ));
    assert!(
        params.contains("readonlyowner:ReturnType<typeofString__lookup__read<"),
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
        export const event = iso(`field String.event to Event`)(fetch);
        export const describe = iso(`field<T> T.describe`)(read);
        export const page = iso(`field String.page {
            match event { Closed => {}, _ => { describe } }
        }`)(render);
        iso(`loadable String.page`);
        ",
    )]);
    let params = without_whitespace(text_at(
        artifacts.as_slice(),
        "String/fields/page/param_type.ts",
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
            export const lookup = iso(`field String.lookup to Option<String>`)(fetch);
            export const page = iso(`field String.page {{ match lookup {{ {arms} }} }}`)(read);
            iso(`loadable String.page`);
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
        export const Page = iso(`field User.Page { details: { name } }`)(read);
        iso(`loadable User.Page`);
    ";
    let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page].concat().as_str())]);
    let text = without_whitespace(text_at(
        artifacts.as_slice(),
        "User/loadables/Page/execution_plan.ts",
    ));
    assert!(
        text.contains(
            "{kind:'ConstructOpaqueField',field:returnData,args:[],data:[{alias:'name'asSelectionName,valueIndex:0,},],}"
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
        "spouse { as Some { details: { name } } }",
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

#[test]
fn an_alias_of_a_field_and_of_a_selection_set_have_different_record_plan_files() {
    let plan_paths = |selection: &str| {
        let page = format!(
            "export const Page = iso(`field User.Page {{ friend {{ {selection} }} }}`)(read); iso(`loadable User.Page`);"
        );
        let artifacts = generated(&[(HOME_PAGE, [PEOPLE, page.as_str()].concat().as_str())]);
        record_plan_paths(artifacts.as_slice())
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_ne!(plan_paths("details: name"), plan_paths("details: { name }"));
    assert_ne!(plan_paths("a: { name }"), plan_paths("b: { name }"));
}
