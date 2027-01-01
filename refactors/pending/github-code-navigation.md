# Repository navigation for the GitHub demo

The repository browser helps a reader find a subsystem, follow a symbol across packages and open the source behind a claim. The proposed repository home opens on `Components` when it has a map for the selected commit. `Files` opens the Git tree at that same commit. Both views lead to the same source links and offer `Search code` and `Ask about this code`. A reviewer can use those actions from a pull request and return to the same hunk and draft. [GitHub demo](./github-demo.md)

## What existing browsers demonstrate

Mitchell Hashimoto asked for a browseable view of related subsystems and a search agent that links to the source it used. The prototype he pointed to clusters files by topic and shows the paths behind each group. A topic cluster can tell a reader where to start. A package manifest can establish that one crate depends on another, and a language index can establish that a particular call resolves to a particular function. Those facts answer different questions, so the proposed browser exposes the evidence for each. [Hashimoto's February 16 post](https://x.com/mitchellh/status/2023497187288907916), [Browse code by meaning](https://haskellforall.com/2026/02/browse-code-by-meaning)

Sourcegraph offers language-aware navigation alongside text matches and documents the limits of partial coverage across revisions. Its Deep Search opens cited files in a preview from which the reader can follow more symbols. GitLab's Orbit-based navigation gives a symbol incoming and outgoing calls and limits coverage to the default branch. That limit would leave a reviewer without the proposed code precisely when they need it. Searchfox shows relationships across hand-written IDL and generated bindings, with explicit actions for each target. The demo applies the same distinction to an iso literal, its generated parameter type and its generated execution plan. [Sourcegraph Code Navigation](https://sourcegraph.com/docs/code-navigation), [Deep Search file previews](https://sourcegraph.com/changelog/deep-search-code-navigation), [GitLab code navigation](https://docs.gitlab.com/user/project/code_navigation/), [Searchfox context menu](https://firefox-source-docs.mozilla.org/contributing/searchfox/context_menu.html)

## How a reader finds a component

At the repository level, a component describes a job the code does. The `Language server` component in i2 includes LSP request dispatch, handlers and editor-facing fixtures. Its core package is `isograph_lsp`, but the request enters through `isograph_cli` and some handler decisions come from `isograph_compiler`. The component lists those entry points with a short description and a source link. It shows the package for every entry. One file can appear in more than one component. Opening the file from either component selects the same path at the same commit. A path filter always refers to the Git tree.

For the public tour, a small reviewed map can cover Language server, Compiler, GraphQL plugin, Runtime and the demos. A Cargo workspace can supply a package list and declared dependencies for other checkouts of the repository even if nobody has written a component map. An inferred grouping could add task-oriented labels when no maintainer map exists. It would need to show its candidate paths and mark the grouping as inferred. A grouping can suggest what to open without supplying call, ownership or reachability claims. A repository whose available data supports only paths starts on `Files` and reports that component browsing is unavailable at that commit. Search remains available there.

`Search code` accepts a known path, a symbol or literal text. Path results come from the selected Git tree. A symbol result shows its qualification, such as `isograph_compiler::introduced_name_location`, with its language, package and definition. A literal search for `*await` finds every matching occurrence within the searched scope. `Ask about this code` starts an investigation. For example, `What decides where go to definition on *await lands?` can start with the LSP request, follow its call into the compiler, then find a fixture that asserts the returned location. An answer lists those source links next to each claim and opens the selected range in the ordinary code preview. `How this was found` shows the searches and files used for the answer. Each search can be run directly with the same repository, commit and filters. When an investigation stops, its results report the files and scopes it covered. A reader can cancel a running investigation while continuing to browse source.

```text
isographlabs / isograph                    i2 at 03d9d70091 [Revision]
[Components] [Files]                      [Search code] [Ask about this code]

Language server                           Ask about this code
  Request dispatch                        What decides where go to definition on *await lands?
  Go to definition
  Hover and references                    The LSP handler asks the compiler for the name's span.
Compiler                                    [definition.rs:96] [enclosing_types.rs:73]
GraphQL plugin                            The fixture expects both requests to return the same span.
Runtime                                     [main.ts.input:2] [responses.expected:1]
Demos
                                         [How this was found] [Open source]
Go to definition
  Request handler     isograph_cli         state.rs:259
  Definition lookup   isograph_lsp         definition.rs:24
  Scope lookup        isograph_compiler    enclosing_types.rs:73
```

The revision stays visible above the answer and the code. Selecting a citation opens a preview beside the results on a wide screen. A narrow screen opens the preview on its own and offers `Back to results` at the top. The browser restores the selected result and its reading position. The same controls work without a symbol's hover menu. Search results remain navigable while an answer is in progress. An answer from an earlier search cannot replace the active results after the reader switches revisions.

## From a real pull request into the code

[PR 2526](https://github.com/isographlabs/isograph/pull/2526) added go to definition for `*await` before a field. Its original comparison used base `8bc92fbb26` and head `03d9d70091`. The reviewer opens the new line in `definition.rs` and selects `Explore symbol` on `introduced_name_location`. The right pane opens on the head commit with the use selected. The same action on a removed base line opens the base commit. `Back to diff` returns the reviewer to the originating side, line, scroll position and draft. A new PR head shows a separate `View latest changes` action. The open source link continues to point to the commit the reviewer was reading.

```text
PR #2526 / Files                 Base 8bc92fbb26 | Head 03d9d70091
definition.rs                    Explore at head 03d9d70091
New line 96                      [Back to diff] [Copy source link]

Node::LayerNameWrapper(name)     introduced_name_location          Rust function
  => in_literal(                 Definition                        isograph_compiler
       introduced_name_location   enclosing_types.rs:73            [Open source]
         (name)?),                 Called from definition.rs:96     [Open call]
                                 Calls introducing_type             [Open function]
                                 [Show evidence]                   [Find occurrences]
```

The function pane makes each relationship independently inspectable.

- The `GotoDefinition` request is registered in `isograph_cli` with `adapter::definition_response`. The adapter calls `isograph_lsp::definition_at_lsp_position` and converts its result to LSP locations. The request registration and the call site are separate jumps. [Request registration](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_cli/src/state.rs#L259), [Adapter call](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_cli/src/adapter.rs#L115)
- The LSP handler resolves the position to a syntax node. For `LayerNameWrapper` it asks `isograph_compiler::introduced_name_location` for the span. The function is re-exported from the compiler crate root. `Definition` opens the implementation, with `Public export` available as a separate link. A package row shows the declared dependency and links to `Cargo.toml`. [Handler](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_lsp/src/definition.rs#L24), [Call site](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_lsp/src/definition.rs#L96), [Public export](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_compiler/src/lib.rs#L59), [Declared dependency](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_lsp/Cargo.toml#L10)
- The compiler follows enclosing types and finds the matching introduced name. For the use in the fixture, the span belongs to the `*await` in `Async(*await)`. Validation also calls `introducing_type`. A reviewer can find that shared caller by opening `introducing_type` and selecting `Called by`. [Compiler lookup](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_compiler/src/enclosing_types.rs#L73), [Validation call](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_compiler/src/validation/entries_before_field.rs#L37)
- The reviewer can open the changed fixture beside the implementation. The requests put the cursor on the `*await` use and declaration respectively. Both expected responses give the range starting at line 1, character 50 and ending at character 56 in zero-based LSP coordinates. The source preview highlights the first `*await` on displayed line 2. A fixture row links to the input and expectation. A passing-run claim would also need a check result for that revision. [Fixture source](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_cli/tests/fixtures/lsp/name-before-a-field/main.ts.input#L2), [Expected responses](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/crates/isograph_cli/tests/fixtures/lsp/name-before-a-field/responses.expected#L1)

The upstream checkout registers go to definition directly in the LSP server. The i2 adapter makes the correct entry point different at the revision under review. A component summary copied from another branch could send a reader to the wrong file even when it describes the same editor command. [Upstream request registration](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_lsp/src/server.rs#L254)

## The dependency explorer

The explorer starts with one symbol and shows one hop of incoming and outgoing relations. Each row says what connects the locations and who established the relation. A compiler or language index can resolve a call, a reference or an iso selection. A manifest can establish a package dependency. A generator can establish that an artifact came from a declaration. A documented or inferred relationship can suggest a place to read. A text match can show the matching range. A reference list can contain imports and types as well as calls. The view preserves the actual relation in each case. `Show evidence` opens the source and target ranges for a resolved call, or the manifest entry for a package dependency. `Inferred` opens the source used to suggest a relationship. A model can summarize the evidence. The evidence comes from the tool or file that supports the claim.

The Presidents demo supplies a generated-to-source example. `President.RevealFunFact` declares the nested `fn` `loadFacts`, which selects `President.funFact`. `Definition` on the selected `funFact` opens the iso declaration in `data-layer/fields.ts` where its function calls the cache. `Generated parameter type` on `President.RevealFunFact` opens `param_type.ts`, where `data.loadFacts` returns an item and its cleanup. `Generated plan` opens the `loadFacts` step in the checked-in loadable. The plan imports the resolver, which also gives a reader a path back to the authored component. The source panel identifies the generated file and shows the relation and the supporting import or generator record. Folder conventions alone can label a likely artifact, and `Find occurrences` can still locate a matching field when its generator record is missing. A build artifact outside Git can open only when the service has the artifact for that revision and the reader has access to it. [Component](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/demos/presidents/src/application/components/RevealFunFact.tsx#L11), [Field definition](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/demos/presidents/src/data-layer/fields.ts#L57), [Generated parameter type](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/demos/presidents/src/__isograph/entities/President/fields/RevealFunFact/param_type.ts#L7), [Generated plan](https://github.com/isographlabs/isograph/blob/03d9d7009148b85bcd2b59a5e23b93cb9a732eb8/demos/presidents/src/__isograph/loadables/108f2bd260eae3c5/loadable.ts#L1476)

Exact-commit semantic results show the symbol, the indexed project and the commit. `Coverage` reports the projects searched, unavailable projects and any truncation. A resolved call from one project is useful when the rest of the repository is unindexed. An empty references result in that case reads `No references found in the indexed projects` and offers `Find occurrences`. When multiple definitions are available, the pane lists each one with its package or scope. A name match never decides which definition is active. A recent index from another commit can be listed under `Open indexed revision` with that commit shown on the control. The proposed first version avoids translating positions from a nearby commit. A valid range mapping by itself cannot prove that a changed import or feature setting still resolves the same symbol.

If the PR head has no index, `Find occurrences` uses the selected head's tree or the available patches. The same scope choices appear for path and text queries. A path query for `lsp_proxy.rs` on the head tree can reach the unchanged file under `crates/isograph_cli/src` even when the patch search returns no such path. The UI reports `Searched available PR patches` when the tree is unavailable, and `Search stopped after …` when coverage is incomplete. Only a completed search of the stated scope can report no text matches. If the app cannot read the selected commit, the previous search results stay tied to their original revision. The reader can explicitly open an available commit. GitHub Git Trees can return truncated recursive listings, so path search needs to disclose partial enumeration or read the subtrees before claiming complete results. [Git Trees API](https://docs.github.com/en/rest/git/trees#get-a-tree), [Sourcegraph revision coverage](https://sourcegraph.com/docs/code-navigation/precise-code-navigation#coverage-and-revisions)

Private repositories use the same scopes, limited to the content the installation and current viewer can read. Opening citations, querying indexes and reading cached answers all require that access. A denied or unavailable dependency produces `Dependency source unavailable` without disclosing a private target path, excerpt, symbol count or search transcript. Agent search requires a repository and model configuration authorized to process that content. If agent search is unavailable, the existing path, text and index controls still use whatever sources the viewer can read. Private investigations remain in the viewer's session in the proposed demo. A shared source permalink requires the recipient to have access to the underlying file. [Demo access design](./github-demo.md#access-and-identity)

## What the Isograph explanation reveals

With `Show how Isograph works` enabled, `Why did only these relationships load?` opens beside the explorer's heading. The panel shows which selected fields give the page its repository, commit and source context, and which nested `fn` runs when the reader expands `Called by`. The heading and source stay usable when the relation request fails. Closing the explorer releases the result of that nested `fn`. A second example, `Why does this say Find occurrences?`, shows the TypeScript branch for the available navigation data. The examples use the public PR fixture and links to the deployed client's source and generated types. Turning the switch off hides the explanation controls and preserves the current code selection and review draft.

The following TypeScript sketches the data the client receives after validating a response. A `DefinitionLookup` has enough information to choose the action and display its evidence. `coverage` on a resolved result describes the projects indexed for its commit. `coverage` on an occurrences result describes the files scanned at its commit. Both values need an explicit complete or partial state. An unavailable result has no target to open.

```tsx
type DefinitionLookup =
  | {
      readonly kind: 'Resolved';
      readonly definitions: ReadonlyArray<Definition>;
      readonly coverage: IndexCoverage;
    }
  | {
      readonly kind: 'Occurrences';
      readonly matches: ReadonlyArray<SourceRange>;
      readonly coverage: TextCoverage;
    }
  | { readonly kind: 'Unavailable'; readonly reason: LookupUnavailable };

function DefinitionAction({ lookup }: { readonly lookup: DefinitionLookup }) {
  switch (lookup.kind) {
    case 'Resolved':
      return <OpenDefinition definitions={lookup.definitions} coverage={lookup.coverage} />;
    case 'Occurrences':
      return <FindOccurrences matches={lookup.matches} coverage={lookup.coverage} />;
    case 'Unavailable':
      return <LookupStatus reason={lookup.reason} />;
  }
}
```

`DefinitionLookup` is an authored type. The explanation can remove the selection for `coverage` in a checked teaching example, show that `coverage` disappeared from the generated input type, and show the TypeScript diagnostic where the resolver reads that input to construct the authored value. The backend establishes the index provenance, verifies the commit and enforces access. An explanation can also show the difference between opening a repository route through a top-level `fn` and expanding related locations through a nested `fn`. Both fit the existing language. [Isograph mental model](../../docs-website/docs/design-docs/mental-model.md#fn)

## What the prototype would establish

The proposed first tour uses the public i2 revision and PR above. It lets a reader reach the compiler function from the component list, a direct symbol search, the PR hunk and an answer citation. Each route reaches the same source when it has resolved the same symbol at the same commit. The tour also includes a head with only patches available so the reader can see an occurrence search state without confusing it with a definition. The public examples establish whether the interface makes evidence and revision legible. Arbitrary-repository component inference and private-repository indexing remain separate service choices.
