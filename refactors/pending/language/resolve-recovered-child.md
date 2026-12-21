# Resolving a recovered child

Upstream `../isograph/crates/resolve_position_macros/src/resolve_position_macro.rs:249-261` descends through an iterator for a container with a located child. i2 adds `WithSpan` and the two-sided `ResolvePosition for Result` in `crates/resolve_position/src/lib.rs:133-154`. A missing child has no location. An absent enum body, for example, should leave the enum name navigable and leave the parse error at the missing syntax.

A field marked `#[resolve_field(ok)]` requests traversal of the successful child in `Result<WithSpan<T>, E>`. The error type is opaque to the macro. The derive peels outer containers with the existing iterator expansion. At the result it requires a spanned success type and uses the same expansion for `Result::iter`. The parent attributes apply to the inner child. A bare `#[resolve_field]` on `WithSpan<Result<T, E>>` still resolves both sides.

The parser distinguishes an absent optional part, a failed parse with no child to traverse and a parsed child. A failed body retains whether the declaration required a struct body or an enum body. The parse diagnostic has its own location.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
#[resolve_field(ok)]
pub body: Option<Result<WithSpan<EntityBody>, MissingBody>>,
```

The type parameter list, type argument list and selectable target use the same attribute. The success type carries the only child span in each case.
