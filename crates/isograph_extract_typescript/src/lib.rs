mod formatting;

use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText, SelectionName, VariableName};
use intern::Lookup;
use iso_calls::ISO;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityNameAndSelectableName, ExtractedIsoLiterals,
    FileSpan, HostLanguage, IncludeFile, IsoLiteral, IsoLiteralExtraction, IsoLiteralStartIndex,
    IsographDb, LiteralSpan, ReaderLoadable,
};
use isograph_parser::{
    IsoLiteralItem, IsoLiteralParse, IsographResolutionNode as Node, ParsedIsoLiteral,
};
use prelude::Postfix;
pub use typescript_artifacts::{LiteralArgument, LiteralExport, TypeScriptLiteralContext};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptHostLanguage;

impl HostLanguage for TypeScriptHostLanguage {
    type LiteralContext = TypeScriptLiteralContext;

    const MARKDOWN_LANGUAGE: &'static str = "ts";

    fn extract_iso_literals_from_text(path: &Path, contents: &str) -> ExtractedIsoLiterals<Self> {
        let mut literals = Vec::new();
        let mut errors = Vec::new();
        let mut collect = |span: FileSpan, context: TypeScriptLiteralContext| {
            let range = span.0.as_usize_range();
            literals.push(IsoLiteralExtraction {
                iso_literal_start_index: IsoLiteralStartIndex(range.start),
                literal: IsoLiteral {
                    iso_literal_text: contents[range].to_owned(),
                    context: context.wrap_some(),
                },
            });
        };
        let parsed = formatting::visit_iso_calls(path, contents, |call| match call {
            Ok((span, context)) => collect(span, context),
            Err(error) => errors.push(error),
        });
        if let Err(error) = parsed {
            errors.push(error);
            formatting::recover_iso_calls(path, contents, |span| {
                collect(span, TypeScriptLiteralContext::Unknown);
            });
        }
        literals.sort_unstable_by_key(|literal| literal.iso_literal_start_index.0);
        (literals, errors)
    }

    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> Result<Vec<FileSpan>, Diagnostic<FileSpan>> {
        let mut spans = Vec::new();
        formatting::visit_iso_calls(path, contents, |call| {
            if let Ok((span, _)) = call {
                spans.push(span);
            }
        })?;
        spans.sort_unstable_by_key(|span| span.0.start);
        spans.wrap_ok()
    }

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>> {
        typescript_artifacts::generate_artifacts(db, client)
    }

    fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        loadable: &ReaderLoadable<VariableName>,
    ) -> DiagnosticResult<String> {
        typescript_artifacts::loadable_function_type_text(db, client, loadable)
    }

    fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath> {
        typescript_artifacts::loadable_path(text)
    }

    fn should_include_source_file(relative_path: &Path) -> IncludeFile {
        match relative_path.extension().and_then(|e| e.to_str()) {
            Some("ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs") => {
                IncludeFile::Include
            }
            _ => IncludeFile::Skip,
        }
    }

    fn new_field(field: EntityNameAndSelectableName, declaration: &str) -> String {
        format!(
            "export const {}__{} = {ISO}(`\n  {declaration}\n`)(() => {{\n  return null;\n}});",
            field.parent_entity_name, field.selectable_name
        )
    }

    fn literal_errors(
        literal: &IsoLiteral<Self::LiteralContext>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<Diagnostic<LiteralSpan>> {
        let mut errors = Vec::new();
        parsed.for_each_path(|path| {
            if let Node::AliasedSelection(selection) = path.item
                && let Some(name) = selection.inner.response_name()
                && let Some(message) = output_name_error(name.item.0)
            {
                errors.push(Diagnostic::new(message, LiteralSpan(name.location)));
            }
        });
        let Some(context) = literal.context else {
            return errors;
        };
        match parsed.item.as_ref().map(item_of) {
            Ok(IsoLiteralItem::Selectable(selectable)) => {
                if let TypeScriptLiteralContext::NotExported = context {
                    errors.push(Diagnostic::new(
                        format!(
                            "This isograph field literal must be exported, for example as `export const {}`",
                            selectable.name.item
                        ),
                        LiteralSpan(selectable.name.location),
                    ));
                }
            }
            Ok(IsoLiteralItem::Entity(entity)) => {
                if entity.body.is_none()
                    && let TypeScriptLiteralContext::NotExported = context
                {
                    errors.push(Diagnostic::new(
                        format!(
                            "This isograph entity literal must be exported, for example as `export const {}`",
                            entity.name.item
                        ),
                        LiteralSpan(entity.name.location),
                    ));
                }
            }
            Ok(IsoLiteralItem::Loadable(_)) | Err(_) => {}
        }
        errors
    }
}

fn output_name_error(name: SelectionName) -> Option<&'static str> {
    match name.lookup() {
        "__proto__" => {
            "TypeScript selections cannot use `__proto__` as an output name. Use a different alias."
                .wrap_some()
        }
        "then" => {
            "TypeScript selections cannot use `then` as an output name. When a promise resolves to an object with a function named `then`, JavaScript calls that function, and the promise may never resolve. Use a different alias."
                .wrap_some()
        }
        _ => None,
    }
}

fn item_of(parse: &span::WithSpan<IsoLiteralParse>) -> &IsoLiteralItem {
    parse.item.item.item.reference()
}

#[cfg(test)]
fn context(extraction: &IsoLiteralExtraction<TypeScriptHostLanguage>) -> TypeScriptLiteralContext {
    extraction
        .literal
        .context
        .expect("the fixture embeds an iso call")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use intern::string_key::Intern;
    use isograph_compiler::{FileSpan, HostLanguage, IsoLiteralExtraction, IsoLiteralStartIndex};
    use prelude::Postfix;

    use super::{LiteralArgument, LiteralExport, TypeScriptHostLanguage, TypeScriptLiteralContext};

    fn extract(source: &str) -> Vec<IsoLiteralExtraction<TypeScriptHostLanguage>> {
        TypeScriptHostLanguage::extract_iso_literals_from_text(Path::new("source.ts"), source).0
    }

    fn editable(source: &str) -> Vec<FileSpan> {
        TypeScriptHostLanguage::extract_iso_literals_for_formatting(Path::new("source.ts"), source)
            .expect("the fixture is valid TypeScript")
    }

    fn interned_export(name: &str) -> TypeScriptLiteralContext {
        TypeScriptLiteralContext::Exported(LiteralExport {
            name: name.intern().to(),
            argument: LiteralArgument::Passed,
        })
    }

    #[derive(serde::Deserialize)]
    struct Example {
        source: String,
        literals: Vec<String>,
        mistakes: Vec<String>,
    }

    #[test]
    fn the_examples_of_calls_have_their_literals_and_mistakes() {
        let examples = serde_json::from_str::<Vec<Example>>(include_str!(
            "../../iso_calls/tests/fixtures/iso_calls.json"
        ))
        .expect("the fixture is a list of examples");
        for example in examples {
            let (literals, errors) = TypeScriptHostLanguage::extract_iso_literals_from_text(
                Path::new("source.ts"),
                example.source.as_str(),
            );
            assert_eq!(
                (
                    literals
                        .into_iter()
                        .map(|literal| literal.literal.iso_literal_text)
                        .collect::<Vec<_>>(),
                    errors
                        .iter()
                        .map(|error| error.message.to_string())
                        .collect::<Vec<_>>(),
                ),
                (example.literals, example.mistakes),
                "{}",
                example.source
            );
        }
    }

    #[test]
    fn empty_source_extracts_nothing() {
        assert_eq!(extract(""), vec![]);
    }

    #[test]
    fn source_with_no_iso_extracts_nothing() {
        assert_eq!(extract("export const Foo = 1;"), vec![]);
    }

    #[test]
    fn exported_field_with_associated_function() {
        let source = "export const fullName = iso(`field Pet.fullName { id }`)(read);";
        let text = "field Pet.fullName { id }";
        let start = source
            .find(text)
            .expect("the fixture contains the literal text");
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].literal.iso_literal_text, text);
        assert_eq!(
            extracted[0].iso_literal_start_index,
            IsoLiteralStartIndex(start)
        );
        assert_eq!(super::context(&extracted[0]), interned_export("fullName"));
        assert_eq!(
            &source[extracted[0].iso_literal_start_index.0
                ..extracted[0].iso_literal_start_index.0
                    + extracted[0].literal.iso_literal_text.len()],
            text
        );
    }

    #[test]
    fn unexported_loadable() {
        let source = "iso(`fn() => HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(
            super::context(&extracted[0]),
            TypeScriptLiteralContext::NotExported
        );
        assert_eq!(extracted[0].literal.iso_literal_text, "fn() => HomeRoute");
        assert_eq!(
            &source[extracted[0].iso_literal_start_index.0
                ..extracted[0].iso_literal_start_index.0
                    + extracted[0].literal.iso_literal_text.len()],
            extracted[0].literal.iso_literal_text
        );
    }

    #[test]
    fn a_literal_has_the_name_with_which_its_file_exports_it() {
        for (export, name) in [
            ("export { page };", "page".wrap_some()),
            ("export { page as other };", "other".wrap_some()),
            ("export { page as z, page as a };", "a".wrap_some()),
            ("export { page as a, page };", "page".wrap_some()),
            (
                "export { page as z }; export default page;",
                "z".wrap_some(),
            ),
            ("export { page as default };", "default".wrap_some()),
            ("export default page;", "default".wrap_some()),
            ("export { page as 'a page' };", None),
            ("export type { page };", None),
            ("export { type page };", None),
            ("export { page } from './other';", None),
            ("export { other };", None),
            ("function f() { const other = page; } export {};", None),
        ] {
            let source = format!("const page = iso(`field Pet.page`)(read); {export}");
            assert_eq!(
                super::context(&extract(source.as_str())[0]),
                name.map_or(TypeScriptLiteralContext::NotExported, interned_export),
                "{export}"
            );
        }
        for (source, name) in [
            (
                "export default iso(`field Pet.page`)(read);",
                interned_export("default"),
            ),
            (
                "export const page = iso(`field Pet.page`)(read); export default page;",
                interned_export("page"),
            ),
        ] {
            assert_eq!(super::context(&extract(source)[0]), name, "{source}");
        }
    }

    #[test]
    fn an_export_inside_a_namespace_is_not_a_module_export() {
        let source = "namespace N { export const page = iso(`field Pet.page`)(read); }";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(
            super::context(&literals[0]),
            TypeScriptLiteralContext::NotExported
        );
    }

    #[test]
    fn a_literal_next_to_a_syntax_error_is_found_and_not_edited() {
        let field = "export const page: Resolver = iso<Pet<T>>(`field Pet.page`)(read);";
        for source in [format!("{field} const unfinished ="), format!("}} {field}")] {
            let literals = extract(source.as_str());
            assert_eq!(literals.len(), 1);
            assert_eq!(literals[0].literal.iso_literal_text, "field Pet.page");
            assert!(
                TypeScriptHostLanguage::extract_iso_literals_for_formatting(
                    Path::new("source.ts"),
                    source.as_str()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn a_shadowing_parameter_hides_only_the_calls_in_its_scope() {
        let source = "import { iso } from '../__isograph/iso'; \
                      function other(iso) { iso(`entity Hidden`); } \
                      iso (`entity Visible`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].literal.iso_literal_text, "entity Visible");
        assert_eq!(editable(source), [literals[0].span()]);
        let recovered = extract(format!("{source} const x =").as_str());
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].span(), literals[0].span());
    }

    #[test]
    fn a_call_of_iso_from_any_module_is_found_and_edited() {
        let source = "import { iso } from './iso-of-this-project'; iso(`entity Pet`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(editable(source), [literals[0].span()]);
    }

    #[test]
    fn another_binding_named_iso_is_not_the_generated_function() {
        for binding in [
            "import { other as iso } from '@iso';",
            "import iso from '@iso';",
            "const iso = fn;",
        ] {
            let source = format!("{binding} iso(`entity Pet`);");
            assert!(extract(source.as_str()).is_empty(), "{binding}");
            assert!(editable(source.as_str()).is_empty(), "{binding}");
        }
    }

    #[test]
    fn only_an_iso_call_on_a_single_static_template_is_editable() {
        let source = r#"
            import { iso } from '@iso';
            /* iso(`entity Block`) */
            // const text = iso(`entity Line`)
            const text = "iso(`entity Text`)";
            const pattern = /iso(`entity Regex`)/;
            aniso(`entity Suffix`);
            other.iso(`entity Method`);
            iso(`entity ${name}`);
            iso(`entity Extra`, options);
        "#;
        assert!(extract(source).is_empty());
        assert!(editable(source).is_empty());
    }

    #[test]
    fn recovery_skips_comments_and_strings_and_disallows_edits() {
        let source = r#"
            /* iso(`entity Block`) */
            const text = "iso(`entity Text`)";
            iso(`entity Visible`
        "#;
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].literal.iso_literal_text, "entity Visible");
        assert!(
            TypeScriptHostLanguage::extract_iso_literals_for_formatting(
                Path::new("source.ts"),
                source
            )
            .is_err()
        );
    }

    #[test]
    fn recovery_continues_after_an_unfinished_regular_expression() {
        let source = "class A { /\n[key]: 1 }\niso(`entity After`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].literal.iso_literal_text, "entity After");
    }

    #[test]
    fn recovery_finds_a_literal_with_an_invalid_escape() {
        let source = "class A { @d /`\\u\n`\niso(`entity Pet \\u`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].literal.iso_literal_text, r"entity Pet \u");
    }

    #[test]
    fn recovery_continues_after_an_unfinished_enum() {
        let source = "enum E {[\niso(`entity After`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].literal.iso_literal_text, "entity After");
    }

    #[test]
    fn a_panic_on_an_escape_after_an_operator_keeps_the_literals_and_disallows_edits() {
        let source = "iso(`entity Before`);\nconst y = -`\\u`;\niso(`entity After`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 2);
        assert_eq!(literals[0].literal.iso_literal_text, "entity Before");
        assert_eq!(literals[1].literal.iso_literal_text, "entity After");
        assert!(
            TypeScriptHostLanguage::extract_iso_literals_for_formatting(
                Path::new("source.ts"),
                source
            )
            .is_err()
        );
    }

    /// Extraction recovers from a syntax error, and formatting does not.
    fn parses(path: &str, source: &str) -> bool {
        TypeScriptHostLanguage::extract_iso_literals_for_formatting(Path::new(path), source).is_ok()
    }

    #[test]
    fn mjs_and_cjs_files_contain_jsx() {
        for path in ["source.mjs", "source.cjs"] {
            assert!(parses(path, "<div />; iso(`entity Pet`);"), "{path}");
        }
    }

    #[test]
    fn mts_and_cts_files_contain_type_assertions_in_angle_brackets() {
        for path in ["source.mts", "source.cts"] {
            assert!(parses(path, "<Pet>value; iso(`entity Pet`);"), "{path}");
        }
    }

    #[test]
    fn a_panic_on_a_jsx_name_with_a_namespace_and_a_member_keeps_the_literal() {
        let (literals, _) = TypeScriptHostLanguage::extract_iso_literals_from_text(
            Path::new("source.tsx"),
            "<svg:rect.x />;\niso(`entity After`);",
        );
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].literal.iso_literal_text, "entity After");
    }

    #[test]
    fn commented_literal_is_skipped() {
        let source = "// export const Foo = iso(`field Pet.fullName { id }`)(read);";
        assert_eq!(extract(source), vec![]);
    }

    #[test]
    fn commented_literal_does_not_hide_a_later_one() {
        let source = "\
// export const Foo = iso(`field Pet.fullName { id }`)(read);
export const Bar = iso(`field Pet.bar { id }`)(read);";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]), interned_export("Bar"));
        assert_eq!(
            extracted[0].literal.iso_literal_text,
            "field Pet.bar { id }"
        );
    }

    #[test]
    fn two_literals_in_one_file() {
        let source = "\
export const fullName = iso(`field Pet.fullName { id }`)(read);
iso(`fn() => HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 2);
        assert_eq!(super::context(&extracted[0]), interned_export("fullName"));
        assert_eq!(
            super::context(&extracted[1]),
            TypeScriptLiteralContext::NotExported
        );
        assert_eq!(extracted[1].literal.iso_literal_text, "fn() => HomeRoute");
    }

    #[test]
    fn nested_iso_inside_resolver() {
        let source = "\
export const HomeRoute = iso(`
  field Query.HomeRoute {
    pets {
      id
    }
  }
`)(function HomeRouteComponent({ data }) {
  iso(`fn() => PetFavoritePhrase`);
});";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 2);
        assert_eq!(super::context(&extracted[0]), interned_export("HomeRoute"));
        assert_eq!(
            super::context(&extracted[1]),
            TypeScriptLiteralContext::NotExported
        );
        assert_eq!(
            extracted[1].literal.iso_literal_text,
            "fn() => PetFavoritePhrase"
        );
    }

    #[test]
    fn empty_backticks_are_not_extracted() {
        assert_eq!(extract("iso(``)"), vec![]);
    }

    #[test]
    fn const_without_export_has_no_name() {
        let source = "const Foo = iso(`fn() => HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(
            super::context(&extracted[0]),
            TypeScriptLiteralContext::NotExported
        );
    }

    #[test]
    fn extra_space_before_equals_preserves_the_export_name() {
        let source = "export const Foo  = iso(`fn() => HomeRoute`)(id)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]), interned_export("Foo"));
    }

    #[test]
    fn no_space_after_equals_preserves_the_export_name() {
        let source = "export const Foo =iso(`fn() => HomeRoute`)(id)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]), interned_export("Foo"));
    }

    #[test]
    fn trailing_comma_after_the_template() {
        let source = "iso(`fn() => HomeRoute`,)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].literal.iso_literal_text, "fn() => HomeRoute");
    }

    #[test]
    fn function_call_without_close_paren() {
        let source = "iso(`fn() => HomeRoute`";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
    }

    #[test]
    fn whitespace_between_iso_and_backtick() {
        let source = "iso( `fn() => HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].literal.iso_literal_text, "fn() => HomeRoute");
    }

    #[test]
    fn multiline_literal() {
        let source = "iso(`\nfn() => HomeRoute\n`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(
            extracted[0].literal.iso_literal_text,
            "\nfn() => HomeRoute\n"
        );
        assert_eq!(
            &source[extracted[0].iso_literal_start_index.0
                ..extracted[0].iso_literal_start_index.0
                    + extracted[0].literal.iso_literal_text.len()],
            extracted[0].literal.iso_literal_text
        );
    }

    #[test]
    fn double_quoted_string_is_not_extracted() {
        assert_eq!(extract("iso(\"fn() => HomeRoute\")"), vec![]);
    }

    #[test]
    fn double_slash_without_space_starts_a_comment() {
        let source = "//iso(`fn() => HomeRoute`)";
        assert_eq!(extract(source), vec![]);
    }
}

#[cfg(test)]
mod memo_tests {
    use std::path::PathBuf;

    use common_lang_types::{
        AbsolutePath, CurrentWorkingDirectory, Diagnostic, RelativePathToSourceFile,
        relative_path_from_absolute_and_working_directory,
    };
    use intern::string_key::Intern;
    use isograph_compiler::{
        ClientId, CompilationProfile, FileSpan, HostLanguage, IsoLiteral, IsoLiteralStartIndex,
        IsographDb, LiteralSpan, compiler_errors_in_file, iso_literal_host_errors_in_file,
        iso_literal_parse_errors_in_file, iso_literal_starts_in_file, iso_literals_in_file,
        parsed_iso_literal,
    };
    use isograph_parser::{
        DeclarationOrReference, IsoLiteralItem, IsographSemanticToken, ParsedIsoLiteral,
        UnparsedIsoLiteral, parse_iso_literal,
    };
    use prelude::Postfix;
    use span::Span;

    use super::{LiteralArgument, LiteralExport, TypeScriptHostLanguage, TypeScriptLiteralContext};

    const EMPTY_LITERAL: &str = "Expected a declaration. An isograph literal cannot be empty.";

    const MISSING_FULL_NAME_EXPORT: &str =
        "This isograph field literal must be exported, for example as `export const fullName`";
    const RESERVED_SELECTION_NAME: &str =
        "TypeScript selections cannot use `__proto__` as an output name. Use a different alias.";
    const THEN_OUTPUT_NAME: &str = "TypeScript selections cannot use `then` as an output name. When a promise resolves to an object with a function named `then`, JavaScript calls that function, and the promise may never resolve. Use a different alias.";

    struct TestProfile;

    impl CompilationProfile for TestProfile {
        type HostLanguage = TypeScriptHostLanguage;
    }

    fn iso_literal_item(parsed: &ParsedIsoLiteral) -> Result<&IsoLiteralItem, &UnparsedIsoLiteral> {
        parsed
            .item
            .as_ref()
            .map(|parse| parse.item.item.item.reference())
    }

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        let directory =
            AbsolutePath::try_from(PathBuf::from("/tmp/proj")).expect("the test path is absolute");
        let path =
            AbsolutePath::try_from(directory.as_path().join(s)).expect("the test path is absolute");
        let directory = CurrentWorkingDirectory::try_from(directory.reference())
            .expect("the test path is UTF-8");
        relative_path_from_absolute_and_working_directory(directory, path.reference())
            .expect("the test path is UTF-8")
    }

    fn intern_file(
        db: &mut IsographDb<TestProfile>,
        path: RelativePathToSourceFile,
        contents: &str,
    ) {
        db.insert_disk_file(path, contents.to_owned());
    }

    fn interned_export(name: &str) -> TypeScriptLiteralContext {
        TypeScriptLiteralContext::Exported(LiteralExport {
            name: name.intern().to(),
            argument: LiteralArgument::Passed,
        })
    }

    fn name_span(literal: &IsoLiteral<TypeScriptLiteralContext>, name: &str) -> LiteralSpan {
        let start = literal
            .iso_literal_text
            .find(name)
            .expect("the fixture names it");
        LiteralSpan(Span::from_usize(start, start + name.len()))
    }

    fn one_literal(
        contents: &str,
    ) -> (
        IsographDb<TestProfile>,
        RelativePathToSourceFile,
        IsoLiteral<TypeScriptLiteralContext>,
        ParsedIsoLiteral,
    ) {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, contents);
        let [literal] = iso_literals_in_file(&db, client(), path)
            .as_deref()
            .expect("the test interned this path")
        else {
            panic!("the fixture has one literal");
        };
        let literal = literal.clone();
        let parsed = parsed_iso_literal(&db, literal.iso_literal_text.clone()).clone();
        (db, path, literal, parsed)
    }

    #[test]
    fn missing_disk_file_is_none() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(iso_literals_in_file(&db, client(), path).is_none());
        assert!(iso_literal_starts_in_file(&db, client(), path).is_none());
    }

    #[test]
    fn missing_then_present_extracts() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(iso_literals_in_file(&db, client(), path).is_none());
        intern_file(&mut db, path, "iso(`fn() => HomeRoute`)");
        let literals = iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].iso_literal_text, "fn() => HomeRoute");
    }

    #[test]
    fn present_file_with_no_iso_is_empty() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "export const Foo = 1;");
        assert_eq!(
            iso_literals_in_file(&db, client(), path).clone(),
            Vec::new().wrap_some()
        );
        assert_eq!(
            iso_literal_starts_in_file(&db, client(), path).clone(),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn one_exported_field() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let source = "export const fullName = iso(`field Pet.fullName { id }`)(read);";
        let text = "field Pet.fullName { id }";
        let start = source
            .find(text)
            .expect("the fixture contains the literal text");
        intern_file(&mut db, path, source);
        assert_eq!(
            iso_literals_in_file(&db, client(), path).clone(),
            IsoLiteral {
                iso_literal_text: text.to_owned(),
                context: interned_export("fullName").wrap_some(),
            }
            .wrap_vec()
            .wrap_some()
        );
        assert_eq!(
            iso_literal_starts_in_file(&db, client(), path).clone(),
            IsoLiteralStartIndex(start).wrap_vec().wrap_some()
        );
    }

    #[test]
    fn two_literals() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let source = "\
export const fullName = iso(`field Pet.fullName { id }`)(read);
iso(`fn() => HomeRoute`)";
        let texts = ["field Pet.fullName { id }", "fn() => HomeRoute"];
        intern_file(&mut db, path, source);
        assert_eq!(
            iso_literals_in_file(&db, client(), path)
                .iter()
                .flatten()
                .map(|literal| literal.iso_literal_text.as_str())
                .collect::<Vec<_>>(),
            texts
        );
        assert_eq!(
            iso_literal_starts_in_file(&db, client(), path).clone(),
            texts
                .map(|text| {
                    IsoLiteralStartIndex(source.find(text).expect("the fixture contains the text"))
                })
                .to::<Vec<_>>()
                .wrap_some()
        );
    }

    #[test]
    fn a_second_present_replaces_literals() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(
            &mut db,
            path,
            "export const fullName = iso(`field Pet.fullName { id }`)(",
        );
        iso_literals_in_file(&db, client(), path);
        intern_file(&mut db, path, "iso(`fn() => HomeRoute`)");
        let literals = iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].iso_literal_text, "fn() => HomeRoute");
        let context = literals[0].context.expect("the fixture embeds an iso call");
        assert_eq!(context, TypeScriptLiteralContext::NotExported);
    }

    #[test]
    fn absent_then_extract_is_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`fn() => HomeRoute`)");
        assert!(iso_literals_in_file(&db, client(), path).is_some());
        db.remove_disk_file(path);
        assert!(iso_literals_in_file(&db, client(), path).is_none());
    }

    #[test]
    fn parsed_loadable_has_no_errors() {
        let db = IsographDb::<TestProfile>::default();
        let parsed = parsed_iso_literal(&db, "fn() => HomeRoute".to_owned());
        assert!(parsed.errors.is_empty());
        assert!(matches!(
            iso_literal_item(parsed),
            Ok(IsoLiteralItem::Loadable(_))
        ));
    }

    #[test]
    fn incomplete_loadable_has_a_parse_error() {
        let db = IsographDb::<TestProfile>::default();
        let parsed = parsed_iso_literal(&db, "fn".to_owned());
        assert!(matches!(
            iso_literal_item(parsed),
            Ok(IsoLiteralItem::Loadable(_))
        ));
        assert!(!parsed.errors.is_empty());
    }

    #[test]
    fn empty_literal_is_empty_literal_error() {
        let db = IsographDb::<TestProfile>::default();
        let parsed = parsed_iso_literal(&db, String::new());
        assert_eq!(parsed.item, UnparsedIsoLiteral::Empty.wrap_err());
        assert!(
            parsed
                .errors
                .iter()
                .any(|error| error.message == EMPTY_LITERAL)
        );
    }

    #[test]
    fn parsed_iso_literal_of_the_same_text_matches_after_unrelated_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let text = "fn() => HomeRoute".to_owned();
        let first = parsed_iso_literal(&db, text.clone()).clone();
        let second = parsed_iso_literal(&db, text.clone()).clone();
        assert_eq!(first, second);
        intern_file(&mut db, intern_path("src/other.ts"), "export const x = 1;");
        let third = parsed_iso_literal(&db, text).clone();
        assert_eq!(first, third);
    }

    #[test]
    fn a_record_can_declare_a_key_named_kind() {
        let (_, _, literal, parsed) = one_literal("iso(`struct User { kind: String }`)");
        assert!(
            TypeScriptHostLanguage::literal_errors(literal.reference(), parsed.reference())
                .is_empty()
        );
    }

    #[test]
    fn incomplete_loadable_is_a_parse_error() {
        let (db, path, literal, parsed) = one_literal("iso(`fn`)");
        assert!(!parsed.errors.is_empty());
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
        assert_eq!(
            iso_literal_host_errors_in_file(&db, client(), path).clone(),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn loadable_without_export_is_valid() {
        let (_db, _path, literal, parsed) = one_literal("iso(`fn() => HomeRoute`)");
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn field_without_export_is_missing_export() {
        let (_db, _path, literal, parsed) = one_literal("iso(`field Pet.fullName { id }`)(read)");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&literal, &parsed),
            Diagnostic::new(MISSING_FULL_NAME_EXPORT, name_span(&literal, "fullName")).wrap_vec()
        );
    }

    #[test]
    fn no_literal_can_use_proto_as_an_output_name() {
        for text in [
            "field Option<Pet>.Page { when Some { 1, __proto__: id, safe: __proto__ } }",
            "field Pet.Page { match item { Some => match { Ok => { __proto__: id } } } }",
            "fn() => { __proto__: pet }",
            "fn() => pet { __proto__: owner }",
        ] {
            let (_, _, literal, parsed) = one_literal(format!("iso(`{text}`)").as_str());
            let errors = TypeScriptHostLanguage::literal_errors(&literal, &parsed)
                .into_iter()
                .filter(|error| error.message == RESERVED_SELECTION_NAME)
                .map(|error| error.location)
                .collect::<Vec<_>>();
            assert_eq!(errors, [name_span(&literal, "__proto__")], "{text}");
        }
    }

    #[test]
    fn a_literal_in_an_iso_file_cannot_use_proto_as_an_output_name() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/model.iso");
        intern_file(&mut db, path, "field Pet.card { __proto__: owner }");
        let errors = iso_literal_host_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        assert!(
            matches!(errors.as_slice(), [error] if error.message == RESERVED_SELECTION_NAME),
            "{errors:?}"
        );
    }

    #[test]
    fn a_literal_in_an_iso_file_cannot_use_then_as_an_output_name() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/model.iso");
        intern_file(&mut db, path, "field Root.Page { me { then } }");
        let errors = iso_literal_host_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        assert!(
            matches!(errors.as_slice(), [error] if error.message == THEN_OUTPUT_NAME),
            "{errors:?}"
        );
    }

    #[test]
    fn no_literal_can_use_then_as_an_output_name() {
        for text in ["fn() => { then: pet }", "fn() => pet { then }"] {
            let (_, _, literal, parsed) = one_literal(format!("iso(`{text}`)").as_str());
            assert_eq!(
                TypeScriptHostLanguage::literal_errors(&literal, &parsed),
                [Diagnostic::new(
                    THEN_OUTPUT_NAME,
                    name_span(&literal, "then")
                )],
                "{text}"
            );
        }
    }

    #[test]
    fn a_reserved_word_can_name_an_argument() {
        let (_db, _path, literal, parsed) =
            one_literal("export const a = iso(`field Root.a(class: Number)`)(() => null)");
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn entity_without_export_is_missing_entity_export() {
        let (_db, _path, literal, parsed) =
            one_literal("iso(`entity User`)<{ readonly id: string }>()");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&literal, &parsed),
            Diagnostic::new(
                "This isograph entity literal must be exported, for example as `export const User`",
                name_span(&literal, "User")
            )
            .wrap_vec()
        );
    }

    #[test]
    fn exported_entity_is_valid() {
        let (_db, _path, literal, parsed) =
            one_literal("export const Whatever = iso(`entity User`)<{ readonly id: string }>()");
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn a_struct_without_an_export_is_valid() {
        let (_db, _path, literal, parsed) = one_literal("iso(`struct Cursor(String)`);");
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn a_cast_or_parentheses_around_a_call_are_not_removed() {
        let errors = |source: &str| {
            let (_db, _path, literal, parsed) = one_literal(source);
            TypeScriptHostLanguage::literal_errors(&literal, &parsed)
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            errors("export const fullName = iso(`field Pet.fullName`)(read) as Resolver;"),
            [MISSING_FULL_NAME_EXPORT]
        );
        assert_eq!(
            errors("export const fullName = (iso(`field Pet.fullName`))(read);"),
            [MISSING_FULL_NAME_EXPORT]
        );
    }

    #[test]
    fn exported_field_with_associated_function_is_valid() {
        let (_db, _path, literal, parsed) =
            one_literal("export const fullName = iso(`field Pet.fullName { id }`)(");
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn valid_extraction_has_no_errors() {
        let (_db, _path, literal, parsed) = one_literal("iso(`fn() => HomeRoute`)");
        assert!(parsed.errors.is_empty());
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn a_wrong_call_is_a_compiler_error_at_the_call() {
        let source = "export const User = iso(`entity User`);";
        let (db, path, _, _) = one_literal(source);
        let [error] = compiler_errors_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .as_deref()
            .expect("the test writes a text")
        else {
            panic!("the call is the only mistake");
        };
        assert_eq!(
            &source[error.location.0.as_usize_range()],
            "iso(`entity User`)"
        );
    }

    #[test]
    fn a_file_with_a_syntax_error_has_no_error_about_the_use_of_a_literal() {
        for source in [
            "export const name: = iso(`field Pet.name`)(read);",
            "export cosnt name = iso(`field Pet.name`)(read);",
            "export const name = = iso(`field Pet.name`)(read);",
            "iso(`field Pet.name`)(); const x = ;",
            "export const name: X = iso<A<B>>(`field Pet.name`)(() => { log(`text`); data.; });",
        ] {
            let (_db, _path, literal, parsed) = one_literal(source);
            assert_eq!(literal.iso_literal_text, "field Pet.name", "{source}");
            let (_, errors) = TypeScriptHostLanguage::extract_iso_literals_from_text(
                std::path::Path::new("source.ts"),
                source,
            );
            assert_eq!(errors.len(), 1, "{source}");
            assert_eq!(
                TypeScriptHostLanguage::literal_errors(&literal, &parsed),
                Vec::new(),
                "{source}"
            );
        }
    }

    #[test]
    fn a_comparison_with_iso_in_a_statement_with_a_syntax_error_has_no_literal() {
        let (literals, _) = TypeScriptHostLanguage::extract_iso_literals_from_text(
            std::path::Path::new("source.ts"),
            "if (iso < 3 && t(`hello`) {",
        );
        assert_eq!(literals, Vec::new());
    }

    #[test]
    fn a_syntax_error_is_an_error_of_a_file_with_iso_before_a_backtick() {
        let errors = |path: &str, source: &str| {
            TypeScriptHostLanguage::extract_iso_literals_from_text(
                std::path::Path::new(path),
                source,
            )
            .1
        };
        assert_eq!(errors("source.ts", "/* iso(// a\n`entity X`)()").len(), 1);
        for other in [
            "/* `entity X`",
            "const iso = ;",
            "type Flow = {| data: string |}; // A shallow comparison of `data`",
        ] {
            assert_eq!(errors("source.ts", other), Vec::new(), "{other}");
        }
        for declarations in ["source.d.ts", "source.d.mts", "source.d.cts"] {
            assert_eq!(
                errors(
                    declarations,
                    "/** iso(`entity X`) */ export const x: string;"
                ),
                Vec::new(),
                "{declarations}"
            );
        }
    }

    #[test]
    fn the_error_of_a_text_that_makes_swc_panic_is_at_iso() {
        let source = "<svg:rect.x />;\niso(`entity X`)();";
        let (_, errors) = TypeScriptHostLanguage::extract_iso_literals_from_text(
            std::path::Path::new("source.tsx"),
            source,
        );
        assert_eq!(
            errors
                .iter()
                .map(|error| &source[error.location.0.as_usize_range()])
                .collect::<Vec<_>>(),
            ["iso"]
        );
    }

    #[test]
    fn missing_disk_file_has_no_host_errors() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(iso_literal_host_errors_in_file(&db, client(), path).is_none());
    }

    #[test]
    fn present_file_with_no_iso_has_no_host_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "export const Foo = 1;");
        assert_eq!(
            iso_literal_host_errors_in_file(&db, client(), path).clone(),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn host_errors_in_file_are_file_absolute() {
        let source = "const a = 1;\niso(`field Pet.fullName`)(read)";
        let (db, path, literal, _parsed) = one_literal(source);
        let start = source
            .find(literal.iso_literal_text.as_str())
            .expect("the fixture contains the literal text");
        assert_eq!(
            iso_literal_host_errors_in_file(&db, client(), path).clone(),
            Diagnostic::new(
                MISSING_FULL_NAME_EXPORT,
                name_span(&literal, "fullName").in_file(IsoLiteralStartIndex(start))
            )
            .wrap_vec()
            .wrap_some()
        );
    }

    #[test]
    fn failed_field_parse_is_not_missing_export() {
        let (_db, _path, literal, parsed) = one_literal("iso(`field`)(");
        assert!(!parsed.errors.is_empty());
        assert!(TypeScriptHostLanguage::literal_errors(&literal, &parsed).is_empty());
    }

    #[test]
    fn a_loadable_has_a_token_for_each_part() {
        let (_db, _path, _literal, parsed) = one_literal("iso(`fn() => HomeRoute`)");
        assert!(parsed.errors.is_empty());
        assert!(matches!(
            iso_literal_item(&parsed),
            Ok(IsoLiteralItem::Loadable(_))
        ));
        assert_eq!(parsed.tokens[0].item, IsographSemanticToken::Keyword);
        assert_eq!(
            parsed.tokens[0].location,
            Span::from_usize(0, 2).wrap_some()
        );
        assert_eq!(
            parsed.tokens[4].item,
            IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
        );
    }

    #[test]
    fn incomplete_loadable_keeps_the_keyword_token() {
        let (_db, _path, _literal, parsed) = one_literal("iso(`fn`)");
        assert!(!parsed.errors.is_empty());
        assert_eq!(parsed.tokens[0].item, IsographSemanticToken::Keyword);
    }

    #[test]
    fn empty_backticks_are_not_a_literal() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(``)");
        assert_eq!(
            iso_literals_in_file(&db, client(), path).clone(),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn multiline_field_has_keyword_then_name() {
        let (_db, _path, literal, parsed) =
            one_literal("iso(`\nfield User.Avatar {\n  name\n}\n`)");
        let field = parsed
            .tokens
            .iter()
            .find(|token| token.item == IsographSemanticToken::Keyword)
            .expect("field is a Keyword token");
        let interior = literal.iso_literal_text.as_str();
        let name_start = interior.find("name").expect("the fixture contains name") as u32;
        let name = parsed
            .tokens
            .iter()
            .find(|token| {
                token.item == IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                    && token
                        .location
                        .expect("FieldName is recorded with a span")
                        .start
                        == name_start
            })
            .expect("name is a FieldName token");
        assert!(
            name.location
                .expect("FieldName is recorded with a span")
                .start
                > field
                    .location
                    .expect("Keyword is recorded with a span")
                    .start
        );
    }

    #[test]
    fn prefix_with_newline_moves_start_index_and_keeps_the_literal() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "iso(`fn() => HomeRoute`)";
        intern_file(&mut db, path, contents);
        let before = iso_literals_in_file(&db, client(), path).clone();
        let prefix = "const x = 1;\n";
        intern_file(&mut db, path, &(prefix.to_owned() + contents));
        assert_eq!(iso_literals_in_file(&db, client(), path), &before);
        assert_eq!(
            iso_literal_starts_in_file(&db, client(), path).clone(),
            IsoLiteralStartIndex(prefix.len() + "iso(`".len())
                .wrap_vec()
                .wrap_some()
        );
    }

    #[test]
    fn prefix_with_emoji_is_a_byte_offset() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "const x = \"😀\";\niso(`fn() => HomeRoute`)";
        intern_file(&mut db, path, contents);
        assert_eq!(
            iso_literal_starts_in_file(&db, client(), path).clone(),
            IsoLiteralStartIndex(contents.find("fn").expect("the fixture contains fn"))
                .wrap_vec()
                .wrap_some()
        );
    }

    #[test]
    fn append_after_the_literal_is_eq() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "iso(`fn() => HomeRoute`)";
        intern_file(&mut db, path, contents);
        let literals = iso_literals_in_file(&db, client(), path).clone();
        let starts = iso_literal_starts_in_file(&db, client(), path).clone();
        intern_file(&mut db, path, &(contents.to_owned() + "\nconst y = 1;\n"));
        assert_eq!(iso_literals_in_file(&db, client(), path), &literals);
        assert_eq!(iso_literal_starts_in_file(&db, client(), path), &starts);
    }

    #[test]
    fn context_only_rename_is_neq_with_the_same_text() {
        let (mut db, path, before, _parsed) =
            one_literal("export const Home = iso(`fn() => HomeRoute`)");
        let starts = iso_literal_starts_in_file(&db, client(), path).clone();
        intern_file(
            &mut db,
            path,
            "export const Page = iso(`fn() => HomeRoute`)",
        );
        let after = iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_ne!(after[0].context, before.context);
        assert_eq!(after[0].iso_literal_text, before.iso_literal_text);
        assert_eq!(iso_literal_starts_in_file(&db, client(), path), &starts);
    }

    fn shifted_parse_errors(text: &str, start: IsoLiteralStartIndex) -> Vec<Diagnostic<FileSpan>> {
        parse_iso_literal(text)
            .errors
            .into_iter()
            .map(|error| error.map_location(|location| location.in_file(start)))
            .collect()
    }

    #[test]
    fn missing_file_has_no_iso_literal_parse_errors() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert_eq!(
            iso_literal_parse_errors_in_file(&db, client(), path).as_ref(),
            None
        );
    }

    #[test]
    fn file_with_no_literals_has_empty_iso_literal_parse_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "const a = 1;");
        assert_eq!(
            iso_literal_parse_errors_in_file(&db, client(), path).as_ref(),
            Vec::new().reference().wrap_some()
        );
    }

    #[test]
    fn iso_literal_parse_errors_are_the_parse_errors_shifted_to_the_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`fn`)");
        let expected = shifted_parse_errors("fn", IsoLiteralStartIndex("iso(`".len()));
        assert!(!expected.is_empty());
        assert_eq!(
            iso_literal_parse_errors_in_file(&db, client(), path).as_ref(),
            expected.reference().wrap_some()
        );
    }

    #[test]
    fn prepending_text_shifts_iso_literal_parse_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`fn`)");
        let before = iso_literal_parse_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        let prefix = "const x = 1;\n";
        intern_file(&mut db, path, format!("{prefix}iso(`fn`)").as_str());
        let after = iso_literal_parse_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        assert!(!before.is_empty());
        assert_eq!(
            before,
            shifted_parse_errors("fn", IsoLiteralStartIndex("iso(`".len()))
        );
        assert_eq!(
            after,
            shifted_parse_errors("fn", IsoLiteralStartIndex(prefix.len() + "iso(`".len()))
        );
    }

    #[test]
    fn iso_literal_parse_errors_cover_every_literal_in_the_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let first = "iso(`fn`)";
        let separator = ";\n";
        intern_file(
            &mut db,
            path,
            format!("{first}{separator}iso(`bad`)").as_str(),
        );
        let second_start = IsoLiteralStartIndex(first.len() + separator.len() + "iso(`".len());
        let expected = shifted_parse_errors("fn", IsoLiteralStartIndex("iso(`".len()))
            .into_iter()
            .chain(shifted_parse_errors("bad", second_start))
            .collect::<Vec<_>>();
        assert_eq!(
            iso_literal_parse_errors_in_file(&db, client(), path).as_ref(),
            expected.reference().wrap_some()
        );
    }

    #[test]
    fn iso_literal_parse_errors_follow_each_clients_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`fn() => HomeRoute`)");
        db.set_editor_buffer(ClientId(1), path, "iso(`fn`)".to_owned());
        assert!(
            !iso_literal_parse_errors_in_file(&db, ClientId(1), path)
                .as_ref()
                .expect("client 1 has a buffer")
                .is_empty()
        );
        assert_eq!(
            iso_literal_parse_errors_in_file(&db, ClientId(2), path).as_ref(),
            Vec::new().reference().wrap_some()
        );
    }

    #[test]
    fn should_include_source_file_includes_typescript_and_javascript() {
        use std::path::Path;

        use isograph_compiler::IncludeFile;

        for path in [
            "src/a.ts",
            "src/a.tsx",
            "src/a.js",
            "src/a.jsx",
            "src/a.mts",
            "src/a.cts",
            "src/a.mjs",
            "src/a.cjs",
            "a.ts",
            "src/a.d.ts",
            "node_modules/pkg/index.ts",
            "src/__isograph/foo.ts",
        ] {
            assert_eq!(
                TypeScriptHostLanguage::should_include_source_file(Path::new(path)),
                IncludeFile::Include,
                "{path}"
            );
        }
        for path in ["src/a.rs", "src/a.json", "src/a.graphql", ""] {
            assert_eq!(
                TypeScriptHostLanguage::should_include_source_file(Path::new(path)),
                IncludeFile::Skip,
                "{path}"
            );
        }
    }
}
