# Load plan generation and the merged tree

Status: under discussion. Nothing here is implemented. No implementation starts until the decisions below are settled.

This doc plans how the compiler builds the deduplicated tree of everything an entrypoint constructs, and how it emits `load_plan.ts` from that tree: first for REST (source-declared entities and fields, no network protocol), then for GraphQL. The target output is the hand-written plans in `demos/construction/src/__isograph/` and `demos/construction-dag/src/__isograph/`, consumed by `libs/isograph-runtime/src/loadPlan.ts`. Upstream paths are under `../isograph` (commit `e27306460`); `CMS` is `../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`.

## Current state

i2's merged map is a GraphQL request map.

- `field_selection_map` (`crates/isograph_compiler/src/merged_selection.rs:788`) inlines each selected client field's selection set into its selector with the arguments substituted (`client_field_contribution`, `:1221`; `substitute`, `:585`) and then drops the client field. A client pointer contributes nothing (`:1131`). A selection whose target is a source entity is an error (`TargetIsSourceEntity`, `:1160`).
- `CompletedSelectionMap::top_level` and `complete` (`:1511`, `:1549`) add the protocol's discriminator (`NetworkProtocol::discriminator`, `host_language.rs:213`) and identity selection to every selection set, turn refinement selectables into `Condition::SelectionEquals` (`:88`, `:1210`), and pin root entities to the record id `__ROOT` (`:1464`, `entrypoint.rs:25`). Response keys are normalization aliases (`SelectionKey::normalization_alias`, `:319`).
- `query_for_entrypoint` (`query.rs:64`) prints the query text and the normalization AST from that map. An entrypoint on a source entity is rejected (`entrypoint.rs:48`).

The map has no node for a client field, no source entity, no list, no item plan, and no construction order. Nothing in it can produce a load plan.

Upstream is not a usable base either:

- The key is `NormalizationKey` (`CMS:177-184`) with GraphQL variants baked in (`Discriminator`, `Id`, `InlineFragment(EntityName)`), and `MergedServerSelection::InlineFragment` (`CMS:76-82`) carries the comment "This is very GraphQL specific".
- `__typename`, `id`, `node`, `__refetch` and `__link` are hardcoded (`CMS:60-65`), and `__typename`/`id` are matched by string (`CMS:1364`, "HACK").
- Client fields are expanded and disappear (`merge_non_loadable_client_type`, `CMS:1291`, merged at `:1339`). `Link` fields are a no-op (`CMS:1022`).
- The merge mutates one map shared by every entrypoint (`generate_artifacts.rs:122`), with a push/pop traversal path in mutable state, clones the cached result on every reuse (`CMS:483-495`), has no memo, and "probably stack overflows" on recursion (`CMS:493-494`).
- The map is a `BTreeMap`, so the written selection order is lost (`CMS:33`).

## Decisions

Decided by the user:

- U1. One node kind. There is no `Condition`, refinement node, discriminator node, or `@include`/`@skip` node in the merged tree or the load plan. A refinement `asUser { ... }` is a field whose value is the record if it is a `User` and `null` otherwise, and the positions under it sit on that value. Null is handled by fields: a field whose record's backing data is `null` returns `null`. The runtime never skips a node; iso-type-annotations.md O6 is rejected.
- U2. The milestone order is REST load plans first, then the deduplicated merged tree as the input to GraphQL query generation.
- U3. Empty selection sets are valid, as upstream (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:897-903`): `field User.X {}` and `user {}` select nothing, and their `selects` is empty. A selection-set node over an empty selection set still waits for its record through the entity's carrier.
- U4. A `to T` selection without a selection set is valid: `bestFriend` selects the position's value, the backing data of the record, and creates no selection-set node. `bestFriend {}` selects a selection-set node with empty `selects`. Today's `MissingSelectionSet` (`merged_selection.rs:232`, `:1167`) does not apply to load plans.

Open, each with the held option:

- L1. The merged tree's key. Upstream keys a selection by name and substituted arguments plus GraphQL variants (`CMS:177-184`), and ignores the reader alias. Options: (record, selectable, composed arguments); that plus the alias; a path string. Held: a position is (parent record, selectable, composed arguments), with the key type `SelectionKey` (`merged_selection.rs:40`). An alias belongs to the selector, so two aliases of one field are one position. GraphQL's extra variants move into the GraphQL protocol (L8).
- L2. Client fields. Upstream and i2 expand a client field into its selector and drop it (`CMS:1291`, `merged_selection.rs:1221`). Options: expand and drop; keep the field as a position whose `reads` point at positions merged into the same record. Held: keep. Construction calls the field, so it is a node. Merging its selections into the record is what makes `Order.tax` and `Order.total` share one `subtotal`.
- L3. Protocol plug-in. REST has no protocol: every position is a source field, and node 0 is `identity`. GraphQL plugs in at two points and adds no node kind: the shape of a protocol selectable's position (value, record in this plan, or nested plan) and its field expression, and the nodes before the entrypoint's record (store-integration.md: `returnSelf`, then the request). Held. A nested plan reaches its field through `FieldInput.item` for source lists and store links alike, so store-integration.md's `linkedField(selection, plan)` becomes `linkedField(selection)`. One emission path covers both, and the field expression stops depending on a generated import.
- L4. Selection-set nodes. Upstream has none; its reader reads the store. Options: one `identity` node per selection site; one per distinct (record node, selects). Held: one per distinct pair, created at emission. Two equal selects produce equal values, so a second node only adds a second object that no reader can tell apart.
- L5. Item plans. Options for the cut: per selection site (iso-type-annotations.md O7); one list position per (record, field, arguments) whose item plan merges every selector's selection set (mutable-state.md decision 10). Held: one per position, because `friendedCount` and the rows must see the same pages. Two selectors that give one alias different selections are an error (`ItemAliasConflict`). The item plan's node 0 is `returnSelf` over the element the list field passes (iso-type-annotations.md O8 (a)). The item plan uses the outer plan's variables, a deviation from parameters.md P11 (a): a merged item plan holds selections from several literals, so "the variables of the literal holding the selection" names no single literal. Its file is the entrypoint's folder plus the path of positions (`Query/HomePage/user/friends/load_plan.ts`, as store-integration.md lays them out), because one field can be selected differently by two entrypoints.
- L6. Arguments. Upstream composes through `VariableContext::child_variable_context` (`../isograph/crates/isograph_schema/src/variable_context.rs:19-85`) and again at runtime in its reader. Held: the compiler composes once per position (parameters.md P2 (a)). An omitted argument takes the callee's default as a literal, as i2 does today (`merged_selection.rs:1260`). An entrypoint variable stays a `Variable`.
- L7. Order. Upstream prints in `BTreeMap` key order (`CMS:33`, `:177`). Options: key order; post-order from the plan's value, with each node's parent record before its selects and the selects in written order. Held: post-order. It is a dependency order, constructors run in the order the user wrote, and it reproduces three of the four hand-written plans exactly. In HomePage's plan, nodes 2 to 5 come out as `avatarUrl`, `Avatar`, `bestFriendId`, `bestFriend` instead of the hand-written `bestFriendId`, `bestFriend`, `avatarUrl`, `Avatar`.
- L8. `CompletedSelectionMap`. Options: keep it beside the merged tree (two merged representations and two walks with different dedupe rules); generalize it to hold client positions; replace it. Held: replace. The REST changes leave it untouched. The GraphQL change derives the operation from the merged tree's protocol positions and moves `MergedSelectionMap`, `CompletedSelectionMap`, `Condition`, `complete` and `normalization_ast` into `graphql_network_protocol`. `Condition` survives only there, printed as `... on T`. `NetworkProtocol` loses `discriminator`, `selectable_shape` and `CompositeShape`.
- L9. Memo graph. Upstream memoizes none of the merge (`generate_artifacts.rs:122`, `CMS:469-500`). Held: `field_template` per field declaration, as i2's `field_selection_map` is (`merged_selection.rs:788`), and `entrypoint_load_plans` per entrypoint. Deduplication spans the whole plan, so no memo finer than the entrypoint can own it. Editing `Avatar`'s literal re-runs `Avatar`'s template and every entrypoint plan that reaches `Avatar`, and nothing else.
- L10. Entrypoints. Upstream accepts only a client field and rejects a client pointer (`../isograph/crates/isograph_schema/src/memoized/entrypoint_access.rs:62-104`). i2 rejects source entities (`entrypoint.rs:48`) and accepts pointers. Held: an entrypoint on a source entity is valid, with node 0 `identity`; a client pointer entrypoint is an error, as upstream.
- L11. Cycles. Upstream recurses until the stack overflows (`CMS:493-494`). Held: a field that reaches itself through any chain of selections, `to` and list selections included, is `InlineCycle`, as i2 reports for inlining (`merged_selection.rs:1352`). Cost: a recursive component (`Comment.Thread { replies { Thread } }`) cannot be written. Allowing it needs a nested plan that refers to itself, which this doc does not plan.
- L12. A naming conflict between two pending docs. iso-type-annotations.md names node 0 of an item plan `element`; store-integration.md names the same function `returnSelf`. Held: `returnSelf`, which describes what the function does in both uses. iso-type-annotations.md's `element` is renamed.
- L15. A `to [T]` selection without a selection set (`friends`). The list field runs one item plan per element, and its value is the item plans' values. Options: (a) the item plan's value is node 0, the element's backing data, and a list position selected both bare and with a selection set is `ItemValueConflict`; (b) a bare selection gets its own list position, so the key gains whether the selection has a selection set; (c) a bare selection contributes nothing, and receives whatever the other selectors' item plan returns. Held: (a). (b) constructs the list field twice for two selectors, against L5; (c) gives a selector a value shaped by selections it did not write.
- L13. Import names. The hand-written plans import `name`, `avatarUrl` and so on unqualified. Held: generated imports are qualified (`import { name as User__name } from '../../../User'`), because two entities can each declare a field named `name` in different modules.

## The merged tree

```rust
// from crates/isograph_compiler/src/load_plan.rs (new)

/// The deduplicated positions of one load plan, before emission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedPlan {
    pub root: PlanRoot,
    /// The positions on the record node 0's value backs.
    pub record: MergedRecord,
    pub value: PlanValue,
}

/// What a plan's last node is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanValue {
    /// The entrypoint's field, a position on the root record.
    Position(SelectionKey),
    /// An item plan's value.
    Item(ItemValue),
}

/// The positions on one record, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergedRecord(BTreeMap<SelectionKey, MergedPosition>);

/// A field on a record, with composed arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedPosition {
    pub field: EntityNameAndSelectableName,
    /// The field's own selection set, on the same record. `None`: the declaration has none.
    pub reads: Option<SelectionSetView>,
    pub target: PositionTarget,
}

/// What sits on the position's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PositionTarget {
    /// No `to`: the value is opaque, and nothing sits on it.
    Value,
    /// `to T`: the value backs a record of this plan.
    Record(MergedRecord),
    /// `to [T]`: the field runs one item plan per element.
    Items(MergedItems),
}

/// The item plan of a list position: the positions on the element's record, and the item plan's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedItems {
    pub record: MergedRecord,
    pub value: ItemValue,
}

/// What an item plan returns (L15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemValue {
    /// Every selector selected the list without a selection set: node 0, the element's backing data.
    Element,
    /// The union of every selector's selection set.
    SelectionSet(SelectionSetView),
}

/// A selection set as one selector wrote it, resolved to positions. In written order, no alias twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionSetView(Vec<ViewEntry>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewEntry {
    pub alias: SelectionName,
    pub selection: ViewSelection,
    /// Where the selection is written; `ItemAliasConflict` reports it.
    pub location: DefinitionLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewSelection {
    /// The value of a position on this record: a field with no `to`, or a list field.
    Position(SelectionKey),
    /// A `to T` position with the selection set under it, which sits on the record the position's value backs.
    Record(RecordView),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordView {
    pub position: SelectionKey,
    pub selection_set: SelectionSetView,
}
```

`SelectionKey` (`merged_selection.rs:40`) is reused unchanged: `name` is the selectable, and `arguments` are composed, so every `MergedValue::Variable` in them names a variable of the plan.

Each field declaration's selection set is resolved once, before its variables have values:

```rust
// from crates/isograph_compiler/src/load_plan.rs (new)

/// A `field` declaration's variables and its selection set, every selection resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTemplate {
    pub variables: Vec<FieldVariable>,
    pub selection_set: Option<TemplateSelectionSet>,
}

/// In written order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateSelectionSet(pub Vec<TemplateSelection>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateSelection {
    pub alias: SelectionName,
    pub field: EntityNameAndSelectableName,
    /// One argument per variable the selected field declares: the value passed, or the variable's default. Variables
    /// in them are the declaring field's.
    pub arguments: MergedArguments,
    pub shape: TemplateShape,
    pub location: DefinitionLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateShape {
    Value,
    /// A `to T` selection. `Some`: the selection set under it, on `T`. `None`: selected without one (U4).
    Record(Option<TemplateSelectionSet>),
    /// A `to [T]` selection. `Some`: the selection set under it, on `T`. `None`: selected without one (L15).
    Items(Option<TemplateSelectionSet>),
}
```

A `to` target's shape:

```rust
// from crates/isograph_compiler/src/wrapper.rs, added
/// How a `to` field's position sits in a load plan. Nullability is not recorded: fields handle null (U1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerShape {
    /// `T` or `T | Null`: the value backs one record of the same plan.
    Record(EntityName),
    /// A list of `T` or `T | Null`, itself nullable or not: the field runs an item plan per element.
    List(EntityName),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum UnsupportedTarget {
    #[error("A `to` target must name an entity besides null.")]
    OnlyNull,
    #[error("A `to` target with two entities is not supported yet.")]
    ManyMembers,
    #[error("A list of lists is not supported.")]
    NestedList,
    #[error("A union with a list member is not supported.")]
    ListInUnion,
}

/// `Inner(T)` and `Union([Inner(T), Null])` are `Record(T)`. `List(W)` and `Union([List(W), Null])` are `List(T)` when
/// `W` is `Inner(T)` or `Union([Inner(T), Null])`, and `NestedList` when `W` contains a list.
pub fn pointer_shape(target: &Wrapper<EntityName>) -> Result<PointerShape, UnsupportedTarget>;
```

iso-type-annotations.md change 3 replaces `EntityName` here with `TypeReference` and adds `Many` members with refinement positions (U1). Until then, a multi-member union is `ManyMembers`.

## The load plan model

```rust
// from crates/isograph_compiler/src/load_plan.rs (new)

/// Every load plan of one entrypoint: its own, and one item plan per list position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntrypointLoadPlans {
    pub plan: LoadPlan,
    pub item_plans: BTreeMap<ItemPlanPath, LoadPlan>,
}

/// Node 0 is `root`, then `nodes`, then `value`. A node refers only to earlier nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadPlan {
    pub root: PlanRoot,
    pub nodes: Vec<PlanNode>,
    /// The last node: what the plan returns.
    pub value: PlanNode,
}

/// Node 0's field. It sits on no record; its value backs the plan's root record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanRoot {
    /// An entrypoint on a source entity: `identity` with no selects; its value is null.
    Identity,
    /// An item plan: `returnSelf`; its value is the element the list field passed.
    Element,
}

/// A field on the record whose backing data is the value of `parent_record`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlanNode {
    pub parent_record: NodeIndex,
    pub field: NodeField,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeField {
    /// A `field` declaration's resolver.
    Source(SourceNode),
    /// `identity` over a selection set on `parent_record`: its value is its data.
    SelectionSet(Selects),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceNode {
    pub field: EntityNameAndSelectableName,
    /// One per variable the field declares, in the plan's variables.
    pub arguments: MergedArguments,
    /// Empty when the declaration has no selection set, or an empty one (U3).
    pub selects: Selects,
    /// `Some` exactly for a list position.
    pub item: Option<ItemPlanPath>,
}

/// Each alias's node. Printed as an object whose keys are cast to `SelectionName`.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Selects(pub BTreeMap<SelectionName, NodeIndex>);

/// Node 0 is the root node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeIndex(pub usize);

/// Where an item plan's list position is: the `to T` positions from the entrypoint's root record to the record it is
/// on, then the list position.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ItemPlanPath {
    pub records: Vec<SelectionKey>,
    pub list: SelectionKey,
}
```

Errors:

```rust
// from crates/isograph_compiler/src/load_plan.rs (new)
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LoadPlanError {
    #[error("{0}")]
    Field(FieldSelectionMapError),
    #[error("{0}")]
    ItemConflict(ItemConflict),
    #[error("`{0}` is not a client field, so it cannot be an entrypoint.")]
    EntrypointNotClientField(SelectableKey),
    #[error("`{0}` comes from the network protocol; its entrypoint needs the protocol's root nodes.")]
    ProtocolEntrypoint(EntityName),
}

/// Two selectors of one list position that one item plan cannot serve.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum ItemConflict {
    #[error("{0}")]
    #[from]
    Alias(ItemAliasConflict),
    #[error("`{0}` is selected both with and without a selection set; a list position has one item plan (L15).")]
    Value(SelectableKey),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Two selections of `{list}` select different values as `{alias}`; a list position has one item plan.")]
pub struct ItemAliasConflict {
    pub list: SelectableKey,
    pub alias: SelectionName,
    /// The second of the two selections.
    pub location: DefinitionLocation,
}
```

```rust
// from crates/isograph_compiler/src/merged_selection.rs, SelectionMapErrorKind, added variants
    #[error("{0}")]
    UnsupportedTarget(UnsupportedTarget),
    #[error("`{0}` comes from the network protocol; a source-rooted load plan holds source fields only.")]
    ProtocolSelectableInLoadPlan(SelectableKey),
```

`ProtocolSelectableInLoadPlan` exists until the GraphQL change gives protocol positions a field (Changes, 6).

## Functions

```rust
// from crates/isograph_compiler/src/load_plan.rs (new)

/// The template of `field entity.selectable`. Caller: `instantiate` (each selected field) and
/// `entrypoint_load_plans`. Errors as `field_selection_map`'s, plus the two new kinds.
#[memo]
pub fn field_template<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<FieldTemplate, FieldSelectionMapError>;

/// Caller: `field_template`, and itself for each nested selection set. `parent` is the entity the set selects on.
fn template_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    context: DeclarationContext<'_>,
    parent: EntityName,
    selection_set: &SelectionSet,
) -> Result<TemplateSelectionSet, SelectionMapError>;

/// Caller: `template_selection_set`.
fn template_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    context: DeclarationContext<'_>,
    parent: EntityName,
    selection: &Selection,
) -> Result<TemplateSelection, SelectionMapError>;

/// The source fields `entity.selectable`'s selection set selects at any depth, `to` and list selections included.
/// Caller: `inline_cycle`, from `field_template`.
#[memo]
pub fn selected_source_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> BTreeSet<SelectableKey>;

/// Every load plan of `entrypoint entity.selectable`. Caller: `project_artifacts`, for an entrypoint whose
/// `entrypoint_root` is `Source`.
#[memo]
pub fn entrypoint_load_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<EntrypointLoadPlans, LoadPlanError>;

/// The positions `selection_set` adds to the record it is on, and its view, with each variable replaced by its value
/// in `values`. Caller: `entrypoint_load_plans`, and itself.
fn instantiate<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set: &TemplateSelectionSet,
    values: &BTreeMap<VariableName, MergedValue>,
) -> Result<Instantiated, LoadPlanError>;

struct Instantiated {
    record: MergedRecord,
    view: SelectionSetView,
}

impl MergedRecord {
    /// Both records' positions; one key's two positions merged. Caller: `instantiate`.
    fn merge(self, other: MergedRecord) -> Result<MergedRecord, ItemConflict>;
}

impl MergedPosition {
    /// Two positions of one key. `Value` with `Value`; `Record` merges the records; `Items` merges the records, and
    /// the values: `Element` with `Element`, two selection sets by `SelectionSetView::union`, and one of each is
    /// `ItemConflict::Value`. One key has one field and one template, so the targets always have the same variant and
    /// `reads` are equal.
    fn merge(self, other: MergedPosition) -> Result<MergedPosition, ItemConflict>;
}

impl SelectionSetView {
    /// `self`'s entries, then each entry of `other` whose alias `self` lacks. An alias in both with different
    /// selections is `ItemAliasConflict` at `other`'s entry. Caller: `MergedPosition::merge`.
    fn union(self, other: SelectionSetView, list: SelectableKey) -> Result<SelectionSetView, ItemAliasConflict>;
}

/// The plan of `merged`, and the item plan of every list position in it. `records` is the path of `merged`'s root
/// record from the entrypoint's root record: empty for the entrypoint's plan.
/// Caller: `entrypoint_load_plans` (with `records` empty), and `PlanEmitter::position` for each list position.
fn emit_plan(merged: &MergedPlan, records: &[SelectionKey]) -> EntrypointLoadPlans;
```

`emit_plan` owns a `PlanEmitter`, a local struct with `&mut self` methods. It is a builder whose next index depends on what it already emitted, so it reads and writes its own state; nothing outside `emit_plan` sees it.

```rust
// from crates/isograph_compiler/src/load_plan.rs (new)
struct PlanEmitter {
    nodes: Vec<PlanNode>,
    /// Every node pushed, for dedupe.
    emitted: BTreeMap<PlanNode, NodeIndex>,
    /// Every position already emitted, so that a list position's item plan is emitted once.
    positions: BTreeMap<(NodeIndex, SelectionKey), NodeIndex>,
    item_plans: BTreeMap<ItemPlanPath, LoadPlan>,
}

impl PlanEmitter {
    /// The node of position `key` on `record`, whose node is `record_node` and whose path is `records`.
    fn position(&mut self, record: &MergedRecord, record_node: NodeIndex, records: &[SelectionKey], key: &SelectionKey) -> NodeIndex;
    /// The `identity` node of `view.selection_set` on the record `view.position` backs.
    fn record_view(&mut self, record: &MergedRecord, record_node: NodeIndex, records: &[SelectionKey], view: &RecordView) -> NodeIndex;
    /// The selects of `view` on `record`.
    fn selects(&mut self, record: &MergedRecord, record_node: NodeIndex, records: &[SelectionKey], view: &SelectionSetView) -> Selects;
    /// `node`'s index: an existing equal node's, or a new one's.
    fn push(&mut self, node: PlanNode) -> NodeIndex;
}
```

The functions in `merged_selection.rs` that `field_template` reuses become `pub(crate)`: `source_field_declaration` (already `pub`), `field_variables` (already `pub`), `merged_arguments`, `undeclared_argument`, `substitute_arguments`, `DeclarationContext`. `inline_cycle` takes the child function as a parameter:

```rust
// from crates/isograph_compiler/src/merged_selection.rs, before
fn inline_cycle<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    start: SelectableKey,
) -> Option<InlineCycle>;
```

```rust
// from crates/isograph_compiler/src/merged_selection.rs, after. `field_selection_map` passes `inlined_fields`;
// `field_template` passes `selected_source_fields`.
pub(crate) fn inline_cycle<I: Iterator<Item = SelectableKey>>(
    start: SelectableKey,
    children: impl Fn(SelectableKey) -> I,
) -> Option<InlineCycle>;
```

Entrypoint roots:

```rust
// from crates/isograph_compiler/src/entrypoint.rs, before
pub fn entrypoint_fetch_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: &ProfileEntity<TProfile>,
    selectable: &ProfileSelectable<TProfile>,
) -> Result<ProfileEntrypointFetch<TProfile>, ProfileEntrypointNotFetchableError<TProfile>>;
```

```rust
// from crates/isograph_compiler/src/entrypoint.rs, after
/// What node 0 of an entrypoint's plan is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntrypointRoot<TFetchPlan> {
    /// The entity is declared in source files: `identity`, and nothing is requested.
    Source,
    Protocol(EntrypointFetch<TFetchPlan>),
}

pub type ProfileEntrypointRoot<TProfile> = EntrypointRoot<ProfileFetchPlan<TProfile>>;

/// A protocol selectable is `ProtocolSelectable`, a client pointer is `ClientPointer`; a source entity is `Source`;
/// a protocol entity is fetched as before. Callers: `entrypoint_declaration_error` (validation.rs:409),
/// `query_for_entrypoint` (query.rs:75; `Source` there is `Entity(SourceEntity(entity))`, today's error),
/// `project_artifacts`.
pub fn entrypoint_root<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: &ProfileEntity<TProfile>,
    selectable: &ProfileSelectable<TProfile>,
) -> Result<ProfileEntrypointRoot<TProfile>, ProfileEntrypointNotFetchableError<TProfile>>;
```

```rust
// from crates/isograph_compiler/src/validation.rs, EntrypointNotFetchableError, added variant, located at the
// declaration's name like `ProtocolSelectable`
    #[error("`{0}` is a pointer; an entrypoint names a client field.")]
    ClientPointer(SelectableKey),
```

## The algorithm

`field_template(entity, selectable)`:

1. `source_field_declaration`, then `inline_cycle(key, selected_source_fields)`; a cycle through `key` is `InlineCycle` at the declaration's name, as `field_selection_map` does (`merged_selection.rs:805-812`).
2. `field_variables`.
3. The selection set, if any, through `template_selection_set`.

`template_selection(parent, selection)`:

1. `selectable_named(parent, name)`; a `Server` selectable is `ProtocolSelectableInLoadPlan`.
2. `merged_arguments(context, selection.arguments)`, then `field_variables` of the selected field: `undeclared_argument` is `UnknownFieldArgument`; each declared variable takes the passed value, else its default, else `MissingFieldArgument` (the rule at `merged_selection.rs:1251-1272`, moved).
3. The shape. `ClientField` with a selection set is `SelectionSetOnLeaf`; without one, `Value`. `ClientPointer(Parsed(target))` goes through `pointer_shape` (`Err` is `UnsupportedTarget`); `Record(T)` and `List(T)` template the nested set on `T` when there is one, and are `Record(None)` and `Items(None)` when there is none. `ClientPointer(Unparsed)` is `UnparsedSelection`.
4. `alias` is `reader_alias` or the name; `location` is the selection name's span with the literal's offset.

`entrypoint_load_plans(entity, selectable)`:

1. The entity must be `EntityOrigin::Source` (else `ProtocolEntrypoint`) and the selectable a `ClientField` (else `EntrypointNotClientField`).
2. `template = field_template(entity, selectable)`. `values` maps each declared variable `v` to `Variable(v)`.
3. `reads = instantiate(template.selection_set, values)` when present.
4. The entrypoint's key is `SelectionKey { name: selectable, arguments: each declared variable as Variable(v) }`. `record = reads.record.merge(single(key, MergedPosition { field, reads: reads.view, target: Value }))`.
5. `emit_plan(MergedPlan { root: Identity, record, value: Position(key) }, &[])`.

`instantiate(selection_set, values)`, for each selection in order:

1. `arguments = substitute_arguments(selection.arguments, values)`; `key = SelectionKey { name, arguments }`.
2. `callee = field_template(selection.field)`; `callee_values` maps each of its variables to its value in `arguments`; `reads = instantiate(callee.selection_set, callee_values)` when present. These positions sit on the same record.
3. By shape: `Value` gives target `Value` and entry `Position(key)`. `Record(None)` gives target `Record(MergedRecord::default())` and entry `Position(key)`. `Items(None)` gives target `Items(MergedItems { record: MergedRecord::default(), value: Element })` and entry `Position(key)`. `Record(Some(nested))` gives `inner = instantiate(nested, values)`, target `Record(inner.record)`, entry `Record(RecordView { position: key, selection_set: inner.view })`. `Items(Some(nested))` gives `inner = instantiate(nested, values)`, target `Items(MergedItems { record: inner.record, value: SelectionSet(inner.view) })`, entry `Position(key)`. The nested set uses `values`, the selector's variables, not `callee_values`.
4. The contribution is `reads.record` merged with the one position; the record is the fold of every contribution with `MergedRecord::merge`; the view is the entries in order.

`emit_plan(merged, records)`:

1. Node 0 is `merged.root`.
2. The value: `Position(key)` is `position(merged.record, 0, records, key)`'s node; `Item(SelectionSet(view))` is `SelectionSet(selects(merged.record, 0, records, view))` on node 0, pushed last without the dedupe lookup, so the last node is always the value; `Item(Element)` pushes nothing, and node 0 is the plan's only node and its value.
3. `position`: if `(record_node, key)` is in `positions`, that index. Otherwise the reads' selects first (post-order), then for `Items(items)`: `emit_plan(MergedPlan { root: Element, record: items.record, value: Item(items.value) }, records ++ [key])` into `item_plans` at `ItemPlanPath { records, list: key }`; then `push(Source(SourceNode { field, arguments: key.arguments, selects, item }))` on `record_node`.
4. `record_view`: the record node is `position(record, record_node, records, view.position)`; the child record is that position's `Record` target; its selects are `selects(child, child_node, records ++ [view.position], view.selection_set)`; then `push(SelectionSet(selects))` on `child_node`.
5. `selects`: each entry in order, `Position(key)` through `position`, `Record(view)` through `record_view`.

## The artifacts

```rust
// from crates/isograph_compiler/src/artifact_types.rs, before
pub struct EntrypointArtifacts {
    pub entrypoint: EntityNameAndSelectableName,
    pub query: QueryArtifact,
}
```

```rust
// from crates/isograph_compiler/src/artifact_types.rs, after. `project_artifacts` calls `entrypoint_root` per
// entrypoint: `Source` is `LoadPlans(entrypoint_load_plans(..))`, `Protocol(_)` is `Query(query_for_entrypoint(..))`.
// A load plan error is `ProjectArtifactsError::EntrypointLoadPlan(EntrypointLoadPlanFailed { entrypoint, error })`,
// shaped as `EntrypointQueryFailed`.
pub struct EntrypointArtifacts {
    pub entrypoint: EntityNameAndSelectableName,
    pub kind: EntrypointArtifactsKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntrypointArtifactsKind {
    /// An entrypoint on a protocol entity: its query, printed as today.
    Query(QueryArtifact),
    /// An entrypoint on a source entity.
    LoadPlans(EntrypointLoadPlans),
}
```

```rust
// from crates/typescript_artifacts/src/load_plan.rs (new)

pub(crate) const LOAD_PLAN: &str = "load_plan.ts";

/// `<Entity>/<selectable>/load_plan.ts`, and each item plan at `item_plan_path`. Caller: `generate_artifacts`, for
/// `EntrypointArtifactsKind::LoadPlans`. `fields` is `project.fields` by field.
pub(crate) fn load_plan_modules<TLiteralContext>(
    entrypoint: EntityNameAndSelectableName,
    plans: &EntrypointLoadPlans,
    fields: &BTreeMap<EntityNameAndSelectableName, &FieldArtifacts<TLiteralContext>>,
    export_name: &impl Fn(&TLiteralContext) -> Option<ConstExportName>,
    options: &Options,
) -> Result<Vec<TypeScriptModule>, TypeScriptModuleError>;

/// `<Entity>/<selectable>/<alias>/.../<alias>/load_plan.ts`: one folder per key of `path.records`, then
/// `path.list`, each `SelectionKey::normalization_alias`.
pub(crate) fn item_plan_path(entrypoint: EntityNameAndSelectableName, path: &ItemPlanPath) -> ArtifactPath;

/// The `entrypoint.ts` of a load plan entrypoint. Caller: `generate_artifacts`.
pub(crate) fn entrypoint_loader_module(entrypoint: EntityNameAndSelectableName) -> TypeScriptModule;
```

Printing rules: node 0 is `{ field: () => identity }` or `{ field: () => returnSelf }` with `args: {}`, `parentRecord: null`, `selects: {}`, `item: null`. A `Source` node's field is `() => <Entity>__<selectable>`, a named import of the literal's `export const` from its source file (`source_specifier`, `generate_types.rs:524`; no export is `MissingExport`, as `reader_artifact_file` reports). `args` is an object by argument name, each value printed as `normalization_ast.rs:157` prints values; an integer beyond `Number.MAX_SAFE_INTEGER` is the new `TypeScriptModuleError::UnsafeInteger(i64)`. `item` is `() => <import>` of the item plan's module. A field missing from `fields` is the new `TypeScriptModuleError::FieldNotInProject(EntityNameAndSelectableName)`.

`ArtifactValue` gains one variant, and `TypeScriptItem` one:

```rust
// from crates/typescript_artifacts/src/module.rs, added. `imports_of` and `named_imports_of` recurse into it.
    /// `() => <value>`: reads `value` only when called.
    Thunk(Box<ArtifactValue>),
```

```rust
// from crates/typescript_artifacts/src/module.rs, added
    /// `export default (variables: Variables) => loadEntrypoint(<load_plan>, variables) as <output_type>;`
    ExportDefaultLoader(EntrypointLoader),

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EntrypointLoader {
    /// The local name of the default import of `load_plan.ts`.
    pub load_plan: String,
    /// The local name of the output type, `ReturnType` of the resolver (`generate_types.rs:203`).
    pub output_type: String,
}
```

### What the user writes

```tsx
// from demos/construction/src/HomePage.tsx, after: the literal that today sits in a comment, uncommented. The other
// files do the same with theirs; User.friends changes as Changes 1 shows.
import { iso } from './__isograph/iso';

export const HomePage = iso(`
  field Query.HomePage {
    user { Avatar bestFriend { FriendCard } friends { FriendCard } }
  }
`)(/* the current HomePage resolver, unchanged */);
```

```ts
// from demos/construction-dag/src/OrderSummary.ts, after. `$orderId` is declared: an undeclared variable is
// `UndefinedVariable` (parameters.md P1).
export const OrderSummary = iso(`
  field Query.OrderSummary($orderId: ID!) {
    order(id: $orderId) {
      customer
      subtotal
      tax
      total
      convertedTotal(currency: "EUR")
    }
  }
`)(/* unchanged */);
```

```json
// from demos/construction/isograph.config.json (new); construction-dag's is the same with src/**/*.ts
{
  "source_files": ["src/**/*.tsx", "src/**/*.ts"],
  "output_directory": "src"
}
```

Running `isograph` in the demo writes, besides the field artifacts it writes today:

```text
src/__isograph/Query/HomePage/entrypoint.ts
src/__isograph/Query/HomePage/load_plan.ts
src/__isograph/Query/HomePage/user/friends/load_plan.ts
```

```text
src/__isograph/Query/OrderSummary/entrypoint.ts
src/__isograph/Query/OrderSummary/load_plan.ts
src/__isograph/Query/OrderSummary/order____id___v_orderId/lines/load_plan.ts
```

`iso(\`entrypoint Query.HomePage\`)` is replaced by `@isograph/babel-plugin` with an import of `entrypoint.ts`, and `iso(\`field ...\`)(resolver)` with `resolver` (`libs/isograph-babel-plugin/compileTag.js:31-55`), so `App.tsx` and `main.ts` call `loadHomePage({})` and `loadOrderSummary({ orderId: 'o1' })` as they do now.

### What is generated

```ts
// generated by crates/typescript_artifacts/src/load_plan.rs: src/__isograph/Query/HomePage/load_plan.ts
import { friends as User__friends } from '../../../friends';
import { HomePage as Query__HomePage } from '../../../HomePage';
import {
  Avatar as User__Avatar,
  avatarUrl as User__avatarUrl,
  bestFriend as User__bestFriend,
  bestFriendId as User__bestFriendId,
  FriendAvatar as User__FriendAvatar,
  FriendCard as User__FriendCard,
  image as User__image,
  name as User__name,
  user as Query__user,
} from '../../../User';
import { identity, type LoadPlan } from '@isograph/runtime';
import Query__HomePage__user__friends__load_plan from './user/friends/load_plan';

const loadPlan: LoadPlan = [
  { field: () => identity, args: {}, parentRecord: null, selects: {}, item: null },
  { field: () => Query__user, args: {}, parentRecord: 0, selects: {}, item: null },
  { field: () => User__avatarUrl, args: {}, parentRecord: 1, selects: {}, item: null },
  { field: () => User__Avatar, args: {}, parentRecord: 1, selects: [{ alias: 'avatarUrl', node: 2 }], item: null },
  { field: () => User__bestFriendId, args: {}, parentRecord: 1, selects: {}, item: null },
  { field: () => User__bestFriend, args: {}, parentRecord: 1, selects: [{ alias: 'bestFriendId', node: 4 }], item: null },
  { field: () => User__name, args: {}, parentRecord: 5, selects: {}, item: null },
  { field: () => User__avatarUrl, args: {}, parentRecord: 5, selects: {}, item: null },
  { field: () => User__image, args: {}, parentRecord: 5, selects: [{ alias: 'avatarUrl', node: 7 }], item: null },
  { field: () => User__FriendAvatar, args: {}, parentRecord: 5, selects: [{ alias: 'image', node: 8 }], item: null },
  {
    field: () => User__FriendCard,
    args: {},
    parentRecord: 5,
    selects: [{ alias: 'name', node: 6 }, { alias: 'FriendAvatar', node: 9 }],
    item: null,
  },
  { field: () => identity, args: {}, parentRecord: 5, selects: [{ alias: 'FriendCard', node: 10 }], item: null },
  {
    field: () => User__friends,
    args: {},
    parentRecord: 1,
    selects: {},
    item: () => Query__HomePage__user__friends__load_plan,
  },
  {
    field: () => identity,
    args: {},
    parentRecord: 1,
    selects: [{ alias: 'Avatar', node: 3 }, { alias: 'bestFriend', node: 11 }, { alias: 'friends', node: 12 }],
    item: null,
  },
  { field: () => Query__HomePage, args: {}, parentRecord: 0, selects: [{ alias: 'user', node: 13 }], item: null },
];
export default loadPlan;
```

Against the hand-written `demos/construction/src/__isograph/Query/HomePage/load_plan.ts`: nodes 2 to 5 are reordered (L7), every node has `item`, node 12 has its item plan, imports are qualified (L13), and the comments are gone.

```ts
// generated by crates/typescript_artifacts/src/load_plan.rs: src/__isograph/Query/HomePage/user/friends/load_plan.ts
import {
  avatarUrl as User__avatarUrl,
  FriendAvatar as User__FriendAvatar,
  FriendCard as User__FriendCard,
  image as User__image,
  name as User__name,
} from '../../../../../User';
import { identity, type LoadPlan, returnSelf } from '@isograph/runtime';

const loadPlan: LoadPlan = [
  { field: () => returnSelf, args: {}, parentRecord: null, selects: {}, item: null },
  { field: () => User__name, args: {}, parentRecord: 0, selects: {}, item: null },
  { field: () => User__avatarUrl, args: {}, parentRecord: 0, selects: {}, item: null },
  { field: () => User__image, args: {}, parentRecord: 0, selects: [{ alias: 'avatarUrl', node: 2 }], item: null },
  { field: () => User__FriendAvatar, args: {}, parentRecord: 0, selects: [{ alias: 'image', node: 3 }], item: null },
  {
    field: () => User__FriendCard,
    args: {},
    parentRecord: 0,
    selects: [{ alias: 'name', node: 1 }, { alias: 'FriendAvatar', node: 4 }],
    item: null,
  },
  { field: () => identity, args: {}, parentRecord: 0, selects: [{ alias: 'FriendCard', node: 5 }], item: null },
];
export default loadPlan;
```

Against the hand-written `User/friends/load_plan.ts`: node 0 is `returnSelf` instead of `userById` (L5), and the file sits under the entrypoint.

```ts
// generated by crates/typescript_artifacts/src/load_plan.rs: src/__isograph/Query/OrderSummary/load_plan.ts, the
// nodes that differ from the hand-written plan. Nodes 0 to 2 and 4 to 9 are the hand-written ones with `item: null`.
// 3. Order.lines.
{
  field: () => Order__lines,
  args: {},
  parentRecord: 1,
  selects: {},
  item: () => Query__OrderSummary__order____id___v_orderId__lines__load_plan,
},
// 10. Query.OrderSummary declares `$orderId` now.
{
  field: () => Query__OrderSummary,
  args: { orderId: { kind: 'Variable', name: 'orderId' } },
  parentRecord: 0,
  selects: [{ alias: 'order', node: 9 }],
  item: null,
},
```

Node 7 is `Order.exchangeRate` with `args: { currency: { kind: 'String', value: 'EUR' } }`: `convertedTotal(currency: "EUR")` gives `convertedTotal`'s `$currency` the value `"EUR"`, and `exchangeRate(currency: $currency)` composes to it (L6). Nodes 4 to 6 are selected by nodes 5, 6, 8 and 9 and exist once (L2). The item plan `order____id___v_orderId/lines/load_plan.ts` is the hand-written `Order/lines/load_plan.ts` with node 0 `returnSelf`.

```ts
// generated by crates/typescript_artifacts/src/load_plan.rs: src/__isograph/Query/HomePage/entrypoint.ts
import { loadEntrypoint, type Variables } from '@isograph/runtime';
import Query__HomePage__load_plan from './load_plan';
import type { Query__HomePage__output_type } from './output_type';

export default (variables: Variables) =>
  loadEntrypoint(Query__HomePage__load_plan, variables) as Query__HomePage__output_type;
```

## The runtime change

```ts
// from libs/isograph-runtime/src/loadPlan.ts, before
export type LoadPlanNode = {
  readonly field: () => FieldFn;
  readonly args: Args;
  readonly parentRecord: number | null;
  readonly selects: Selects | null;
};

export type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
): ItemCleanupPair<unknown> {
  // the forward pass, with `self: null` for node 0
}
```

```ts
// from libs/isograph-runtime/src/loadPlan.ts, after
export type LoadPlanNode = {
  readonly field: () => FieldFn;
  readonly args: Args;
  readonly parentRecord: number | null;
  readonly selects: Selects | null;
  /** The plan the field runs once per element; non-null only for a list position. Read when the node is constructed. */
  readonly item: (() => LoadPlan) | null;
};

export type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  /** The backing data of the record the field sits on; for node 0, the plan's root value. */
  readonly self: unknown;
  /** Constructs the item plan on one element's backing data, with this plan's variables; `null` when `item` is. */
  readonly item: ((element: unknown) => ItemCleanupPair<unknown>) | null;
};

/** Node 0 of an item plan: its value is the element. */
export const returnSelf = ({ self }: { readonly self: unknown }): ItemCleanupPair<unknown> => [self, () => {}];

/** An entrypoint's plan: node 0 receives `self: null`. */
export function loadEntrypoint(plan: LoadPlan, variables: Variables): ItemCleanupPair<unknown> {
  return construct(plan, variables, null);
}

/** The forward pass of `loadEntrypoint` before, with node 0's `self` `rootSelf` and each node's `item`
 * `node.item == null ? null : (element) => construct(node.item(), variables, element)`. Errors and the once-only
 * cleanup are unchanged. */
function construct(plan: LoadPlan, variables: Variables, rootSelf: unknown): ItemCleanupPair<unknown>;
```

`index.ts` exports `returnSelf`. store-integration.md change 1 adds a `root` parameter to `loadEntrypoint`, which becomes `construct`'s `rootSelf`; this change does not add it.

```tsx
// from demos/construction/src/friends.tsx, after. `userById` is removed from User.tsx.
export const friends = ({
  self,
  item,
}: {
  readonly self: User;
  readonly item: (element: User) => ItemCleanupPair<Friend>;
}): ItemCleanupPair<PromiseWrapper<ReadonlyArray<Friend>>> =>
  chainDisposable(self, (u) => {
    const items = (u?.friendIds ?? []).map((id): ItemCleanupPair<Friend> => {
      const [friend, cancelFetch] = fetchDisposable<UserJson | null>(`/users/${id}`);
      const [value, destroy] = item(friend);
      return [value, () => { destroy(); cancelFetch(); }];
    });
    return [wrapResolvedValue<ReadonlyArray<Friend>>(items.map(([value]) => value)), () => items.forEach(([, cleanup]) => cleanup())];
  });
```

```ts
// from demos/construction-dag/src/Order.ts, after. `orderLine` is removed from OrderLine.ts; its product fetch moves here.
export const lines = ({
  self,
  item,
}: {
  readonly self: Order;
  readonly item: (element: OrderLine) => ItemCleanupPair<LineItem>;
}): ItemCleanupPair<PromiseWrapper<ReadonlyArray<LineItem>>> =>
  logged('Order.lines', () =>
    chainDisposable(self, (o) => {
      const items = o.lines.map(({ productId, quantity }): ItemCleanupPair<LineItem> => {
        const [product, cancelFetch] = fetchDisposable<ProductJson>(`/products/${productId}`);
        const [value, destroy] = item({ productId, quantity, product });
        return [value, () => { destroy(); cancelFetch(); }];
      });
      return [wrapResolvedValue<ReadonlyArray<LineItem>>(items.map(([value]) => value)), () => items.forEach(([, cleanup]) => cleanup())];
    }),
  );
```

## GraphQL, after the REST changes

The seam, in `NetworkProtocol`:

```rust
// from crates/isograph_compiler/src/host_language.rs, after the GraphQL change. Replaces `discriminator`,
// `selectable_shape`, `entrypoint_wrapper` and `query_text`.
    /// What a node of a selection of the protocol selectable with `data` calls.
    type PositionField: Clone + Debug + PartialEq + Eq + PartialOrd + Ord + 'static;

    /// The position of a selection of the protocol selectable with `data`: its shape and its field.
    fn position(data: &Self::SelectableData) -> ProtocolPosition<Self::PositionField>;

    /// The nodes before the entrypoint's record, the last of which backs it, given every protocol position of the
    /// plan's merged tree.
    fn root_nodes(options: &Self::Options, fetch: &Self::FetchPlan, operation: &MergedPlan) -> RootNodes<Self::PositionField>;
```

```rust
// from crates/isograph_compiler/src/load_plan.rs, after the GraphQL change
pub struct ProtocolPosition<TPositionField> {
    pub shape: PositionShape,
    pub field: TPositionField,
}

/// The three ways a position sits in a load plan, shared by source `to` fields and protocol selectables.
pub enum PositionShape {
    Value,
    Record,
    /// A nested plan per element: lists, and store-integration.md's linked fields.
    Items,
}

/// Node 0, then the rest; non-empty.
pub struct RootNodes<TPositionField> {
    pub first: TPositionField,
    pub rest: Vec<TPositionField>,
}
```

`MergedPosition.field` and `SourceNode.field` become `PositionField<TProtocol::PositionField>` (`Source(EntityNameAndSelectableName)` or `Protocol(TPositionField)`), and `PlanRoot` gains `Protocol(RootNodes<..>)`. For GraphQL, a scalar is `Value` with `scalarField(selection)`, a linked field is `Items` with `linkedField(selection)` or `linkedListField(selection)` (L3), an `as<Concrete>` refinement is `Record` with a refinement field (U1), and `root_nodes` is `returnSelf` then `requestField(operation)`. `root_nodes` builds the operation from the merged tree's protocol positions, following protocol positions only (a client pointer's record contributes nothing, as `merged_selection.rs:1131` does today); that projection is where the discriminator, the identity, the normalization aliases, `__ROOT`, and `... on T` for a refinement position come from. That body is `refactors/pending/graphql-protocol/query-generation.md`'s and is rewritten there when the GraphQL change starts, because it is protocol detail and that doc already owns it.

## Where this meets other docs

- iso-type-annotations.md: O6 is rejected (U1). O7's one item plan per selection site becomes one per list position (L5). O8 (a) stands, with `element` named `returnSelf` (L12). `LoadPlanNode.item` is `(() => LoadPlan) | null`.
- parameters.md: P11 becomes "the item plan uses the outer plan's variables" (L5), and `ItemPlan.variables` is not added. P4's `default` on `Variable` arguments adds a field to what this doc composes and does not change the composition.
- store-integration.md: `linkedField` and `linkedListField` read `item` instead of taking a plan (L3). Its nested plan files are this doc's item plan paths.
- construction.md: the artifact is `load_plan.ts` (the runtime's name), not `normalization_ast.ts`.

## Changes

Each is one commit, in order. 1 to 5 are REST and need no GraphQL.

1. Runtime: `LoadPlanNode.item`, `FieldInput.item`, `returnSelf`, `construct`. The demos' `friends` and `lines` use `item`; `userById` and `orderLine` are removed; the hand-written plans gain `item` and their item plans' node 0 becomes `returnSelf`. Both demos still run as before.
2. Compiler prefactor: `entrypoint_root` with `EntrypointRoot`, `EntrypointNotFetchableError::ClientPointer`. An entrypoint on a source entity validates. Tests: `entrypoint Query.HomePage` on `entity Query` has no error; on a client pointer it is `ClientPointer`; on a protocol entity it is unchanged.
3. Compiler prefactor: `pointer_shape` and `UnsupportedTarget`; `inline_cycle` over a child function; the reused helpers become `pub(crate)`. Tests: every `Wrapper` shape of `pointer_shape`, including `Union([Null])` and a nested list.
4. Load plans: `field_template`, `selected_source_fields`, the merged tree, `entrypoint_load_plans`, `EntrypointArtifactsKind`, `load_plan.rs`, `ArtifactValue::Thunk`, `ExportDefaultLoader`. Tests assert facts on fixtures from both demos: the node count, that `subtotal` is one node selected three times, that `exchangeRate`'s argument is the literal `"EUR"`, that `friends` has an item plan whose value selects `FriendCard`, that two selectors of one list with one alias and different selections report `ItemAliasConflict`, that a self-selecting field through a list is `InlineCycle`, and that an empty selection set gives a node with empty `selects`.
5. Demos: the literals uncommented, `isograph.config.json`, the hand-written `__isograph` folders deleted in favor of generated ones; `construction` adds `@isograph/babel-plugin` to `@vitejs/plugin-react`'s Babel plugins; `construction-dag` runs through `vite-node` with the same plugin, because Node runs no Babel transform on ES modules. This change needs the construction param and output types (parameters.md, Types): today's `iso` overloads type a resolver's `data` with reader-model types, which the demo resolvers' `PromiseWrapper` data do not satisfy. If the GraphQL protocol's argument checks (`graphql_network_protocol/src/argument_errors.rs`) report errors on the demos' `ID`, `String` or `Int` variables, which no REST project declares, this change stops and goes back to the user.
6. GraphQL: the seam above, `PositionField`, `PlanRoot::Protocol`, `linkedField(selection)`, and the move of `MergedSelectionMap`, `CompletedSelectionMap`, `Condition`, `complete` and `normalization_ast` into `graphql_network_protocol` (L8), specified in a rewrite of `refactors/pending/graphql-protocol/query-generation.md`. It follows store-integration.md changes 1 to 4.
