# Pico

Pico is a Rust library for incremental computation. We wrote it for the Isograph compiler and language server. You can use it independently of Isograph.

Suppose you hover over two names in the same file. The language server needs to look up two positions, but it only needs to parse the file once.

```text
hover(file, line 3, column 8)  -> parse(file) -> file_text(file)
hover(file, line 3, column 15) -> parse(file) -> file_text(file)
```

If you cache the result of `hover`, the second request misses the cache. If you cache the result of `parse`, both requests can use it. The question is when to throw that result away.

With Pico, you mark `parse` with `#[memo]` and read the file text from a database. Pico records which inputs each call reads. When you edit a file, you update the database. The next time someone asks for a parse, Pico checks whether it can reuse the previous result.

## What happens after an edit?

Consider a Markdown editor that shows a list of section headings. You can spend an hour editing the body of a section without changing the list.

For a crate alongside [`pico`](Cargo.toml) and [`pico_macros`](../pico_macros/Cargo.toml) in this workspace, the dependencies look like this. The `#[memo]` macro emits a call to `tracing::debug_span!`, so the crate using the macro needs a direct dependency on `tracing`.

```toml
[dependencies]
pico = { path = "../pico" }
pico_macros = { path = "../pico_macros" }
tracing = { workspace = true }
```

```rust
use pico::{Database, SourceId, Storage};
use pico_macros::{Db, Source, memo};

#[derive(Db, Default)]
struct Editor {
    storage: Storage<Self>,
}

#[derive(Clone, PartialEq, Eq, Source)]
struct Document {
    #[key]
    path: &'static str,
    text: String,
}

#[memo]
fn headings(db: &Editor, id: SourceId<Document>) -> Vec<String> {
    db.get(id)
        .text
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(str::to_owned)
        .collect()
}

#[memo]
fn outline(db: &Editor, id: SourceId<Document>) -> String {
    headings(db, id).join(" / ")
}

fn main() {
    let mut db = Editor::default();
    let guide = |text: &str| Document {
        path: "guide.md",
        text: text.to_owned(),
    };

    let id = db.set(guide("## Setup\nInstall Rust.\n## Usage"));
    assert_eq!(outline(&db, id), "Setup / Usage");

    db.set(guide("## Setup\nInstall Rust and Cargo.\n## Usage"));
    assert_eq!(outline(&db, id), "Setup / Usage");

    db.set(guide("## Setup\nInstall Rust and Cargo.\n## Examples"));
    assert_eq!(outline(&db, id), "Setup / Examples");
}
```

The first call to `outline` runs both functions. Pico records that `outline` read the result of `headings` and that `headings` read the document.

The second `db.set` changes a paragraph. Neither function runs during the write. On the next call to `outline`, Pico runs `headings` again. The new vector compares equal to the old one, so Pico reuses the string without running the body of `outline`.

Suppose a second memo uses `headings` to build a search index. By the time you ask for the index, `outline` has already caused `headings` to run again. How does Pico know the index is still current?

Pico records two revision numbers for each result. After the paragraph edit, it advances `time_verified` for `headings` but leaves `time_updated` alone. The index still depends on the same version of the headings. Keeping the earlier revision when the values compare equal is called [backdating](src/execute_memoized_function.rs).

The last edit renames a section. This time the vector changes, so Pico runs `outline` too.

## What belongs in the database?

A source holds an input your application supplies. The source type and its `#[key]` field identify the input. All three writes above update the same document, so the original `SourceId<Document>` works after each edit.

- `db.get(id)` borrows the source. It panics if the source is absent, as it is after `db.remove(id)`.
- `db.try_get(id)` returns an `Option`. A memo that reads a [missing key](tests/absent_source/try_get.rs) depends on that key. Setting it later can change the result.
- `#[derive(Singleton)]` gives a source one value per database. A memo can read it with `db.get_singleton::<Config>()`.

A memo computes a value from its arguments and the inputs it reads. The function body returns an owned value. The macro changes what the caller gets back. For example, `outline(&db, id)` returns a `&String` borrowed from `db`.

If `headings` opens `guide.md` itself, Pico has no record of the read and can keep returning stale headings. A file watcher can read the file and call `db.set` instead.

## How long do results stay cached?

Pico keeps cached results until you call `db.run_garbage_collection()`. By default, [collection](src/garbage_collection.rs) keeps the 10,000 most recently used distinct top-level calls and the results they depend on. A top-level call is one made outside any other memo. You can choose a different capacity with `Storage::new_with_capacity`. Collection leaves sources alone. Only your application removes them.

## Further reading

The [original Pico write-up](https://github.com/isographlabs/isograph/commit/0d2745d09) traces a call from type checking through parsing to the source text. It describes an earlier version of the API. Pico borrows its approach to incremental computation from [Salsa](https://github.com/salsa-rs/salsa).
