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
    export const c = iso(`field Query.c to User`)(() => null);
    export const d = iso(`field Query.d to User @disposable`)(() => null);
    export const Page = iso(`field Query.Page { a, b, c, d }`)(() => null);
    iso(`entrypoint Query.Page`);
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
        .0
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
        (
            "Pet/fields/owner/param_type.ts",
            "from '../../../../pages/Home'",
        ),
        ("iso.ts", "from '../pages/Home'"),
    ] {
        let text = text_at(artifacts.as_slice(), path);
        assert!(text.contains(specifier), "{path}\n{text}");
    }
}

#[test]
fn an_entrypoint_returns_what_a_selection_of_its_field_without_a_selection_set_reads() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            iso(`entrypoint Query.user`);
        ",
    )]);
    let entrypoint = text_at(artifacts.as_slice(), "Query/entrypoints/user/entrypoint.ts");
    assert!(
        entrypoint.contains(
            "import type { Query__user__no_selection_set } from '../../../Query/fields/user/output_type';"
        ),
        "{entrypoint}"
    );
    assert!(
        without_whitespace(entrypoint)
            .contains("asItemCleanupPair<ReturnType<typeofQuery__user__no_selection_set>>;"),
        "{entrypoint}"
    );
    let plan = text_at(
        artifacts.as_slice(),
        "Query/entrypoints/user/execution_plan.ts",
    );
    assert!(plan.contains("selectedWithoutSelectionSet: true"), "{plan}");

    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let page = text_at(artifacts.as_slice(), "Query/entrypoints/Page/entrypoint.ts");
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
        "):IdentityWithInput<Query__a__param>;",
        "):DisposableIdentityWithInput<Query__b__param>;",
        "):<Fextends(input:Query__c__param)=>ConstructedField<typeofUser__entity>,>(field:F)=>F;",
        "):<Fextends(input:Query__d__param,)=>ItemCleanupPair<ConstructedField<typeofUser__entity>>,>(field:F)=>F;",
    ] {
        assert!(iso.contains(return_type), "{return_type}\n{iso}");
    }
}

#[test]
fn target_and_disposability_decide_the_step_kind() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/entrypoints/Page/execution_plan.ts",
    );
    for kind in [
        "'ConstructOpaqueField'",
        "'ConstructDisposableOpaqueField'",
        "'ConstructField'",
        "'ConstructDisposableField'",
    ] {
        assert!(plan.contains(kind), "{kind}\n{plan}");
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
            "constructedField: ReturnType<typeof resolver>,",
        ),
        (
            "Query/fields/d/output_type.ts",
            "constructedField: ReturnType<typeof resolver>[0],",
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
    assert!(iso.contains("User as User__entity"), "{iso}");
    assert!(!iso.contains("Query__entity"), "{iso}");
}

#[test]
fn a_step_of_a_field_with_to_says_how_the_field_is_selected() {
    let artifacts = generated(&[(HOME_PAGE, FOUR_KINDS)]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/entrypoints/Page/execution_plan.ts",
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
            iso(`entrypoint Query.Page`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/entrypoints/Page/execution_plan.ts",
    );
    for expected in [
        "selectedWithoutSelectionSet: true",
        "nested: User__record_plan__",
    ] {
        assert!(plan.contains(expected), "{expected}\n{plan}");
    }
}

fn record_plan_paths(artifacts: &[(ArtifactPath, String)]) -> Vec<&str> {
    artifacts
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| path.contains("/record_plans/"))
        .collect()
}

#[test]
fn two_entrypoints_that_select_the_same_selection_set_share_one_record_plan_file() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const user = iso(`field Query.user to User`)(() => null);
            export const name = iso(`field User.name`)(() => null);
            export const A = iso(`field Query.A { user { name } }`)(() => null);
            export const B = iso(`field Query.B { user { name } }`)(() => null);
            iso(`entrypoint Query.A`);
            iso(`entrypoint Query.B`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice());
    assert_eq!(record_plans.len(), 1, "{record_plans:?}");
    let import = format!(
        "from '../../../{}'",
        record_plans[0].trim_end_matches(".ts")
    );
    for entrypoint in [
        "Query/entrypoints/A/execution_plan.ts",
        "Query/entrypoints/B/execution_plan.ts",
    ] {
        let plan = text_at(artifacts.as_slice(), entrypoint);
        assert!(plan.contains(import.as_str()), "{import}\n{plan}");
    }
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
            iso(`entrypoint Query.Page`);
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
        "Query/entrypoints/Page/execution_plan.ts",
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
            iso(`entrypoint Query.Only`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/entrypoints/Only/execution_plan.ts",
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
            iso(`entrypoint User.Page`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "User/entrypoints/Page/execution_plan.ts",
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
            iso(`entrypoint Query.a`);
        ",
    )]);
    let plan = text_at(
        artifacts.as_slice(),
        "Query/entrypoints/a/execution_plan.ts",
    );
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
fn an_entrypoint_passes_an_empty_list_of_variables() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a`)(() => null);
            iso(`entrypoint Query.a`);
        ",
    )]);
    let entrypoint = text_at(artifacts.as_slice(), "Query/entrypoints/a/entrypoint.ts");
    assert!(
        without_whitespace(entrypoint).contains("executeEntrypoint(executionPlan(),[],record)"),
        "{entrypoint}"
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
        without_whitespace(parameters).contains(
            "exporttypeQuery__a__parameters=readonly[id:typeofID__entity,size:typeofInt__entity,]"
        ),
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

#[test]
fn the_overload_of_a_field_that_passes_a_literal_is_its_identity() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const a = iso(`field Query.a(size: Number, tags: Array<Number>)`)(() => null);
            export const Page = iso(`field Query.Page(n: Number) { a(n, Array[n, 2]) }`)(() => null);
        ",
    )]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    let expected = without_whitespace(
        "MatchesWhitespaceAndString<'field Query.Page', T>,): IdentityWithInput<Query__Page__param>;",
    );
    assert!(iso.contains(expected.as_str()), "{expected}\n{iso}");
}

fn plan_of_page(page: &str) -> String {
    let source = format!(
        "
            export const Query = iso(`entity Query`)<null>();
            export const Int = iso(`entity Int`)<number>();
            iso(`struct Range {{ from: Number }}`);
            iso(`enum Size {{ Compact }}`);
            export const a = iso(`field Query.a(value: Int)`)(() => null);
            export const Page = iso(`{page}`)(() => null);
            iso(`entrypoint Query.Page`);
        "
    );
    let artifacts = generated(&[(HOME_PAGE, source.as_str())]);
    without_whitespace(text_at(
        artifacts.as_slice(),
        "Query/entrypoints/Page/execution_plan.ts",
    ))
}

#[test]
fn a_step_prints_literal_list_and_variable_argument_values() {
    let plan = plan_of_page(
        "field Query.Page(x: Int) { a([true, false, 1, 1.5, [x], \"text\", Range { from: 2 }, Size.Compact]) }",
    );
    for expected in [
        "args:[{kind:'List',value:[{kind:'Literal',value:true",
        "{kind:'Literal',value:false",
        "{kind:'Literal',value:1,}",
        "{kind:'Literal',value:1.5,}",
        "{kind:'List',value:[{kind:'Variable',index:0",
        "{kind:'Literal',value:'text'",
        "{kind:'Object',value:[['kind',{kind:'Literal',value:'Range',},],['from',{kind:'Literal',value:2,},],],}",
        "{kind:'Object',value:[['kind',{kind:'Literal',value:'Size.Compact',},],],}",
    ] {
        assert!(plan.contains(expected), "{expected}\n{plan}");
    }
}

#[test]
fn a_negative_integer_argument_is_printed_with_its_sign() {
    let plan = plan_of_page("field Query.Page { a(-7) }");
    assert!(plan.contains("args:[{kind:'Literal',value:-7"), "{plan}");
}

#[test]
fn negative_zero_is_printed_as_negative_zero() {
    let plan = plan_of_page("field Query.Page { a(-0) }");
    assert!(plan.contains("args:[{kind:'Literal',value:-0"), "{plan}");
}

#[test]
fn an_entrypoint_of_a_field_with_arguments_takes_them_after_the_record() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Int = iso(`entity Int`)<number>();
            export const a = iso(`field Query.a(size: Int)`)(() => null);
            iso(`entrypoint Query.a`);
        ",
    )]);
    let entrypoint = text_at(artifacts.as_slice(), "Query/entrypoints/a/entrypoint.ts");
    assert!(
        without_whitespace(entrypoint).contains(
            "(record:typeofQuery__entity,...parameters:Query__a__parameters)=>executeEntrypoint(executionPlan(),parameters,record)"
        ),
        "{entrypoint}"
    );
}

#[test]
fn an_argument_named_as_a_reserved_word_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const Int = iso(`entity Int`)<number>();
            export const a = iso(`field Query.a(class: Int)`)(() => null);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "`Query.a` declares an argument that cannot label an element of the tuple type of the field's arguments. `class` is a reserved word."
    );
}

#[test]
fn two_selection_sets_that_differ_in_one_argument_value_have_two_record_plan_files() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            export const User = iso(`entity User`)<null>();
            export const Int = iso(`entity Int`)<number>();
            export const user = iso(`field Query.user to User`)(() => null);
            export const name = iso(`field User.name(length: Int)`)(() => null);
            export const A = iso(`field Query.A { user { name(1) } }`)(() => null);
            export const B = iso(`field Query.B { user { name(2) } }`)(() => null);
            iso(`entrypoint Query.A`);
            iso(`entrypoint Query.B`);
        ",
    )]);
    let record_plans = record_plan_paths(artifacts.as_slice());
    assert_eq!(record_plans.len(), 2, "{record_plans:?}");
}

#[test]
fn a_field_whose_parent_has_no_entity_literal_has_no_artifacts() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "export const a = iso(`field Query.a`)(() => null);",
    )]);
    assert!(
        artifacts
            .iter()
            .all(|(path, _)| !path.as_str().starts_with("Query/")),
        "{artifacts:?}"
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
        "The `entity Query` literal is not assigned to an exported const."
    );
}

#[test]
fn a_field_literal_that_is_not_exported_is_an_error() {
    let db = project(&[(
        HOME_PAGE,
        "
            export const Query = iso(`entity Query`)<null>();
            iso(`field Query.Only`)(() => null);
            iso(`entrypoint Query.Only`);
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
            iso(`entrypoint Query.Only`);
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
            iso(`entrypoint Query.Only`);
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
            iso(`entrypoint Query.Page`);
        ",
    )]);
    assert_eq!(
        error_message(db.reference()),
        "A selection in the selection set of `Query.Page` does not resolve to a field."
    );
}

const DECLARATIONS: &str = "
    iso(`struct Cursor(String)`);
    iso(`struct Range { from: Number, to: Number }`);
    iso(`enum Size { Compact, Full }`);
    export const Clock = iso(`entity Clock`)<number>();
    export const Root = iso(`entity Root`)<null>();
    export const paint = iso(`field Root.paint(size: Size) to Cursor`)(() => null);
";

#[test]
fn types_ts_declares_an_alias_for_each_declared_entity_and_each_built_in_enum() {
    let artifacts = generated(&[(HOME_PAGE, DECLARATIONS)]);
    let types = without_whitespace(text_at(artifacts.as_slice(), "types.ts"));
    for alias in [
        "importtype{nominal}from'@isograph/runtime';",
        "importtype{ClockasClock__entity,RootasRoot__entity}from'../HomePage';",
        "exporttypeClock=typeofClock__entity;",
        "exporttypeCursor=string&{readonly[nominal]:readonly['Cursor'];};",
        "exporttypeRange={readonlykind:'Range';readonlyfrom:number;readonlyto:number;}&{readonly[nominal]:readonly['Range'];};",
        "exporttypeSize={readonlykind:'Size.Compact';}|{readonlykind:'Size.Full';};",
        "exporttypeOption<T>=&({readonlykind:'Option.Some';readonlyvalue:T;}|{readonlykind:'Option.None';})&{readonly[nominal]:readonly['Option',(value:T)=>T];};",
        "exporttypeResult<T,E>=",
        "exporttypeNever={readonlykind:'Never';readonlyvalue:never;};",
    ] {
        assert!(types.contains(alias), "{alias}\n{types}");
    }
}

#[test]
fn a_struct_or_enum_literal_has_an_overload_that_returns_void() {
    let artifacts = generated(&[(HOME_PAGE, DECLARATIONS)]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    for literal in ["'structCursor'", "'structRange'", "'enumSize'"] {
        assert!(
            iso.contains(format!("MatchesWhitespaceAndString<{literal},T>,):void;").as_str()),
            "{literal}\n{iso}"
        );
    }
}

#[test]
fn a_parameter_and_a_record_type_name_the_alias_from_types_ts() {
    let artifacts = generated(&[(HOME_PAGE, DECLARATIONS)]);
    let parameters = text_at(artifacts.as_slice(), "Root/fields/paint/parameters_type.ts");
    assert!(
        parameters.contains("import type { Size } from '../../../types';"),
        "{parameters}"
    );
    assert!(parameters.contains("readonly [size: Size]"), "{parameters}");
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(iso.contains("importtype{Cursor}from'./types';"), "{iso}");
    assert!(
        iso.contains("(input:Root__paint__param)=>ConstructedField<Cursor>"),
        "{iso}"
    );
}

#[test]
fn the_self_of_a_field_on_a_built_in_type_is_its_typescript_type() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "export const uppercase = iso(`field String.uppercase to String`)(() => null);",
    )]);
    let param = text_at(
        artifacts.as_slice(),
        "String/fields/uppercase/param_type.ts",
    );
    assert!(param.contains("readonly self: string;"), "{param}");
    assert!(!param.contains("import"), "{param}");
}

#[test]
fn a_parameter_type_and_a_record_type_with_type_arguments_convert_with_their_arguments() {
    let artifacts = generated(&[(
        HOME_PAGE,
        "
            iso(`struct Cursor(String)`);
            export const Root = iso(`entity Root`)<null>();
            export const pages = iso(`field Root.pages(after: Option<Cursor>) to Array<Cursor>`)(() => null);
        ",
    )]);
    let parameters = without_whitespace(text_at(
        artifacts.as_slice(),
        "Root/fields/pages/parameters_type.ts",
    ));
    assert!(
        parameters.contains("exporttypeRoot__pages__parameters=readonly[after:Option<Cursor>]"),
        "{parameters}"
    );
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(
        iso.contains("(input:Root__pages__param,)=>ConstructedField<ReadonlyArray<Cursor>>"),
        "{iso}"
    );
}

const OPTION_FIELDS: &str = "
    iso(`struct Cursor(String)`);
    iso(`struct Range { from: Number, to: Number }`);
    iso(`struct Page<T> { items: Array<T> }`);
    export const Root = iso(`entity Root`)<null>();
    export const afterCursor = iso(`field Option<Cursor>.after`)(() => null);
    export const afterRange = iso(`field Option<Range>.after`)(() => null);
    export const page = iso(`field Root.page to Page<Number>`)(() => null);
    export const sum = iso(`field Page<Number>.sum`)(() => null);
    export const Home = iso(`field Root.Home { page { sum } }`)(() => null);
    iso(`entrypoint Root.Home`);
";

#[test]
fn a_field_on_a_specific_parent_has_the_encoded_arguments_in_its_folder_and_names() {
    let artifacts = generated(&[(HOME_PAGE, OPTION_FIELDS)]);
    for (folder, name) in [
        ("Option/fields/after$Cursor", "Option__after$Cursor__param"),
        ("Option/fields/after$Range", "Option__after$Range__param"),
        ("Page/fields/sum$Number", "Page__sum$Number__param"),
    ] {
        let param = without_whitespace(text_at(
            artifacts.as_slice(),
            format!("{folder}/param_type.ts").as_str(),
        ));
        assert!(
            param.contains(format!("exporttype{name}=").as_str()),
            "{param}"
        );
    }
}

#[test]
fn the_overload_of_a_field_is_keyed_by_its_header_with_the_parents_type_arguments() {
    let artifacts = generated(&[(HOME_PAGE, OPTION_FIELDS)]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    for header in [
        "fieldOption<Cursor>.after",
        "fieldOption<Range>.after",
        "fieldPage<Number>.sum",
    ] {
        assert!(
            iso.contains(format!("MatchesWhitespaceAndString<'{header}',T>").as_str()),
            "{iso}"
        );
    }
}

#[test]
fn a_selection_reads_the_field_whose_parent_its_record_matches() {
    let artifacts = generated(&[(HOME_PAGE, OPTION_FIELDS)]);
    let home = without_whitespace(text_at(
        artifacts.as_slice(),
        "Root/fields/Home/param_type.ts",
    ));
    assert!(
        home.contains("importtype{Page__sum$Number__output_type}from'../../../Page/fields/sum$Number/output_type';"),
        "{home}"
    );
}

const GENERIC_FIELDS: &str = "
    iso(`struct Page<T> { items: Array<T> }`);
    export const Root = iso(`entity Root`)<null>();
    export const page = iso(`field Root.page to Page<Number>`)(() => null);
    export const first = iso(`field<T> Page<T>.first to Option<T>`)(() => null);
    export const count = iso(`field<T> Page<T>.count`)(() => null);
    export const wrap = iso(`field<T> T.wrap to T`)(() => null);
    export const isSome = iso(`field<T> Option<T>.isSome`)(() => null);
    export const Home = iso(`field Root.Home { page { first { isSome }, count, wrap { count } } }`)(() => null);
    iso(`entrypoint Root.Home`);
    iso(`entrypoint Page<Number>.count`);
";

#[test]
fn each_type_of_a_generic_field_is_generic_over_its_type_parameters() {
    let artifacts = generated(&[(HOME_PAGE, GENERIC_FIELDS)]);
    let param = without_whitespace(text_at(
        artifacts.as_slice(),
        "Page/fields/first/param_type.ts",
    ));
    assert!(
        param.contains("exporttypePage__first__param<T>={readonlydata:null;readonlyparameters:readonly[];readonlyself:Page<T>;};"),
        "{param}"
    );
    let output = without_whitespace(text_at(
        artifacts.as_slice(),
        "Page/fields/first/output_type.ts",
    ));
    assert!(
        output.contains("exportdeclarefunctionPage__first__read<T,TReadextendsobject>(constructedField:ReturnType<typeofresolver<T>>,):ReturnType<typeofconstructedField.readerSelectionSet<unknown,TRead>>;"),
        "{output}"
    );
    let count = without_whitespace(text_at(
        artifacts.as_slice(),
        "Page/fields/count/output_type.ts",
    ));
    assert!(
        count.contains("exporttypePage__count__output_type<T>=ReturnType<typeofresolver<T>>;"),
        "{count}"
    );
}

#[test]
fn the_overload_of_a_generic_field_takes_a_generic_function() {
    let artifacts = generated(&[(HOME_PAGE, GENERIC_FIELDS)]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    for overload in [
        "MatchesWhitespaceAndString<'field<T>Page<T>.first',T>,):<Fextends<T>(input:Page__first__param<T>)=>ConstructedField<Option<T>>>(field:F,)=>F;",
        "MatchesWhitespaceAndString<'field<T>Page<T>.count',T>,):<Fextends<T>(input:Page__count__param<T>)=>unknown>(field:F)=>F;",
    ] {
        assert!(iso.contains(overload), "{overload}\n{iso}");
    }
}

#[test]
fn a_selection_of_a_generic_field_applies_its_types_to_the_type_arguments_of_the_selection() {
    let artifacts = generated(&[(HOME_PAGE, GENERIC_FIELDS)]);
    let home = without_whitespace(text_at(
        artifacts.as_slice(),
        "Root/fields/Home/param_type.ts",
    ));
    for read in [
        "readonlycount:Page__count__output_type<number>;",
        "typeofPage__first__read<number,{readonlyisSome:Option__isSome__output_type<number>;}>",
        "typeof$any__wrap__read<Page<number>,{readonlycount:Page__count__output_type<number>;}>",
    ] {
        assert!(home.contains(read), "{read}\n{home}");
    }
}

#[test]
fn an_entrypoint_with_type_arguments_has_them_in_its_folder() {
    let artifacts = generated(&[(HOME_PAGE, GENERIC_FIELDS)]);
    let entrypoint = without_whitespace(text_at(
        artifacts.as_slice(),
        "Page/entrypoints/count$Number/entrypoint.ts",
    ));
    assert!(
        entrypoint.contains("(record:Page<number>)=>executeEntrypoint(executionPlan(),[],record)asItemCleanupPair<Page__count__output_type<number>>;"),
        "{entrypoint}"
    );
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(
        iso.contains("MatchesWhitespaceAndString<'entrypointPage<Number>.count',T>,):typeofentrypoint_Page__count$Number;"),
        "{iso}"
    );
}

#[test]
fn the_record_plan_under_a_field_to_a_type_parameter_is_in_the_folder_of_every_type() {
    let artifacts = generated(&[(HOME_PAGE, GENERIC_FIELDS)]);
    assert!(
        record_plan_paths(artifacts.as_slice())
            .iter()
            .any(|path| path.starts_with("$any/record_plans/")),
        "{:?}",
        record_plan_paths(artifacts.as_slice())
    );
}
