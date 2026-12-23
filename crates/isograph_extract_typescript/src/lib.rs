mod formatting;

use std::path::Path;

use common_lang_types::{DiagnosticResult, LoadableText, VariableName};
use formatting::IsoImports;
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, FileSpan, HostLanguage, IncludeFile,
    IsoLiteralExtraction, IsoLiteralStartIndex, IsographDb, LiteralSpan, ReaderLoadable,
    WithFileSpan,
};
use isograph_parser::{
    EntityNameWrapper, IsoLiteralItem, IsoLiteralParse, IsographResolutionNode as Node,
    ParsedIsoLiteral, SelectableNameWrapper,
};
use prelude::Postfix;
use thiserror::Error;
pub use typescript_artifacts::{AssociatedJsFunction, IsoCall, TypeScriptLiteralContext};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptHostLanguage;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum TypeScriptHostError {
    #[error("You must call the iso function with parentheses. \"iso`...`\" is not supported")]
    MissingParentheses,
    #[error(
        "This isograph field literal must be exported as a named export, for example as `export const {suggested_name}`"
    )]
    MissingExport {
        suggested_name: SelectableNameWrapper,
    },
    #[error(
        "This isograph entity literal must be exported as a named export, for example as `export const {suggested_name}`"
    )]
    MissingEntityExport { suggested_name: EntityNameWrapper },
    #[error("Isograph literals must be immediately called, and passed a function")]
    MissingAssociatedFunction,
    #[error(
        "TypeScript selections cannot use `__proto__` as an output name. Use a different alias."
    )]
    ReservedSelectionName,
}

impl HostLanguage for TypeScriptHostLanguage {
    type LiteralContext = TypeScriptLiteralContext;
    type Error = TypeScriptHostError;

    const MARKDOWN_LANGUAGE: &'static str = "ts";

    fn extract_iso_literals_from_text(
        path: &Path,
        contents: &str,
    ) -> Vec<IsoLiteralExtraction<Self>> {
        let mut literals = Vec::new();
        let mut collect = |span: FileSpan, context: TypeScriptLiteralContext| {
            let range = span.0.as_usize_range();
            if !range.is_empty() {
                literals.push(IsoLiteralExtraction {
                    iso_literal_start_index: IsoLiteralStartIndex(range.start),
                    iso_literal_text: contents[range].to_owned(),
                    context: context.wrap_some(),
                });
            }
        };
        if formatting::visit_iso_calls(path, contents, IsoImports::AnySource, &mut collect).is_err()
        {
            formatting::recover_iso_calls(path, contents, collect);
        }
        literals.sort_unstable_by_key(|literal| literal.iso_literal_start_index.0);
        literals
    }

    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> DiagnosticResult<Vec<FileSpan>> {
        let mut spans = Vec::new();
        formatting::visit_iso_calls(
            path,
            contents,
            IsoImports::GeneratedOnly,
            |span, context| {
                if let IsoCall::FunctionCall = context.call {
                    spans.push(span);
                }
            },
        )?;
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
            Some("ts" | "tsx" | "js" | "jsx") => IncludeFile::Include,
            _ => IncludeFile::Skip,
        }
    }

    fn selection_name_error(name: &str) -> Option<Self::Error> {
        (name == "__proto__")
            .to_option()
            .map(|()| TypeScriptHostError::ReservedSelectionName)
    }

    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithFileSpan<TypeScriptHostError>> {
        let Some(context) = extraction.context else {
            return Vec::new();
        };
        let span = extraction.span();
        let missing_parentheses = match context.call {
            IsoCall::TaggedTemplate => {
                WithFileSpan::new(TypeScriptHostError::MissingParentheses, span).wrap_some()
            }
            IsoCall::FunctionCall => None,
        };
        let at = |error, name| {
            WithFileSpan::new(
                error,
                LiteralSpan(name).in_file(extraction.iso_literal_start_index),
            )
        };
        let unless_exported = |error, name| match context.const_export_name {
            None => at(error, name).wrap_some(),
            Some(_) => None,
        };
        let mut errors = Vec::new();
        errors.extend(missing_parentheses);
        match parsed.item.as_ref().map(item_of) {
            Ok(IsoLiteralItem::Selectable(selectable)) => {
                errors.extend(unless_exported(
                    TypeScriptHostError::MissingExport {
                        suggested_name: selectable.name.item,
                    },
                    selectable.name.location,
                ));
                if let AssociatedJsFunction::Absent = context.associated_js_function {
                    errors.push(WithFileSpan::new(
                        TypeScriptHostError::MissingAssociatedFunction,
                        span,
                    ));
                }
                if selectable.selection_set.is_some() {
                    parsed.for_each_path(|path| {
                        let Node::AliasedSelection(selection) = path.item else {
                            return;
                        };
                        if let Some(name) = selection.inner.response_name()
                            && let Some(error) = Self::selection_name_error(name.item.0.lookup())
                        {
                            errors.push(at(error, name.location));
                        }
                    });
                }
            }
            Ok(IsoLiteralItem::Entity(entity)) => {
                if entity.body.is_none() {
                    errors.extend(unless_exported(
                        TypeScriptHostError::MissingEntityExport {
                            suggested_name: entity.name.item,
                        },
                        entity.name.location,
                    ));
                }
            }
            Ok(IsoLiteralItem::Loadable(_)) | Err(_) => {}
        }
        errors
    }
}

fn item_of(parse: &span::WithSpan<IsoLiteralParse>) -> &IsoLiteralItem {
    parse.item.item.item.reference()
}

#[cfg(test)]
fn context(extraction: &IsoLiteralExtraction<TypeScriptHostLanguage>) -> TypeScriptLiteralContext {
    extraction.context.expect("the fixture embeds an iso call")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use intern::string_key::Intern;
    use isograph_compiler::{FileSpan, HostLanguage, IsoLiteralExtraction, IsoLiteralStartIndex};
    use prelude::Postfix;

    use super::{
        AssociatedJsFunction, IsoCall, TypeScriptHostError, TypeScriptHostLanguage,
        TypeScriptLiteralContext,
    };

    fn extract(source: &str) -> Vec<IsoLiteralExtraction<TypeScriptHostLanguage>> {
        TypeScriptHostLanguage::extract_iso_literals_from_text(Path::new("source.ts"), source)
    }

    fn editable(source: &str) -> Vec<FileSpan> {
        TypeScriptHostLanguage::extract_iso_literals_for_formatting(Path::new("source.ts"), source)
            .expect("the fixture is valid TypeScript")
    }

    fn interned_export(name: &str) -> common_lang_types::ConstExportName {
        name.intern().to()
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
        let source = "export const fullName = iso(`field Pet.fullName { id }`)(";
        let text = "field Pet.fullName { id }";
        let start = source
            .find(text)
            .expect("the fixture contains the literal text");
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, text);
        assert_eq!(
            extracted[0].iso_literal_start_index,
            IsoLiteralStartIndex(start)
        );
        assert_eq!(
            super::context(&extracted[0]),
            TypeScriptLiteralContext {
                const_export_name: interned_export("fullName").wrap_some(),
                call: IsoCall::FunctionCall,
                associated_js_function: AssociatedJsFunction::Present,
            }
        );
        assert_eq!(
            &source[extracted[0].iso_literal_start_index.0
                ..extracted[0].iso_literal_start_index.0 + extracted[0].iso_literal_text.len()],
            text
        );
    }

    #[test]
    fn unexported_loadable() {
        let source = "iso(`loadable HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]).const_export_name, None);
        assert_eq!(extracted[0].iso_literal_text, "loadable HomeRoute");
        assert_eq!(super::context(&extracted[0]).call, IsoCall::FunctionCall);
        assert_eq!(
            super::context(&extracted[0]).associated_js_function,
            AssociatedJsFunction::Absent
        );
        assert_eq!(
            &source[extracted[0].iso_literal_start_index.0
                ..extracted[0].iso_literal_start_index.0 + extracted[0].iso_literal_text.len()],
            extracted[0].iso_literal_text
        );
    }

    #[test]
    fn tagged_template() {
        let source = "iso`loadable HomeRoute`";
        assert!(editable(source).is_empty());
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]).call, IsoCall::TaggedTemplate);
        assert_eq!(
            super::context(&extracted[0]).associated_js_function,
            AssociatedJsFunction::Absent
        );
        assert_eq!(extracted[0].iso_literal_text, "loadable HomeRoute");
    }

    #[test]
    fn a_typed_call_with_comments_and_an_assertion_keeps_its_export() {
        for assertion in ["as Resolver", "satisfies Resolver"] {
            let source = format!(
                "import {{ iso }} from '@iso'; export const page = (iso<T> (/* tag */ `field Pet.page`)(read)) {assertion};"
            );
            let literals = extract(source.as_str());
            assert_eq!(literals.len(), 1);
            let literal = literals[0].reference();
            assert_eq!(literal.iso_literal_text, "field Pet.page");
            assert_eq!(
                super::context(literal).const_export_name,
                interned_export("page").wrap_some()
            );
            assert_eq!(
                super::context(literal).associated_js_function,
                AssociatedJsFunction::Present
            );
            assert_eq!(editable(source.as_str()), [literal.span()]);
        }
    }

    #[test]
    fn an_export_inside_a_namespace_is_not_a_module_export() {
        let source = "namespace N { export const page = iso(`field Pet.page`)(read); }";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(super::context(&literals[0]).const_export_name, None);
    }

    #[test]
    fn a_host_syntax_error_preserves_a_typed_export_but_prevents_edits() {
        let field = "export const page: Resolver = iso<Pet<T>>(`field Pet.page`)(read);";
        for source in [format!("{field} const unfinished ="), format!("}} {field}")] {
            let literals = extract(source.as_str());
            assert_eq!(literals.len(), 1);
            assert_eq!(literals[0].iso_literal_text, "field Pet.page");
            assert_eq!(
                super::context(&literals[0]).const_export_name,
                interned_export("page").wrap_some()
            );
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
        assert_eq!(literals[0].iso_literal_text, "entity Visible");
        assert_eq!(editable(source), [literals[0].span()]);
        assert_eq!(extract(format!("{source} const x =").as_str()), literals);
    }

    #[test]
    fn an_iso_import_from_an_unrelated_package_is_discovered_but_never_edited() {
        let source = "import { iso } from 'another-package'; iso(`entity Pet`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].iso_literal_text, "entity Pet");
        assert!(editable(source).is_empty());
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
        assert_eq!(literals[0].iso_literal_text, "entity Visible");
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
        assert_eq!(literals[0].iso_literal_text, "entity After");
    }

    #[test]
    fn recovery_finds_a_literal_with_an_invalid_escape() {
        let source = "class A { @d /`\\u\n`\niso(`entity Pet \\u`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].iso_literal_text, r"entity Pet \u");
    }

    #[test]
    fn recovery_continues_after_an_unfinished_enum() {
        let source = "enum E {[\niso(`entity After`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].iso_literal_text, "entity After");
    }

    #[test]
    fn a_panic_on_an_escape_after_an_operator_keeps_the_literals_and_disallows_edits() {
        let source = "iso(`entity Before`);\nconst y = -`\\u`;\niso(`entity After`);";
        let literals = extract(source);
        assert_eq!(literals.len(), 2);
        assert_eq!(literals[0].iso_literal_text, "entity Before");
        assert_eq!(literals[1].iso_literal_text, "entity After");
        assert!(
            TypeScriptHostLanguage::extract_iso_literals_for_formatting(
                Path::new("source.ts"),
                source
            )
            .is_err()
        );
    }

    #[test]
    fn a_panic_on_a_jsx_name_with_a_namespace_and_a_member_keeps_the_literal() {
        let literals = TypeScriptHostLanguage::extract_iso_literals_from_text(
            Path::new("source.tsx"),
            "<svg:rect.x />;\niso(`entity After`);",
        );
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].iso_literal_text, "entity After");
    }

    #[test]
    fn commented_literal_is_skipped() {
        let source = "// export const Foo = iso(`field Pet.fullName { id }`)(";
        assert_eq!(extract(source), vec![]);
    }

    #[test]
    fn commented_literal_does_not_hide_a_later_one() {
        let source = "\
// export const Foo = iso(`field Pet.fullName { id }`)(
export const Bar = iso(`field Pet.bar { id }`)(";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(
            super::context(&extracted[0]).const_export_name,
            interned_export("Bar").wrap_some()
        );
        assert_eq!(extracted[0].iso_literal_text, "field Pet.bar { id }");
    }

    #[test]
    fn two_literals_in_one_file() {
        let source = "\
export const fullName = iso(`field Pet.fullName { id }`)(
iso(`loadable HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 2);
        assert_eq!(
            super::context(&extracted[0]).const_export_name,
            interned_export("fullName").wrap_some()
        );
        assert_eq!(super::context(&extracted[1]).const_export_name, None);
        assert_eq!(extracted[1].iso_literal_text, "loadable HomeRoute");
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
  iso(`loadable PetFavoritePhrase`);
});";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 2);
        assert_eq!(
            super::context(&extracted[0]).const_export_name,
            interned_export("HomeRoute").wrap_some()
        );
        assert_eq!(
            super::context(&extracted[0]).associated_js_function,
            AssociatedJsFunction::Present
        );
        assert_eq!(super::context(&extracted[1]).const_export_name, None);
        assert_eq!(extracted[1].iso_literal_text, "loadable PetFavoritePhrase");
        assert_eq!(
            super::context(&extracted[1]).associated_js_function,
            AssociatedJsFunction::Absent
        );
    }

    #[test]
    fn empty_backticks_are_not_extracted() {
        assert_eq!(extract("iso(``)"), vec![]);
    }

    #[test]
    fn const_without_export_has_no_name() {
        let source = "const Foo = iso(`loadable HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]).const_export_name, None);
    }

    #[test]
    fn extra_space_before_equals_preserves_the_export_name() {
        let source = "export const Foo  = iso(`loadable HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(
            super::context(&extracted[0]).const_export_name,
            interned_export("Foo").wrap_some()
        );
    }

    #[test]
    fn no_space_after_equals_preserves_the_export_name() {
        let source = "export const Foo =iso(`loadable HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(
            super::context(&extracted[0]).const_export_name,
            interned_export("Foo").wrap_some()
        );
    }

    #[test]
    fn trailing_comma_after_the_template() {
        let source = "iso(`loadable HomeRoute`,)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, "loadable HomeRoute");
        assert_eq!(super::context(&extracted[0]).call, IsoCall::FunctionCall);
    }

    #[test]
    fn function_call_without_close_paren() {
        let source = "iso(`loadable HomeRoute`";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(super::context(&extracted[0]).call, IsoCall::FunctionCall);
        assert_eq!(
            super::context(&extracted[0]).associated_js_function,
            AssociatedJsFunction::Absent
        );
    }

    #[test]
    fn whitespace_between_iso_and_backtick() {
        let source = "iso( `loadable HomeRoute`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, "loadable HomeRoute");
    }

    #[test]
    fn multiline_literal() {
        let source = "iso(`\nloadable HomeRoute\n`)";
        let extracted = extract(source);
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, "\nloadable HomeRoute\n");
        assert_eq!(
            &source[extracted[0].iso_literal_start_index.0
                ..extracted[0].iso_literal_start_index.0 + extracted[0].iso_literal_text.len()],
            extracted[0].iso_literal_text
        );
    }

    #[test]
    fn double_quoted_string_is_not_extracted() {
        assert_eq!(extract("iso(\"loadable HomeRoute\")"), vec![]);
    }

    #[test]
    fn double_slash_without_space_starts_a_comment() {
        let source = "//iso(`loadable HomeRoute`)";
        assert_eq!(extract(source), vec![]);
    }

    #[test]
    fn missing_parentheses_displays() {
        assert_eq!(
            TypeScriptHostError::MissingParentheses.to_string(),
            "You must call the iso function with parentheses. \"iso`...`\" is not supported"
        );
    }
}

#[cfg(test)]
mod memo_tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::{
        ClientId, CompilationProfile, FileSpan, HostLanguage, IsoLiteralExtraction,
        IsoLiteralStartIndex, IsographDb, LiteralSpan, WithFileSpan, extract_iso_literals,
        iso_literal_host_errors_in_file, iso_literal_parse_errors_in_file, parsed_iso_literal,
        parsed_iso_literals_in_file,
    };
    use isograph_parser::{
        AstError, DeclarationOrReference, EntityNameWrapper, IsoLiteralItem, IsographSemanticToken,
        ParseError, ParsedIsoLiteral, SelectableNameWrapper, UnparsedIsoLiteral, parse_iso_literal,
    };
    use prelude::Postfix;
    use span::Span;

    use super::{
        AssociatedJsFunction, IsoCall, TypeScriptHostError, TypeScriptHostLanguage,
        TypeScriptLiteralContext,
    };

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
        s.intern().to()
    }

    fn intern_file(
        db: &mut IsographDb<TestProfile>,
        path: RelativePathToSourceFile,
        contents: &str,
    ) {
        db.insert_disk_file(path, contents.to_owned());
    }

    fn interned_export(name: &str) -> common_lang_types::ConstExportName {
        name.intern().to()
    }

    fn name_span(
        extraction: &IsoLiteralExtraction<TypeScriptHostLanguage>,
        name: &str,
    ) -> FileSpan {
        let start = extraction.iso_literal_start_index.0
            + extraction
                .iso_literal_text
                .find(name)
                .expect("the fixture names it");
        FileSpan(Span::from_usize(start, start + name.len()))
    }

    fn one_literal(
        contents: &str,
    ) -> (
        IsographDb<TestProfile>,
        RelativePathToSourceFile,
        IsoLiteralExtraction<TypeScriptHostLanguage>,
        ParsedIsoLiteral,
    ) {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, contents);
        let extraction = extract_iso_literals(&db, client(), path)
            .as_ref()
            .and_then(|extractions| extractions.first())
            .expect("the fixture has one literal")
            .clone();
        let parsed = parsed_iso_literal(&db, extraction.iso_literal_text.clone()).clone();
        (db, path, extraction, parsed)
    }

    #[test]
    fn missing_disk_file_is_none() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(extract_iso_literals(&db, client(), path).is_none());
    }

    #[test]
    fn missing_then_present_extracts() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(extract_iso_literals(&db, client(), path).is_none());
        intern_file(&mut db, path, "iso(`loadable HomeRoute`)");
        let extracted = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, "loadable HomeRoute");
    }

    #[test]
    fn present_file_with_no_iso_is_empty() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "export const Foo = 1;");
        let extracted = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert!(extracted.is_empty());
    }

    #[test]
    fn one_exported_field() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let source = "export const fullName = iso(`field Pet.fullName { id }`)(";
        let text = "field Pet.fullName { id }";
        let start = source
            .find(text)
            .expect("the fixture contains the literal text");
        intern_file(&mut db, path, source);
        let extracted = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, text);
        assert_eq!(
            extracted[0].iso_literal_start_index,
            IsoLiteralStartIndex(start)
        );
        assert_eq!(
            super::context(&extracted[0]),
            TypeScriptLiteralContext {
                const_export_name: interned_export("fullName").wrap_some(),
                call: IsoCall::FunctionCall,
                associated_js_function: AssociatedJsFunction::Present,
            }
        );
    }

    #[test]
    fn two_literals() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let source = "\
export const fullName = iso(`field Pet.fullName { id }`)(
iso(`loadable HomeRoute`)";
        let first = "field Pet.fullName { id }";
        let second = "loadable HomeRoute";
        intern_file(&mut db, path, source);
        let extracted = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extracted.len(), 2);
        assert_eq!(
            extracted[0].iso_literal_start_index,
            IsoLiteralStartIndex(
                source
                    .find(first)
                    .expect("the fixture contains the first literal")
            )
        );
        assert_eq!(
            extracted[1].iso_literal_start_index,
            IsoLiteralStartIndex(
                source
                    .find(second)
                    .expect("the fixture contains the second literal")
            )
        );
        assert_eq!(extracted[1].iso_literal_text, second);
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
        intern_file(&mut db, path, "iso(`loadable HomeRoute`)");
        let extracted = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].iso_literal_text, "loadable HomeRoute");
        assert!(super::context(&extracted[0]).const_export_name.is_none());
    }

    #[test]
    fn absent_then_extract_is_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`loadable HomeRoute`)");
        db.remove_disk_file(path);
        assert!(extract_iso_literals(&db, client(), path).is_none());
    }

    #[test]
    fn parsed_loadable_has_no_errors() {
        let db = IsographDb::<TestProfile>::default();
        let parsed = parsed_iso_literal(&db, "loadable HomeRoute".to_owned());
        assert!(parsed.errors.is_empty());
        assert!(matches!(
            iso_literal_item(parsed),
            Ok(IsoLiteralItem::Loadable(_))
        ));
    }

    #[test]
    fn incomplete_loadable_has_a_parse_error() {
        let db = IsographDb::<TestProfile>::default();
        let parsed = parsed_iso_literal(&db, "loadable".to_owned());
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
                .any(|error| error.item == ParseError::Ast(AstError::EmptyLiteral))
        );
    }

    #[test]
    fn parsed_iso_literal_of_the_same_text_matches_after_unrelated_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let text = "loadable HomeRoute".to_owned();
        let first = parsed_iso_literal(&db, text.clone()).clone();
        let second = parsed_iso_literal(&db, text.clone()).clone();
        assert_eq!(first, second);
        intern_file(&mut db, intern_path("src/other.ts"), "export const x = 1;");
        let third = parsed_iso_literal(&db, text).clone();
        assert_eq!(first, third);
    }

    #[test]
    fn a_record_can_declare_a_key_named_kind() {
        let (_, _, extraction, parsed) = one_literal("iso(`struct User { kind: String }`)");
        assert!(
            TypeScriptHostLanguage::literal_errors(extraction.reference(), parsed.reference())
                .is_empty()
        );
    }

    #[test]
    fn tagged_template_is_missing_parentheses() {
        let (_db, _path, extraction, parsed) = one_literal("iso`loadable HomeRoute`");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            WithFileSpan::new(TypeScriptHostError::MissingParentheses, extraction.span())
                .wrap_vec()
        );
    }

    #[test]
    fn incomplete_loadable_is_a_parse_error() {
        let (db, path, extraction, parsed) = one_literal("iso(`loadable`)");
        assert!(!parsed.errors.is_empty());
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
        assert_eq!(
            iso_literal_host_errors_in_file(&db, client(), path).clone(),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn loadable_without_export_is_valid() {
        let (_db, _path, extraction, parsed) = one_literal("iso(`loadable HomeRoute`)");
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn field_without_export_is_missing_export() {
        let (_db, _path, extraction, parsed) = one_literal("iso(`field Pet.fullName { id }`)(");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            WithFileSpan::new(
                TypeScriptHostError::MissingExport {
                    suggested_name: SelectableNameWrapper("fullName".intern().to()),
                },
                name_span(&extraction, "fullName")
            )
            .wrap_vec()
        );
    }

    #[test]
    fn a_nested_selection_checks_the_output_name_after_an_unparsed_sibling() {
        let (_, _, extraction, parsed) = one_literal(
            "export const Page = iso(`field Option<Pet>.Page { as Some { 1, __proto__: id, safe: __proto__ } }`)(",
        );
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            WithFileSpan::new(
                TypeScriptHostError::ReservedSelectionName,
                name_span(&extraction, "__proto__"),
            )
            .wrap_vec()
        );
    }

    #[test]
    fn a_reserved_word_can_name_an_argument() {
        let (_db, _path, extraction, parsed) =
            one_literal("export const a = iso(`field Root.a(class: Number)`)(() => null)");
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn entity_without_export_is_missing_entity_export() {
        let (_db, _path, extraction, parsed) =
            one_literal("iso(`entity User`)<{ readonly id: string }>()");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            WithFileSpan::new(
                TypeScriptHostError::MissingEntityExport {
                    suggested_name: EntityNameWrapper("User".intern().to()),
                },
                name_span(&extraction, "User")
            )
            .wrap_vec()
        );
    }

    #[test]
    fn exported_entity_is_valid() {
        let (_db, _path, extraction, parsed) =
            one_literal("export const Whatever = iso(`entity User`)<{ readonly id: string }>()");
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn a_struct_without_an_export_is_valid() {
        let (_db, _path, extraction, parsed) = one_literal("iso(`struct Cursor(String)`);");
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn field_without_associated_function_is_missing_associated_function() {
        let (_db, _path, extraction, parsed) =
            one_literal("export const fullName = iso(`field Pet.fullName { id }`)");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            WithFileSpan::new(
                TypeScriptHostError::MissingAssociatedFunction,
                extraction.span()
            )
            .wrap_vec()
        );
    }

    #[test]
    fn nested_match_arms_check_typescript_output_names() {
        let source = "export const Page = iso(`field Pet.Page { match item { Some => match { Ok => { __proto__: id } } } }`)(";
        let (_, _, extraction, parsed) = one_literal(source);
        let errors = TypeScriptHostLanguage::literal_errors(&extraction, &parsed);
        assert!(matches!(errors.as_slice(), [error]
            if error.item == TypeScriptHostError::ReservedSelectionName
                && &source[error.location.0.as_usize_range()] == "__proto__"));
    }

    #[test]
    fn exported_field_with_associated_function_is_valid() {
        let (_db, _path, extraction, parsed) =
            one_literal("export const fullName = iso(`field Pet.fullName { id }`)(");
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn tagged_template_field_reports_parentheses_and_export_and_associated() {
        let (_db, _path, extraction, parsed) = one_literal("iso`field Pet.fullName { id }`");
        let span = extraction.span();
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            vec![
                WithFileSpan::new(TypeScriptHostError::MissingParentheses, span),
                WithFileSpan::new(
                    TypeScriptHostError::MissingExport {
                        suggested_name: SelectableNameWrapper("fullName".intern().to()),
                    },
                    name_span(&extraction, "fullName")
                ),
                WithFileSpan::new(TypeScriptHostError::MissingAssociatedFunction, span),
            ]
        );
    }

    #[test]
    fn host_error_span_is_the_extraction_span() {
        let (_db, _path, extraction, parsed) = one_literal("iso`loadable HomeRoute`");
        let errors = TypeScriptHostLanguage::literal_errors(&extraction, &parsed);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].location, extraction.span());
    }

    #[test]
    fn valid_extraction_has_no_errors() {
        let (_db, _path, extraction, parsed) = one_literal("iso(`loadable HomeRoute`)");
        assert!(parsed.errors.is_empty());
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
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
        let source = "const a = 1;\niso`loadable HomeRoute`";
        let (db, path, extraction, _parsed) = one_literal(source);
        assert_eq!(
            iso_literal_host_errors_in_file(&db, client(), path).clone(),
            WithFileSpan::new(TypeScriptHostError::MissingParentheses, extraction.span())
                .wrap_vec()
                .wrap_some()
        );
    }

    #[test]
    fn failed_field_parse_is_not_missing_export() {
        let (_db, _path, extraction, parsed) = one_literal("iso(`field`)(");
        assert!(!parsed.errors.is_empty());
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn a_whitespace_only_literal_is_not_missing_export() {
        let (_db, _path, extraction, parsed) = one_literal("iso(`  `)");
        assert_eq!(parsed.item, UnparsedIsoLiteral::Empty.wrap_err());
        assert!(TypeScriptHostLanguage::literal_errors(&extraction, &parsed).is_empty());
    }

    #[test]
    fn tagged_template_incomplete_loadable_is_parentheses_only() {
        let (db, path, extraction, parsed) = one_literal("iso`loadable`");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(&extraction, &parsed),
            WithFileSpan::new(TypeScriptHostError::MissingParentheses, extraction.span())
                .wrap_vec()
        );
        assert!(
            !iso_literal_parse_errors_in_file(&db, client(), path)
                .as_ref()
                .expect("the test interned this path")
                .is_empty()
        );
    }

    #[test]
    fn missing_disk_file_has_no_parsed_iso_literals_in_file() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(parsed_iso_literals_in_file(&db, client(), path).is_none());
    }

    #[test]
    fn present_file_with_no_iso_has_empty_parsed_iso_literals_in_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "export const Foo = 1;");
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert!(literals.is_empty());
    }

    #[test]
    fn one_loadable_is_one_pair() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`loadable HomeRoute`)");
        let extract = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].0, extract[0]);
        assert!(literals[0].1.errors.is_empty());
        assert!(matches!(
            iso_literal_item(&literals[0].1),
            Ok(IsoLiteralItem::Loadable(_))
        ));
        assert_eq!(literals[0].1.tokens[0].item, IsographSemanticToken::Keyword);
        assert_eq!(
            literals[0].1.tokens[0].location,
            Span::from_usize(0, 8).wrap_some()
        );
        assert_eq!(
            literals[0].1.tokens[1].item,
            IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
        );
    }

    #[test]
    fn incomplete_loadable_keeps_the_keyword_token() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`loadable`)");
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert!(!literals[0].1.errors.is_empty());
        assert_eq!(literals[0].1.tokens[0].item, IsographSemanticToken::Keyword);
    }

    #[test]
    fn empty_backticks_are_empty_parsed_iso_literals_in_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(``)");
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert!(literals.is_empty());
    }

    #[test]
    fn newline_only_literal_is_empty_literal() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`\n`)");
        let extract = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extract.len(), 1);
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(literals.len(), 1);
        assert!(
            literals[0]
                .1
                .errors
                .iter()
                .any(|error| error.item == ParseError::Ast(AstError::EmptyLiteral))
        );
        assert!(literals[0].1.tokens.is_empty());
    }

    #[test]
    fn space_only_literal_is_empty_literal() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(` `)");
        let extract = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extract.len(), 1);
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(literals.len(), 1);
        assert!(
            literals[0]
                .1
                .errors
                .iter()
                .any(|error| error.item == ParseError::Ast(AstError::EmptyLiteral))
        );
        assert!(literals[0].1.tokens.is_empty());
    }

    #[test]
    fn two_literals_are_two_pairs() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(
            &mut db,
            path,
            "iso(`loadable HomeRoute`)\niso(`field User.Avatar { name }`)",
        );
        let extract = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(literals.len(), 2);
        assert_eq!(literals[0].0, extract[0]);
        assert_eq!(literals[1].0, extract[1]);
    }

    #[test]
    fn multiline_field_has_keyword_then_name() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`\nfield User.Avatar {\n  name\n}\n`)");
        let literals = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        let parsed = &literals[0].1;
        let field = parsed
            .tokens
            .iter()
            .find(|token| token.item == IsographSemanticToken::Keyword)
            .expect("field is a Keyword token");
        let interior = &literals[0].0.iso_literal_text;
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
    fn prefix_with_newline_moves_start_index_and_keeps_tree() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "iso(`loadable HomeRoute`)";
        intern_file(&mut db, path, contents);
        let before = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        let prefix = "const x = 1;\n";
        intern_file(&mut db, path, &(prefix.to_owned() + contents));
        let after = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        assert_ne!(before, after);
        assert_eq!(
            after[0].0.iso_literal_start_index,
            IsoLiteralStartIndex(before[0].0.iso_literal_start_index.0 + prefix.len())
        );
        assert_eq!(before[0].1, after[0].1);
        assert_eq!(
            parsed_iso_literal(&db, after[0].0.iso_literal_text.clone()),
            &before[0].1
        );
    }

    #[test]
    fn prefix_with_emoji_is_a_byte_offset() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "iso(`loadable HomeRoute`)";
        intern_file(&mut db, path, contents);
        let prefix = "const x = \"😀\";\n";
        let prefixed = prefix.to_owned() + contents;
        intern_file(&mut db, path, &prefixed);
        let after = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(
            after[0].0.iso_literal_start_index,
            IsoLiteralStartIndex(
                prefixed
                    .find("loadable")
                    .expect("the fixture contains loadable")
            )
        );
    }

    #[test]
    fn append_after_the_literal_is_eq() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "iso(`loadable HomeRoute`)";
        intern_file(&mut db, path, contents);
        let before = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        intern_file(&mut db, path, &(contents.to_owned() + "\nconst y = 1;\n"));
        let after = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(before.as_slice(), after.as_slice());
        let extract = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(extract[0], before[0].0);
    }

    #[test]
    fn context_only_rename_is_neq_with_same_tree() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(
            &mut db,
            path,
            "export const Home = iso(`loadable HomeRoute`)",
        );
        let extract_before = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        let before = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        intern_file(
            &mut db,
            path,
            "export const Page = iso(`loadable HomeRoute`)",
        );
        let extract_after = extract_iso_literals(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        let after = parsed_iso_literals_in_file(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        assert_ne!(extract_before, extract_after);
        assert_ne!(
            super::context(&extract_before[0]).const_export_name,
            super::context(&extract_after[0]).const_export_name
        );
        assert_ne!(before, after);
        assert_eq!(
            before[0].0.iso_literal_start_index,
            after[0].0.iso_literal_start_index
        );
        assert_eq!(before[0].1, after[0].1);
    }

    #[test]
    fn remove_disk_file_clears_parsed_iso_literals_in_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`loadable HomeRoute`)");
        assert!(parsed_iso_literals_in_file(&db, client(), path).is_some());
        db.remove_disk_file(path);
        assert!(parsed_iso_literals_in_file(&db, client(), path).is_none());
    }

    fn shifted_parse_errors(
        text: &str,
        start: IsoLiteralStartIndex,
    ) -> Vec<WithFileSpan<ParseError>> {
        parse_iso_literal(text)
            .errors
            .into_iter()
            .map(|error| error.map_location(|location| LiteralSpan(location).in_file(start)))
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
        intern_file(&mut db, path, "iso(`loadable`)");
        let expected = shifted_parse_errors("loadable", IsoLiteralStartIndex("iso(`".len()));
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
        intern_file(&mut db, path, "iso(`loadable`)");
        let before = iso_literal_parse_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        let prefix = "const x = 1;\n";
        intern_file(&mut db, path, format!("{prefix}iso(`loadable`)").as_str());
        let after = iso_literal_parse_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        assert!(!before.is_empty());
        assert_eq!(
            before,
            shifted_parse_errors("loadable", IsoLiteralStartIndex("iso(`".len()))
        );
        assert_eq!(
            after,
            shifted_parse_errors(
                "loadable",
                IsoLiteralStartIndex(prefix.len() + "iso(`".len())
            )
        );
    }

    #[test]
    fn iso_literal_parse_errors_cover_every_literal_in_the_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let first = "iso(`loadable`)";
        let separator = ";\n";
        intern_file(
            &mut db,
            path,
            format!("{first}{separator}iso(` `)").as_str(),
        );
        let second_start = IsoLiteralStartIndex(first.len() + separator.len() + "iso(`".len());
        let expected = shifted_parse_errors("loadable", IsoLiteralStartIndex("iso(`".len()))
            .into_iter()
            .chain(shifted_parse_errors(" ", second_start))
            .collect::<Vec<_>>();
        assert!(
            expected
                .iter()
                .any(|error| error.item == ParseError::Ast(AstError::EmptyLiteral))
        );
        assert_eq!(
            iso_literal_parse_errors_in_file(&db, client(), path).as_ref(),
            expected.reference().wrap_some()
        );
    }

    #[test]
    fn iso_literal_parse_errors_follow_each_clients_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`loadable HomeRoute`)");
        db.set_editor_buffer(ClientId(1), path, "iso(`loadable`)".to_owned());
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
    fn should_include_source_file_includes_ts_tsx_js_jsx() {
        use std::path::Path;

        use isograph_compiler::IncludeFile;

        for path in [
            "src/a.ts",
            "src/a.tsx",
            "src/a.js",
            "src/a.jsx",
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
        for path in [
            "src/a.rs",
            "src/a.json",
            "src/a.mjs",
            "src/a.mts",
            "src/a.graphql",
            "",
        ] {
            assert_eq!(
                TypeScriptHostLanguage::should_include_source_file(Path::new(path)),
                IncludeFile::Skip,
                "{path}"
            );
        }
    }
}
