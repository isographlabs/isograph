use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, IsoLiteralStartIndex, IsographDb, parsed_iso_literal,
    selectable_kinds_in_literal,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::line_index::iso_literal_line_index;
use crate::markdown::{comment_tokens, document_iso_literals};
use crate::semantic_tokens::{LiteralTokens, lsp_semantic_tokens};

#[memo]
pub fn lsp_semantic_tokens_for_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<lsp_types::SemanticToken>> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    let literals = literals.iter().map(|literal| {
        let tokens = LiteralTokens {
            start: literal.iso_literal_start_index,
            tokens: parsed_iso_literal(db, literal.iso_literal_text.clone())
                .tokens
                .as_slice(),
            selectable_kinds: selectable_kinds_in_literal(
                db,
                client,
                literal.iso_literal_text.clone(),
            )
            .as_slice(),
        };
        (literal.span().0.start, tokens)
    });
    let comments = comment_tokens(db, client, path)
        .as_ref()?
        .iter()
        .map(|comment| {
            let location = comment
                .location
                .expect("a comment is in the text of its file");
            let tokens = LiteralTokens {
                start: IsoLiteralStartIndex(0),
                tokens: std::slice::from_ref(comment),
                selectable_kinds: &[],
            };
            (location.start, tokens)
        });
    let mut tokens = literals.chain(comments).collect::<Vec<_>>();
    tokens.sort_by_key(|(start, _)| start.dereference());
    lsp_semantic_tokens(index, tokens.into_iter().map(|(_, tokens)| tokens)).wrap_some()
}

#[cfg(test)]
mod tests {
    use crate::test_profile::{TestProfile, source_path};
    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::{ClientId, IsographDb};
    use prelude::Postfix;

    use super::lsp_semantic_tokens_for_file;

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    fn intern_file(
        db: &mut IsographDb<TestProfile>,
        path: RelativePathToSourceFile,
        contents: &str,
    ) {
        db.insert_disk_file(path, contents.to_owned());
    }

    const KEYWORD: u32 = crate::semantic_tokens::LspTokenType::Keyword as u32;

    #[test]
    fn one_literal_encodes_loadable_as_keyword() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(
            &mut db,
            path,
            "export const Home = iso(`fn() => HomeRoute`)",
        );
        let lsp = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].token_type, KEYWORD);
        assert_eq!(lsp[0].length, 2);
        assert_eq!(
            lsp[0].delta_start,
            "export const Home = iso(`".encode_utf16().count() as u32
        );
    }

    #[test]
    fn two_iso_interiors_encode_both_loadables() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`fn() => A`)\niso(`fn() => B`)");
        let lsp = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        let mut keywords = lsp.iter().filter(|token| token.token_type == KEYWORD);
        let first = *keywords.next().expect("the first interior has `fn`");
        let second = *keywords.next().expect("the second interior has `fn`");
        assert!(keywords.next().is_none());
        assert_eq!(first.length, 2);
        assert_eq!(second.length, 2);
        assert_eq!(first.delta_start, "iso(`".encode_utf16().count() as u32);
        assert_eq!(second.delta_line, 1);
        assert_eq!(second.delta_start, "iso(`".encode_utf16().count() as u32);
    }

    #[test]
    fn empty_file_encodes_empty() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "");
        let lsp = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert!(lsp.is_empty());
    }

    #[test]
    fn space_only_literal_encodes_empty() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(` `)");
        let lsp = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert!(lsp.is_empty());
    }

    #[test]
    fn remove_disk_file_is_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`fn() => HomeRoute`)");
        assert!(lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path).is_some());
        db.remove_disk_file(path);
        assert!(lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path).is_none());
    }

    #[test]
    fn no_disk_file_is_none() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert!(lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path).is_none());
    }

    #[test]
    fn append_after_the_literal_keeps_encoded_tokens() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "export const Home = iso(`fn() => HomeRoute`)";
        intern_file(&mut db, path, contents);
        let before = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        intern_file(&mut db, path, &(contents.to_owned() + "\nconst y = 1;\n"));
        let after = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(&before, after);
    }

    #[test]
    fn prefix_increments_delta_line_and_keeps_delta_start() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let contents = "export const Home = iso(`fn() => HomeRoute`)";
        intern_file(&mut db, path, contents);
        let before = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        intern_file(&mut db, path, &("const x = 1;\n".to_owned() + contents));
        let after = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(after[0].delta_line, 1);
        assert_eq!(after[0].delta_start, before[0].delta_start);
        assert_eq!(after[0].token_type, KEYWORD);
        assert_eq!(after[0].length, 2);
    }

    #[test]
    fn context_only_export_rename_keeps_encoded_tokens() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(
            &mut db,
            path,
            "export const Home = iso(`fn() => HomeRoute`)",
        );
        let before = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path")
            .clone();
        intern_file(
            &mut db,
            path,
            "export const Page = iso(`fn() => HomeRoute`)",
        );
        let after = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(&before, after);
    }

    #[test]
    fn a_buffer_is_encoded_until_it_is_removed() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        intern_file(&mut db, path, "iso(`field Query.x { id }`)");
        db.set_editor_buffer(client(), path, "iso(`fn() => A`)".to_owned());
        let buffer = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the client has a buffer")
            .clone();
        assert_eq!(buffer[0].token_type, KEYWORD);
        assert_eq!(buffer[0].length, 2);
        db.remove_editor_buffer(client(), path);
        let disk = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the disk file is present");
        assert_eq!(disk[0].token_type, KEYWORD);
        assert_eq!(disk[0].length, 5);
    }

    fn markdown_tokens(contents: &str) -> Vec<lsp_types::SemanticToken> {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("README.md");
        db.open_editor_buffer(
            client(),
            path,
            isograph_compiler::DocumentLanguage::Markdown,
            contents.to_owned(),
        );
        lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .clone()
            .expect("the test interned this path")
    }

    #[test]
    fn an_iso_block_encodes_its_keyword_at_the_first_content_line() {
        let tokens = markdown_tokens("# Home\n\n```iso\n  fn() => HomeRoute\n```\n");
        assert_eq!(tokens[0].delta_line, 3);
        assert_eq!(tokens[0].delta_start, 2);
        assert_eq!(tokens[0].token_type, KEYWORD);
        assert_eq!(tokens[0].length, 2);
    }

    #[test]
    fn an_iso_literal_in_a_ts_block_encodes_its_keyword_inside_the_literal() {
        let line = "export const Home = iso(`fn() => HomeRoute`)";
        let tokens = markdown_tokens(&format!("Text\n\n```ts\n{line}\n```\n"));
        assert_eq!(tokens[0].delta_line, 3);
        assert_eq!(
            tokens[0].delta_start,
            "export const Home = iso(`".encode_utf16().count() as u32
        );
        assert_eq!(tokens[0].token_type, KEYWORD);
        assert_eq!(tokens[0].length, 2);
    }

    #[test]
    fn rust_json_and_prose_encode_nothing() {
        assert!(
            markdown_tokens(
                "fn() => A iso(`fn() => B`)\n\n```rust\nfn() => C\n```\n\n```json\n\"iso(`fn() => D`)\"\n```\n"
            )
            .is_empty()
        );
    }

    const SCHEMA: &str = "iso(`entity Query`) iso(`entity User`)
        iso(`field Query.viewer to User`) iso(`field User.name`)";

    fn type_and_modifiers(
        token: lsp_types::SemanticToken,
    ) -> (
        lsp_types::SemanticTokenType,
        Vec<lsp_types::SemanticTokenModifier>,
    ) {
        let legend = crate::semantic_token_legend();
        let modifiers = legend
            .token_modifiers
            .into_iter()
            .enumerate()
            .filter(|(index, _)| token.token_modifiers_bitset & 1 << index != 0)
            .map(|(_, modifier)| modifier)
            .collect();
        (
            legend.token_types[token.token_type as usize].clone(),
            modifiers,
        )
    }

    #[test]
    fn a_selectable_name_is_a_type_when_its_selectable_is_declared_with_to() {
        let mut db = IsographDb::<TestProfile>::default();
        intern_file(&mut db, intern_path("src/schema.ts"), SCHEMA);
        let path = intern_path("src/home.ts");
        intern_file(
            &mut db,
            path,
            "iso(`field Query.Home to User { viewer { name }, unknown }`)",
        );
        let lsp = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test interned this path");
        assert_eq!(
            [lsp[3], lsp[7], lsp[9], lsp[11]].map(type_and_modifiers),
            [
                (
                    lsp_types::SemanticTokenType::TYPE,
                    lsp_types::SemanticTokenModifier::DECLARATION.wrap_vec(),
                ),
                (lsp_types::SemanticTokenType::TYPE, vec![]),
                (lsp_types::SemanticTokenType::PROPERTY, vec![]),
                (lsp_types::SemanticTokenType::PROPERTY, vec![]),
            ]
        );
    }

    #[test]
    fn a_selection_in_a_markdown_ts_block_is_a_type_when_its_selectable_is_declared_with_to() {
        let mut db = IsographDb::<TestProfile>::default();
        intern_file(&mut db, intern_path("src/schema.ts"), SCHEMA);
        let path = intern_path("README.md");
        db.open_editor_buffer(
            client(),
            path,
            isograph_compiler::DocumentLanguage::Markdown,
            "```ts\niso(`field Query.Home { viewer }`)\n```\n".to_owned(),
        );
        let lsp = lsp_semantic_tokens_for_file::<TestProfile>(&db, client(), path)
            .as_ref()
            .expect("the test opened this document");
        assert_eq!(
            type_and_modifiers(lsp[5]),
            (lsp_types::SemanticTokenType::TYPE, vec![])
        );
    }
}
