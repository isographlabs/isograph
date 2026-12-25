# Walking resolution paths

[Upstream resolves one position](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/resolve_position_macros/src/resolve_position_macro.rs#L319-L344). Its handwritten [selection](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_lang_types/src/base_types.rs#L303-L323) forwards to the active variant. Its [type annotation](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs#L46-L58) stops where child spans run out.

Find References needs every occurrence. In `field Root.page { user { name } }`, the slot for `name`, the selection and the name can cover the same bytes. Looking up every offset would return the name four times for four bytes and miss both ancestors. A child can also overlap a sibling. We visit each structural occurrence once, including equal spans.

## What the caller gets

`ParsedIsoLiteral::for_each_path(&self, visit: impl for<'a> FnMut(WithSpan<IsographResolutionNode<'a>>))` visits the root first, then each subtree in depth-first preorder. The callback can capture mutable state. The walk sends no exit events. A caller that needs the enclosing selection reads the path's typed `.parent` links.

- A parsed literal starts at `IsoLiteralSlot`. A failed literal starts at `UnparsedChunkItems`, spanning the first through last recovered items as in [parse_stream](../../crates/isograph_parser/src/chunk.rs#L354-L370). An empty literal has no root.
- The [derive](../../crates/resolve_position_macros/src/resolve_position_macro.rs#L124-L220) uses the same annotated fields, wrapper handling and parent conversions for both operations. The walk visits a slot's item and any trailing unparsed input. A failed slot visits its recovery tree. A missing optional span, an unmarked field or a synthetic separator contributes no path.
- Transparent fields, enum payloads and the [handwritten wrappers](../../crates/resolve_position/src/lib.rs#L100-L157) forward to the active child. A `Result` with a spanned error visits that error. A `#[resolve_field(ok)]` error has no child.

## How long a path lives

`ResolvePosition::for_each_path<'a>(&'a self, parent: &dyn Fn() -> Self::Parent<'a>, span: Span, visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>))` starts at any subtree with its enclosing context. The parent closure builds the inline part of the path. At a recursive edge the derive keeps the parent path on the call stack until the entire child returns.

```rust
// from crates/resolve_position/src/lib.rs
pub enum PathLink<'a, T> {
    Owned(Box<T>),
    Borrowed(&'a T),
}
```

`PathLink` replaces the box at each recursive parent edge. It dereferences to `T`. Cursor lookup returns an owned chain so the result can outlive the call. A walk borrows the active parent instead, so each recursive step takes constant additional space and siblings reuse the enclosing path. A standard iterator would let a caller hold a path after the walk had discarded its parent.

## Who resolves names

[The reference index](../../crates/isograph_lsp/src/reference_index.rs#L27-L103) can filter out declarations and aliases, then resolve each name with [entity_or_selectable_of_node](../../crates/isograph_lsp/src/entity_or_selectable.rs#L29-L86). Schema uses stay in the per-file memo. Variable and type parameter uses stay local to the declaring literal. Unresolved selections must leave independent type names and sibling selections available. The first version may repeat semantic lookups along a deep path.

Rename already has the path for one occurrence. It checks only the enclosing selections for unique, editable definitions. The checks follow typed parents directly, replacing [SelectionTarget and the compiler callback](../../crates/isograph_compiler/src/selectable_for_path.rs#L255-L294). For [nested matches](https://github.com/isographlabs/isograph/blob/d2a0c5989a6ad21a24767daf7a3d56224a7ce11f/crates/isograph_lsp/src/definition.rs#L110-L129), `Off` belongs to the payload of `Some`. Rename must check the enclosing arm and field. The wildcard contributes no variant name.
