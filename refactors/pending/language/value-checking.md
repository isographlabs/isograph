# Iso argument values

## Which values the parser accepts

Upstream stores strings, untyped objects and lists as values in `../isograph/crates/isograph_lang_types/src/declarations/selection_argument.rs:49-59`. Upstream parses selection arguments as a delimited list in `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:551-569`. Iso uses one positional value grammar for selections and directives. The value grammar in [iso-types.md](iso-types.md) reserves block strings for descriptions and requires records to name their type. A list takes its element type from context. Users write `f([1])`, `f([])` or `f([[1], []])`.

### Quoted strings

The string branch of `parse_non_constant_value` changes from

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_non_constant_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NonConstantValue>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        match cursor.peek().map(|peek| peek.view().item.reference()) {
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::StringLiteral | NonBracketTokenKind::BlockStringLiteral,
            ))) => {
                return NonConstantValue::String(parse_string_literal(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::IntegerLiteral,
            ))) => {
                return NonConstantValue::Integer(parse_integer_value(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::Identifier,
            ))) => {
                return parse_identifier_value(cursor);
            }
            Some(ChunkContentItem::Group(group)) if group.opening.item.0 == BracketKind::Brace => {
                return NonConstantValue::Object(parse_object_literal(cursor)?).wrap_ok();
            }
            _ => {}
        }
        if let Some(list) = cursor.consume_group_if(
            BracketKind::Bracket,
            IsographSemanticToken::Bracket,
            |cursor, children| {
                ListLiteral(children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::Bracket),
                    parse_list_literal_value,
                ))
            },
        ) {
            return NonConstantValue::List(list.item).wrap_ok();
        }
        cursor.expected(Expectation::Value).wrap_err()
    })
}
```

to

```rust
// from crates/isograph_parser/src/arguments.rs
if let Some(span) = cursor.consume_token_if(
    NonBracketTokenKind::StringLiteral,
    IsographSemanticToken::String,
) {
    return NonConstantValue::String(StringLiteralValueWrapper(
        span.exclude_ends(1).interned().item,
    ))
    .wrap_ok();
}
```

This replaces `parse_string_literal` with one token read. The text inside the quotes keeps its escapes. The description parser is the only remaining reader of block strings, so the interning function loses its type parameter.

```rust
// from crates/isograph_parser/src/string_value.rs
pub(crate) fn intern_block_string_value<T: From<intern::string_key::StringKey>>(
    interior: &str,
) -> T;
```

```rust
// from crates/isograph_parser/src/string_value.rs
pub(crate) fn intern_block_string_value(interior: &str) -> DescriptionValue {
    clean_block_string(interior).intern().to()
}
```

An argument such as `f("""text""")` receives the expected-value parse error at the block string. The lexer and the description parser continue to handle block strings.

### Step 23

The brace branch and the object variant leave the grammar together.

```rust
// from crates/isograph_parser/src/arguments.rs
Some(ChunkContentItem::Group(group)) if group.opening.item.0 == BracketKind::Brace => {
    return NonConstantValue::Object(parse_object_literal(cursor)?).wrap_ok();
}
```

```rust
// from crates/isograph_parser/src/arguments.rs
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Boolean(BooleanValue),
    List(ListLiteral),
}
```

The existing fallback `cursor.expected(Expectation::Value)` reports the entire group at `f({ x: 1 })`. Its message changes from the list of examples ending with “an object literal” to “a value”. A failed slot keeps its original position so siblings still parse. The formatter requires a successful parse. The record payload in step 29 uses `ObjectLiteral`, `ObjectEntry` and their resolution paths. The free-standing `parse_object_literal`, `parse_object_entry` and `Expectation::ObjectEntry` go away along with the brace branch.

The reader previously built an object and could fail on duplicate keys.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
NonConstantValue::Object(object) => ArgumentValue::Object(object_entries(object)?),
```

Removing this arm removes `object_entries`, `ReaderSelectionSetError::DuplicateObjectKey` and `DuplicateObjectKeyError`. The remaining failure only means an unparsed selection. The three temporary readers return the existing successes or `()` for that failure.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn reader_selection_set(selection_set: &SelectionSet) -> Result<ReaderSelectionSet<VariableName>, ()>;
fn reader_selection(selection: &Selection) -> Result<ReaderSelection<VariableName>, ()>;
fn argument_value(value: &NonConstantValue) -> Result<ArgumentValue<VariableName>, ()>;
```

`selectable_reader_selection_set` still maps the failure to `UnparsedSelectionError`. The `Object` arms leave `DirectiveDeserializer`, `untyped_value_errors` and `value_at_step`. The first two stop processing objects and validation loses `ValidationError::DuplicateObjectKey`. The last still resolves `ValueStep::Item` through parsed lists and returns `None` for an entry or payload. Step 30 supplies typed objects to the existing plan printers.

## Step 24

Upstream matches the supplied variable against its declaration and the expected type at the value's location in `../isograph/crates/isograph_schema/src/validate_argument_types.rs:143-174`. Upstream tries multiple scalar types for an integer or string and recurses into a list at lines 175–244. Iso uses nominal equality. A literal has exactly one built-in type. A variable declared as `Id<User>` fits a parameter of type `Id<User>`. A string does not, even if the field function represents the ID as a string.

Before this change, validation checked the count and inspected each untyped integer, the plan compared top-level variable types, and the TypeScript overload checked literal data. The plan could miss a field without a reachable entrypoint. The TypeScript comparison could accept two different opaque iso types with the same backing type or reject the unbranded data of a valid branded value. Validation now walks the written selection set in every declaration. The plan reads only values produced by that same check.

### Value check

The parameter fixture for a numeric literal uses `field Query.user(id: Number)` in place of `field Query.user(id: ID)`. An argument fixture that passes `[path]` gives that position type `Array<Number>` and gives `path` type `Number`. These inputs also work with the earlier plan checks.

```rust
// from crates/isograph_compiler/src/validation.rs
let arguments = field_argument_errors(
    key,
    field_argument_names(db, client, key.entity, key.selectable),
    selection,
);
```

The replacement takes the types in declaration order including the individual failures from step 19.

```rust
// from crates/isograph_compiler/src/validation.rs
let mut arguments = Vec::new();
if let Ok(declared) = field_argument_definitions(db, client, key.entity, key.selectable) {
    check_arguments(scope, key, declared, selection, &mut |error| arguments.push(error));
}
```

The check borrows the existing memo of argument definitions. It uses the first definition of a name, which is also the position used to substitute the entrypoint's arguments. A failed declaration list makes its variable bindings unavailable. A declaration with a bad individual type still has its other types. A duplicate field declaration cannot use the first declaration's variable bindings. The duplicate still receives the independent count and literal checks. The selection walk carries the enclosing field's scope through nested selections even as a target changes the entity on which a field is selected.

```rust
// from crates/isograph_compiler/src/check_value.rs
#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) field: SelectableKey,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}

pub(crate) fn field_scope<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    parse_errors: &'a [WithSpan<ParseError>],
) -> Scope<'a>;

pub(crate) fn check_arguments(
    scope: Scope<'_>,
    selected: SelectableKey,
    declared: &[ArgumentDefinition],
    selection: &Selection,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<Vec<ArgumentValue<VariableName>>>;

fn check_value(
    scope: Scope<'_>,
    selected: SelectableKey,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<ArgumentValue<VariableName>>;
```

`field_scope` borrows `field_argument_definitions(db, client, field.entity, field.selectable)` and the literal's parse errors. The memo already owns these types, so the borrow requires neither a second memo nor copies of the types. `selectable_declaration_errors` takes the literal's `parse_errors: &'a [WithSpan<ParseError>]`. It passes the same `scope: Scope<'a>` through `validate_selection_set` and `validate_selection`. Each function keeps its existing remaining arguments and iterator result. The former `field_argument_errors`, `argument_count_errors`, `argument_slots`, `missing_field_arguments`, `argument_value_errors` and `untyped_value_errors` become the two checks above.

The two checks report validation errors at their source spans through a callback, as [type resolution](entity-shapes.md#type-resolution-errors) does. The value checks return `None` on an unresolved position, parse error or value problem. The type resolver distinguishes `Unparsed` from `Invalid` in its return value. A reader needing only the checked values passes an empty callback. Neither reader stores an intermediate list of problems, so the separate `ValueProblem`, `ArgumentListError` and `CheckFailure` conversions in the integration outline are unnecessary.

- `check_arguments` matches slots by index before inspecting whether they parsed. Each extra argument receives `TooManyFieldArguments` on its slot. Each missing parameter receives `MissingFieldArgument` on the selection name when the arguments parsed. An unparsed argument cannot shift later arguments. A parse error in the argument list precludes lowering. The half-open range check reuses `parse_error_in(span: Span, parse_errors: &[WithSpan<ParseError>]) -> Option<()>` from the declaration check with crate visibility.
- A valid string, integer or boolean lowers to `ArgumentValue::String`, `Number` or `Boolean` when the expected entity is `String`, `Number` or `Boolean` respectively. Integer text including `-0` and `9007199254740993` survives unchanged. Only the directive integer conversion retains `IntegerDoesNotFitI64` at the integer.
- A bare list fits `Array<T>`. Every parsed item must fit `T`, including nested lists. A fold visits every slot after a failure and returns a vector only on complete success. Thus `take([1, :, "bad"])` against `Array<Number>` reports both the syntax error and the mismatch at `"bad"`. An empty list succeeds against any array type. A non-array parameter receives one mismatch at the list. The parser's value location excludes unrelated trailing text.
- A variable reads its declared type in the enclosing field. The comparison uses full `IsoType` equality. When the variable exists but its type failed to resolve, its declaration reports the problem. A variable problem points to the variable itself, including inside a list.

The two existing plan messages move unchanged alongside the new mismatch. The three payloads are the corresponding variants of `ValidationError`. The variable errors leave `AddressedPlanError` and lose its `Hash` requirement.

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct LiteralMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` passes the variable `{variable}`, of type `{variable_type}`, to `{selected}` at a position of type `{expected}`."
)]
pub struct VariableTypeMismatch {
    pub field: SelectableKey,
    pub variable: VariableName,
    pub variable_type: IsoType,
    pub selected: SelectableKey,
    pub expected: IsoType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` uses the variable `{variable}`, which it does not declare.")]
pub struct UndeclaredVariableError {
    pub field: SelectableKey,
    pub variable: VariableName,
}
```

### Reader selections and substitution

The earlier reader passed each parsed value directly to `argument_value`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
.map(|argument| argument_value(argument.item.0.item.reference()))
.collect::<Result<Vec<_>, _>>()?
```

The reader now calls `check_arguments` with the selected field's definitions. The original memo keeps its signature. The selection set still checks parse failures and directives before reading the first selection of each alias. The enclosing scope stays fixed and the parent of each nested selection is the result of `selection_set_target`. A failed lookup leaves the parent unknown. An unresolved selection without arguments still yields a reader selection so that an independent use can inspect its name. Any argument with no expected type prevents lowering. A malformed selection still yields `UnparsedSelectionError`. A value failure becomes a lookup error of the plan.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A selection in the declaration of `{0}` passes arguments that have an error.")]
pub(crate) struct UncheckedArgumentsError(pub SelectableKey);

fn reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<EntityName>,
    selection_set: &SelectionSet,
) -> DiagnosticResult<ReaderSelectionSet<VariableName>>;

fn reader_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<EntityName>,
    selection: &Selection,
) -> DiagnosticResult<ReaderSelection<VariableName>>;
```

The old substitution required the variable type, selected parameter type and address of each value.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
compose_value(composition, place, &mut Vec::new(), argument, expected)
```

The public `composed_selection_set` accepts an arbitrary vector, so it checks the vector length against `field_argument_names` before zipping the names and values. An independent prefactor moves the existing `InvalidDeclarationError::ArgumentCount` guard from `insert_selection_set` to the vector consumer. This protects direct calls even when no selection precedes composition. Every checked variable has a position in this map. Composition now substitutes recursively without a second lookup of the selected parameter types. This removes `Composition`, `Received`, `VariableCheck`, `Callee`, `Expected`, `ArgumentPlace`, `selection_set_first_variable` and `first_variable`. The separate growing argument check retains its walk and addresses. As specified in [plan arguments](../../past/positional-arguments/06-plan-arguments.md#A-field-that-reaches-itself), even a finite recursive selection such as `Tree([path], path)` in `Tree(paths: Array<Number>, path: Number)` is rejected because the selection wraps a variable in a list.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn compose_selection_set(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    selection_set: &ReaderSelectionSet<VariableName>,
) -> ReaderSelectionSet<PlanVariable>;

fn compose_selection(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    selection: &ReaderSelection<VariableName>,
) -> ReaderSelection<PlanVariable>;

fn compose_value(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    value: &ArgumentValue<VariableName>,
) -> ArgumentValue<PlanVariable>;
```

The variable branch uses the established invariant that the checker accepts only a declared variable and the vector covers every declaration.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
ArgumentValue::Variable(name) => received
    .get(name)
    .expect("check_value accepts only declared variables and each has a received value")
    .dereference()
    .clone(),
```

### TypeScript

The overload from [target-readers.md](target-readers.md) previously held the identifier of the runtime check and a list of type mismatches.

```rust
// from crates/typescript_artifacts/src/iso.rs
struct FieldOverload<'a> {
    key: SelectableKey,
    identity: Identifier,
    param: TypeScriptType,
    target: Option<&'a EntityType>,
    checked: Option<(Identifier, Vec<TypeScriptType>)>,
}

let returns = match self.checked {
    None => identity,
    Some((check, mismatches)) => {
        TypeScriptType::generic(check, vec![identity, TypeScriptType::Union(mismatches)])
    }
};
```

The field overload now returns the identity selected by the target and directive set. The two passes still protect the local module bindings when a target names an alias.

```rust
// from crates/typescript_artifacts/src/iso.rs
struct FieldOverload<'a> {
    key: SelectableKey,
    identity: Identifier,
    param: TypeScriptType,
    target: Option<&'a EntityType>,
}

fn field_overload<'a>(
    key: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&'a EntityType>,
    imports: &mut ModuleImports,
) -> Result<FieldOverload<'a>, IdentifierError>;

impl FieldOverload<'_> {
    fn finish(
        self,
        imports: &mut ModuleImports,
        bindings: &BTreeSet<Identifier>,
    ) -> Result<Overload, IdentifierError> {
        let target = self.target.map(|target| imports.iso_type(target, bindings)).transpose()?;
        let args = std::iter::once(self.param).chain(target).collect();
        Overload {
            literal: format!("field {}.{}", self.key.entity, self.key.selectable),
            returns: TypeScriptType::generic(self.identity, args),
        }
        .wrap_ok()
    }
}
```

`iso_module` drops the mismatches walk. The change removes `push_argument_mismatches`, `argument_type`, `write_selection`, `write_value`, `write_separated`, the runtime types `CheckedArguments` and `ArgumentMismatch` including their exports and imports, the numeric and boolean literal type nodes and their SWC arms. Numeric and boolean expressions remain in execution plans. The regenerated presidents overload no longer imports a parameter tuple just to compare an argument. The existing artifact fixture first uses `String` and `Array<String>` for the parameters that receive `n` and `[n, "x"]`. The Rust check ships first. At this point iso can construct only primitive literals and arrays. The TypeScript check of their data still accepts each valid value. The next PR removes the redundant comparison before step 28 permits branded values whose unbranded runtime data would fail that comparison.

## Step 28

### References to constructor names

Upstream resolves an entity name directly at `../isograph/crates/isograph_lsp/src/goto_definition.rs:229–245`. The constructor's `EntityNameWrapper` already gives hover and go to definition the same entity as a type annotation. Find references includes `Cursor` in `page(Cursor("a"))` and in a nested list, payload or directive argument. A malformed sibling or a missing selection target cannot change which entity the constructor names.

Before, selection references stopped at a field whose target was unknown. The walk read declarations and selection sets without entering argument lists.

```rust
// from crates/isograph_compiler/src/references.rs
let nested = selection.selection_set.iter().flat_map(move |set| {
    selectable_kind(db, client, key.entity, key.selectable)
        .iter()
        .filter_map(|kind| kind.target_entity())
        .flat_map(move |target| {
            selection_set_references(db, client, target, set.item.reference())
        })
});
std::iter::once(ReferenceTarget::Selectable(key).with_span(selection.name.location))
    .chain(nested)
    .boxed()
```

After, `selection_set_references` and `selection_references` change `parent: EntityName` to `parent: Option<EntityName>`. The field supplies its own parent. A nested selection set gets the target if known. Only the selectable key needs that target. The three declaration readers and the selection reader append directive arguments in source order. The list, argument and payload readers use `items_that_parsed` as the type reader does.

```rust
// from crates/isograph_compiler/src/references.rs
fn directive_references(
    directives: &WithSpan<IsographFieldDirectiveList>,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>>;
fn argument_references(
    arguments: &WithSpan<ArgumentList>,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>>;
fn value_references(value: &NonConstantValue) -> ReferenceIter<'_>;

let key = parent.map(|entity| SelectableKey {
    entity,
    selectable: selection.name.item.0.unchecked_conversion(),
});
let nested = selection.selection_set.iter().flat_map(move |set| {
    let target = key.and_then(|key| {
        selectable_kind(db, client, key.entity, key.selectable)
            .as_ref()
            .ok()?
            .target_entity()
    });
    selection_set_references(db, client, target, set.item.reference())
});
key.into_iter()
    .map(|key| ReferenceTarget::Selectable(key).with_span(selection.name.location))
    .chain(selection.arguments.iter().flat_map(argument_references))
    .chain(selection.directive_set.iter().flat_map(directive_references))
    .chain(nested)
    .boxed()
```

### Wrapper arguments

Upstream checks a supplied value against the declared parameter at `../isograph/crates/isograph_schema/src/validate_argument_types.rs:143–174` and checks nested values at their own locations. The iso [constructor algorithm](iso-types-algorithms.md#7-check-a-value) supplies a wrapper's arguments from its context. A call to `page(Cursor("a"))` checks the string against `struct Cursor(String)`. A call to `box(Box(1))` checks the integer against `Number` when the parameter expects `Box<Number>` and the declaration is `struct Box<T>(T)`.

The positional substitution in `NamedEntity::applied_shape` currently constructs an entire shape. A wrapper needs its declared type for `wrapper_form` and its applied type for the nested check. The compiler first matches the declared shape to avoid copying all members of a record or enum just to reject a wrapper. Both applications use one substitution operation.

```rust
// from crates/iso_types/src/shape.rs, before, in applied_shape
if arguments.len() != self.type_parameters.len() {
    return None;
}
let substitute = |ty: &IsoType| {
    ty.substitute_with(&|name| {
        self.type_parameters
            .iter()
            .position(|p| p == name)
            .and_then(|i| arguments.get(i))
    })
};
```

```rust
// from crates/iso_types/src/shape.rs, after
impl NamedEntity {
    fn substitution<'a>(
        &'a self,
        arguments: &'a [IsoType],
    ) -> Option<impl Fn(&IsoType) -> IsoType + 'a> {
        if arguments.len() != self.type_parameters.len() {
            return None;
        }
        let substitute = move |ty: &IsoType| {
            ty.substitute_with(&|name| {
                self.type_parameters
                    .iter()
                    .position(|p| p == name)
                    .and_then(|i| arguments.get(i))
            })
        };
        substitute.wrap_some()
    }

    pub fn applied_type(&self, ty: &IsoType, arguments: &[IsoType]) -> Option<IsoType> {
        self.substitution(arguments)?(ty).wrap_some()
    }
}

// in applied_shape
let substitute = self.substitution(arguments)?;
```

The argument readers previously called `check_arguments(scope, selected, definitions, selection, report)`. The checker rejected every `NonConstantValue::Entity` with `UnsupportedIsoSyntax(IsoSyntax::WrapperValue)`. The selection reader and validation now supply the database and client for the lookup. Each recursive call to `check_value` receives them too. The `WrapperValue` variant and rejection disappear.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    selected: SelectableKey,
    declared: &[ArgumentDefinition],
    selection: &Selection,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<Vec<ArgumentValue<VariableName>>>;

fn check_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    selected: SelectableKey,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<ArgumentValue<VariableName>>;

fn check_wrapped<TReport: FnMut(WithSpan<ValidationError>)>(
    name: EntityName,
    wrapped: &WrappedValue,
    location: Span,
    report: &mut TReport,
    check: impl FnMut(&WithSpan<NonConstantValue>, &mut TReport) -> Option<ArgumentValue<VariableName>>,
) -> Option<ArgumentValue<VariableName>>;
```

For an entity value, `check_value` calls `entity_shape` once before comparing the name with the expected entity. Both a type annotation and a value report an unknown or invalid declaration at the name. The existing match in `resolve_entity_type_with` moves to `NameProblem::validation_error` for the two readers.

```rust
// from crates/isograph_compiler/src/declaration.rs, before
let error = match problem {
    NameProblem::UnknownEntity(error) => ValidationError::UnknownEntity(error),
    NameProblem::InvalidDeclaration(entity) => ValidationError::InvalidDeclaration(entity),
};
```

```rust
// from crates/isograph_compiler/src/declaration.rs, after
impl NameProblem {
    pub(crate) fn validation_error(self) -> ValidationError {
        match self {
            NameProblem::UnknownEntity(error) => ValidationError::UnknownEntity(error),
            NameProblem::InvalidDeclaration(entity) => ValidationError::InvalidDeclaration(entity),
        }
    }
}
```

`ValidationError` gains two cases. At this step a constructor writes only an entity name. The checker reports a name mismatch at the name and an incompatible shape at the complete value. `Array` uses the bare list diagnostic. The messages and examples follow [the value errors](iso-types.md).

```rust
// from crates/isograph_compiler/src/validation.rs, added ValidationError cases
#[error("{0}")]
NameMismatch(NameMismatch),
#[error("{0}")]
ConstructorShape(ConstructorShapeMismatch),

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of `{found}` does not fit `{expected}`.")]
pub struct NameMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
    Wrapper(EntityName),
    #[error("`{0}` is a record, so its value is written `{0} {{ <key>: <value> }}`.")]
    Record(EntityName),
    #[error("`{0}` is an enum, so its value is one of its variants, `{0}.<Variant>`.")]
    Enum(EntityName),
    #[error("`{0}` is a list, so its value is written `[<items>]`.")]
    List(EntityName),
    #[error("`{0}` is an opaque entity, so it has no constructed value.")]
    Opaque(EntityName),
}
```

`check_wrapped` follows the count check in `declaration.rs::check_wrapper`. It reports the empty parentheses of `Cursor()` or the second value in `Cursor("a", "b")`. A failed slot or surplus tokens suppress the count diagnostic. Each parsed child gets its own recursive check, including children of an invalid payload. Only one successful slot can produce a plan value. The enclosing argument reader already rejects any parse errors.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
ArgumentValue::Wrapper(
    WrapperArgumentValue {
        entity: name,
        declared_payload: declared.clone(),
        payload,
    }
    .boxed(),
)
```

A plan address previously returned `None` at every entity. The address now enters the sole checked value for a payload step. The growth error in `execution_plan.rs` changes “inside a list or an object” to “inside a list, a record or a payload” and highlights the variable inside a constructor.

```rust
// from crates/isograph_compiler/src/plan_error.rs, after, in value_at_step
(NonConstantValue::Entity(entity), ValueStep::Payload) => {
    let ConstructorPayload::Wrapped(wrapped) = entity.payload.item.reference();
    let [only] = wrapped.0.as_slice() else {
        return None;
    };
    only.item.as_ref().ok().map(|slot| slot.item.item.0.reference())
}
```

## Step 32

### Variant arguments

Upstream leaves enum validation open at `../isograph/crates/isograph_schema/src/validate_argument_types.rs:224–225`. The [iso examples](iso-types-examples.md) use a qualified variant such as `Size.Compact`, `Option.Some(5)` or `Result.Err("missing")`. The checker uses the enum in the expected type for any omitted arguments and the written name for diagnostics. A variant of a declared enum and a variant of a built-in enum use the same shape lookup.

The parser's variant case previously reported the interim `IsoSyntax::VariantValue`. The wrapper error held a single entity name.

```rust
// from crates/isograph_compiler/src/check_value.rs, before
NonConstantValue::Variant(_) => {
    report(
        ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::VariantValue)
            .with_span(value.location),
    );
    return None;
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, before
#[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
Wrapper(EntityName),
```

The compiler drops `IsoSyntax::VariantValue` and adds the following types to the validation exports. The constructor in a payload-count error must distinguish `Cursor` from `Option.Some`. The display of a qualified name follows `SelectableKey` in the same file. The names are bare until step 36.

```rust
// from crates/isograph_compiler/src/validation.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{entity}.{variant}")]
pub struct QualifiedVariant {
    pub entity: EntityName,
    pub variant: VariantName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Constructor {
    #[strum(to_string = "{0}")]
    Entity(EntityName),
    #[strum(to_string = "{0}")]
    Variant(QualifiedVariant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes no payload, so its value is written `{0}`.")]
    Unit(QualifiedVariant),
    #[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
    Wrapper(Constructor),
    #[error("`{0}` is a record, so its value is written `{0} {{ <key>: <value> }}`.")]
    Record(EntityName),
    #[error("`{0}` is an enum, so its value is one of its variants, `{0}.<Variant>`.")]
    Enum(EntityName),
    #[error("`{0}` is a list, so its value is written `[<items>]`.")]
    List(EntityName),
    #[error("`{0}` is an opaque entity, so it has no constructed value.")]
    Opaque(EntityName),
}

// added to ValidationError
#[error("`{}` declares no variant `{}`.", .0.entity, .0.variant)]
UnknownVariant(QualifiedVariant),
```

`check_value` uses [the shared constructor lookup](constructor-values.md) before checking a variant. A missing variant name in `Size.` keeps the parse error and the qualifier. The checker resolves the qualifier and skips the missing member without adding a second diagnostic. The shape check reports `List` for `Array.Foo`, `Opaque` for another opaque entity and `UnknownVariant` for a struct or an absent enum member. The unknown variant highlights the member name. A payload on a unit variant or a missing payload on a variant that expects one highlights the entire value. For a payload in parentheses, `check_variant` applies the contextual arguments to the declared payload with `NamedEntity::applied_type`, then calls `check_wrapped`. Only the type of its first parameter changes, from `EntityName` to `Constructor`. Both the wrapper case and the record syntax error for a wrapper use `Constructor::Entity(name)` and a variant passes `Constructor::Variant(qualified)`. The checker reports a wrong count at the second value or at the empty parentheses and checks each parsed slot. A successful check returns the plan value. The existing printer emits the qualified name in `kind` and the payload in `value` only when the variant carries one.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
NonConstantValue::Variant(variant) => {
    let (named, arguments) =
        check_entity(db, client, variant.entity.item.name, expected, report)?;
    let checked = check_variant(
        variant,
        value.location,
        named,
        arguments,
        report,
        |payload, ty, report| check_value(db, client, scope, selected, payload, ty, report),
    )?;
    ArgumentValue::Variant(checked.boxed())
}

fn check_variant<TReport: FnMut(WithSpan<ValidationError>)>(
    variant: &VariantValue,
    location: Span,
    named: &NamedEntity,
    arguments: &[IsoType],
    report: &mut TReport,
    check: impl FnMut(
        &WithSpan<NonConstantValue>,
        &IsoType,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<VariantArgumentValue<VariableName>>;
```

The plan address reader previously followed a payload step for a struct only.

```rust
// from crates/isograph_compiler/src/plan_error.rs, before, in value_at_step
(NonConstantValue::Entity(entity), ValueStep::Payload) => {
    let ConstructorPayload::Wrapped(wrapped) = entity.payload.item.reference() else {
        return None;
    };
    let [only] = wrapped.0.as_slice() else {
        return None;
    };
    only.item
        .as_ref()
        .ok()
        .map(|slot| slot.item.item.0.reference())
}
```

The slot lookup moves unchanged to `wrapped_payload`. A growth error at a variable inside a variant now highlights the variable itself.

```rust
// from crates/isograph_compiler/src/plan_error.rs, after
(NonConstantValue::Entity(entity), ValueStep::Payload) => {
    let ConstructorPayload::Wrapped(wrapped) = entity.payload.item.reference() else {
        return None;
    };
    wrapped_payload(wrapped)
}
(NonConstantValue::Variant(variant), ValueStep::Payload) => {
    wrapped_payload(variant.payload.as_ref()?.item.reference())
}

fn wrapped_payload(wrapped: &WrappedValue) -> Option<&WithSpan<NonConstantValue>> {
    let [only] = wrapped.0.as_slice() else {
        return None;
    };
    only.item
        .as_ref()
        .ok()
        .map(|slot| slot.item.item.0.reference())
}
```

### Variant navigation

Upstream resolves the parent name before the selected name at `../isograph/crates/isograph_lsp/src/goto_definition.rs:172–201`. Like [record keys](constructor-values.md#record-key-navigation), variants belong to an entity and have their own namespace. A declaration and a use of `Choice.One` identify the same member. A use of `Other.One` names a different member. Hovering over `Some` in `Option.Some(5)` shows “variant **Some** of `Option<T>`, with a payload of type `T`”. Hovering over `None` shows “variant **None** of `Option<T>`”. Go to definition on a built-in variant has no source location.

Before, every member had a type and a source location.

```rust
// from crates/isograph_compiler/src/schema.rs, before
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Key(ValueKeyName),
}

pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> impl Iterator<Item = DefinitionLocation>;

#[memo]
pub fn member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<(EntityType, IsoType)>;
```

After, `MemberType` keeps the key or variant and its type together for hover. Only a variant can lack a payload. The member name and its parent suffice for reference search and navigation to the declaration. Those operations stay available when the payload type is unknown. The names in the two cases use the same interned roles as the parser.

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Key(ValueKeyName),
    Variant(VariantName),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberType {
    Key((ValueKeyName, IsoType)),
    Variant((VariantName, Option<IsoType>)),
}

pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> impl Iterator<Item = Option<DefinitionLocation>>;

fn variants(
    declaration: &EntityDeclaration,
    name: VariantName,
) -> impl Iterator<Item = &VariantDeclaration>;

fn provided_member(shape: &Shape, member: MemberName) -> Option<MemberType>;

#[memo]
pub fn member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<(EntityType, MemberType)>;
```

`member_definitions` preserves the order of `entity_definitions`. A matching member from a provided shape contributes `None`. For each source declaration the iterator maps matching parsed key or variant names to their own locations. `variants` follows the parsed-slot walk in `record_keys`. The hover memo reads the first entity declaration. For a source member, it resolves the selected annotation in the scope of the declared parameters. A variant payload uses the same single-slot check as the declaration, after rejecting parser errors in the parentheses. The existing function gains crate visibility.

```rust
// from crates/isograph_compiler/src/declaration.rs, after
pub(crate) fn resolve_wrapper(
    wrapped: &WrappedType,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<IsoType>,
) -> Option<IsoType>;
```

Before, the editor ignored the variant name and the reference walk visited its qualifier and payload. After, the name path gives the enum directly. The walk inserts a member reference between the qualifier and payload only for a parsed variant name. A missing name in `Size.` keeps the qualifier reference.

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after
IsographResolutionNode::VariantNameWrapper(path) => {
    let entity = match path.parent.reference() {
        VariantNameWrapperParent::Declaration(variant) => variant.parent.parent.parent.inner.name.item.0,
        VariantNameWrapperParent::Value(variant) => variant.inner.entity.item.name.item.0,
    };
    NavigationTarget::Member(EntityMember {
        entity,
        member: MemberName::Variant(path.inner.0),
    })
    .wrap_some()
}
```

```rust
// from crates/isograph_compiler/src/references.rs, after
let member = variant.variant.iter().map(|name| {
    ReferenceTarget::Member(EntityMember {
        entity: variant.entity.item.name.item.0,
        member: MemberName::Variant(name.item.0),
    })
    .with_span(name.location)
});
```

The definition reader changes `member_definitions(db, client, member).collect()` to `member_definitions(db, client, member).flatten().collect()`. The first declaration in the reference response changes from `.next()` to `.next().flatten()`. A later duplicate in a file cannot supply a location for an earlier built-in member.

```rust
// from crates/isograph_lsp/src/hover.rs, before
let MemberName::Key(key) = member.member;
let (parent, ty) = member_type(db, client, member).as_ref()?;
format!("key **{key}** of `{parent}`, of type `{ty}`").wrap_some()
```

```rust
// from crates/isograph_lsp/src/hover.rs, after
let (parent, ty) = member_type(db, client, member).as_ref()?;
match ty {
    MemberType::Key((key, ty)) => format!("key **{key}** of `{parent}`, of type `{ty}`"),
    MemberType::Variant((name, None)) => format!("variant **{name}** of `{parent}`"),
    MemberType::Variant((name, Some(payload))) => {
        format!("variant **{name}** of `{parent}`, with a payload of type `{payload}`")
    }
}
.wrap_some()
```

### Member declarations in open documents

Upstream resolves names from the schema at `../isograph/crates/isograph_lsp/src/goto_definition.rs:229–245`. The editor in i2 also reads Markdown examples and excluded TypeScript files. In `hover.rs`, the existing `document_only` check uses local declarations for entity and field names in these files. The same condition applies to member declarations. In an example declaring `struct Pair<T> { left: T }`, hover on `left` displays `Pair<T>` and `T` even when the project declares `Pair` with a different list of parameters.

Before, the only member case asked the project for its type, as in the record key and variant snippets above. After, `hover_markdown` reads the parent name through its type parameter list and the annotation from the current literal's own spans. The project lookup still supplies hovers for member uses and project declarations. The two sources share the formatting. The record change adds the parent reader and key formatter. The variant change adds the variant formatter. A variant with no parentheses is a unit variant. A malformed payload does not supply the type for a hover.

```rust
// from crates/isograph_lsp/src/hover.rs, after
fn written_parent<'a>(literal: &'a DocumentIsoLiteral, declaration: &EntityDeclaration) -> Option<&'a str>;
fn key_hover_markdown(key: ValueKeyName, parent: impl Display, ty: impl Display) -> String;
fn variant_hover_markdown(
    name: VariantName,
    parent: impl Display,
    payload: Option<impl Display>,
) -> String;
```

Reference search previously passed `member_definitions(db, client, member).next()` directly as the optional declaration of a record key. This made a miss look like a declaration without a location. The record change checks for a matching declaration before running the reference search.

```rust
// from crates/isograph_lsp/src/references.rs, after record navigation
Some(NavigationTarget::Member(member)) => match member_definitions(db, client, member).next() {
    Some(declaration) => ReferencesUnderCursor::Target(references_to(
        db,
        client,
        ReferenceTarget::Member(member),
        declaration.wrap_some(),
    )),
    None => ReferencesUnderCursor::NoTarget,
},
```

With variants, the iterator's item becomes optional. A built-in variant such as `Option.Some` supplies `Some(None)` from `.next()`. An unknown member such as `Option.Other` supplies `None` and has no references. This replaces the `.next().flatten()` in the variant navigation section.

```rust
// from crates/isograph_lsp/src/references.rs, after variant navigation
Some(NavigationTarget::Member(member)) => match member_definitions(db, client, member).next() {
    Some(declaration) => ReferencesUnderCursor::Target(references_to(
        db,
        client,
        ReferenceTarget::Member(member),
        declaration,
    )),
    None => ReferencesUnderCursor::NoTarget,
},
```
