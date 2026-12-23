# A list component that takes a selection set

This document explores an idea. Nothing in it is approved.

Can one component render every connection, with rows that each caller selects? Yes. The caller writes this, and `ConnectionList` loads more rows and shows the pending state, the error and Retry.

```tsx
// from src/relayShape.tsx in the prototype, shortened, with the field names of the demo
export const TermsPage = iso(`
  field Root.TermsPage {
    allTerms(10) {
      edges { cursor, node { number, Card } }
      pageInfo { hasNextPage, endCursor }
    }
  }
`)(({ data }) => {
  return function TermsPageComponent() {
    return (
      <ConnectionList pages={data.allTerms} pageSize={10}>
        {({ number, Card }) => (
          <li id={number.toFixed()}>
            <Card />
          </li>
        )}
      </ConnectionList>
    );
  };
});
```

- Is a new feature needed? No. `ConnectionList` is an ordinary generic React component over the hook of the [pagination design](../runtime/pagination-prototype.md). TypeScript infers the type of the row from the selection, so `row.name` is an error here.
- Is the idea coherent? Yes, and i2 already has it. A field declared `to T` receives the selection set of its reader. Such a field can return the list as a component, and the reader then writes `List { number, Card }`. This works today, but not on the `Connection<T>` of the pagination design, because that type is one page and not the list.

The recommendation is the ordinary component. I built what works today in a small project outside the repository, "the prototype" below: the component, the field, and a field with two selection sets.

## 1. An ordinary component

The author of the list writes this once:

```tsx
// from src/ConnectionList.tsx in the prototype, with the type of `pages` shortened
export function ConnectionList<
  TRow,
  TEdge extends { readonly cursor: Key; readonly node: TRow },
  TCursor,
>({ pages, pageSize, children }: {
  readonly pages: ReadonlyCell<
    Requests<Connection<TEdge, TCursor>, UseConnectionSpecPaginationArgs<TCursor>>
  >;
  readonly pageSize: number;
  readonly children: (row: TEdge['node']) => ReactNode;
}) {
  const page = useConnectionSpecPagination(pages);
  return (
    <>
      {page.results.map((edge) => (
        <Fragment key={edge.cursor}>{children(edge.node)}</Fragment>
      ))}
      {page.kind === 'Pending' && <p>Loading…</p>}
      {page.kind === 'Failed' && <button onClick={page.retry}>Retry</button>}
      {page.kind === 'HasMoreRecords' && (
        <button onClick={() => page.fetchMore(pageSize)}>More</button>
      )}
    </>
  );
}
```

The key of a row is the cursor of its edge, so the list needs nothing from `T`.

The cost is that the caller also selects what the list needs: `cursor`, `hasNextPage` and `endCursor`. A caller that leaves out `cursor` or `pageInfo` gets a TypeScript error at `<ConnectionList>`.

## 2. A field declared `to T`

The caller selects only what it renders:

```tsx
// from src/pages.tsx in the prototype, shortened
export const FieldPage = iso(`
  field Root.FieldPage {
    allTerms(2) {
      List { number, Card }
    }
  }
`)(({ data }) => {
  const { List } = data.allTerms;
  return () => <List>{({ number, Card }) => <li id={String(number)}><Card /></li>}</List>;
});
```

The author declares one field for every list:

```iso
field<T> Paginated<T>.List to T
```

The runtime gives its function two functions. `construct` takes a `T` and constructs what all readers selected on it. `read` returns the part of one reader. The field calls `construct` for each row that arrives, and returns a component:

```tsx
// from src/List.tsx in the prototype, shortened
({ self }) => {
  const rows = rowsOf(self);
  return {
    noSelectionSet: () => null,
    mergedSelectionSet: rows.mergedSelectionSet,
    readerSelectionSet: <C, TRow extends object>(
      constructed: Pages<C>,
      read: (constructedRow: C) => TRow,
    ) => {
      const pages = rows.readerSelectionSet(constructed, read);
      return function ListComponent({ children }: ListProps<TRow>) {
        const page = useConnectionSpecPagination(pages);
        // the same JSX as in ConnectionList
      };
    },
  };
}
```

The whole file has 82 lines, and `ConnectionList.tsx` has 47.

### Why the parent is not `Connection<T>`

In the pagination design `Root.allTerms` leads to one `Connection<Term>` for each page. A field on `Connection<T>` therefore gives one component for each page, and `data.allTerms.List` is a type error, because `data.allTerms` is a cell of pages. A page is a struct of edges and `pageInfo`, and it cannot load the page after it.

The prototype adds a type whose value is the whole list: the function that loads a page, and the arguments of the first page.

```iso
entity Paginated<T>
```

`Root.allTerms` then leads to a `Paginated<Term>`. A second field, `Paginated<T>.pages to Connection<T>`, gives the cell of pages to a reader that wants the hook.

A field for one list needs no new type. `field Root.TermList(first: Number) to Term` can call the same function, and the reader writes `TermList(10) { number, Card }`. Each list then needs its own declaration.

### What was checked

- The type of the row is exact. Its keys are `number` and `Card`, `number` is a `number`, and `row.name` is an error.
- The component is the same function when a page arrives, fails or is retried. `readerSelectionSet` runs once for each reader and creates the component, and later pages reach it through a cell. Each card mounted once over two pages and a retry.
- Another execution of the page creates another component. If the application loads the page again, React mounts the list again. `ConnectionList` itself is one function in a module, but its rows are also constructed again.
- Two readers can select different fields. `Numbers: List { number }` and `Names: List { name }` give two components with different rows over one list of requests. A click on More in one of them loads the next page of both.
- Two different fields on one `Paginated` do not share. `List` and `pages` each send their own requests.
- `List` needs no field of `T`. Its function has the whole edge and takes the cursor as the key. In iso it could not select one: `items { id }` in a field on `Paginated<T>` reports "`id` is on `Term`, and this record's type is `T`."

### What the field gives beyond the component

- The caller does not write `edges`, `cursor`, `node` and `pageInfo`.
- The list can change what it reads without a change in any caller.
- The list decides when a row is constructed. The component receives rows that exist already.

### What it costs

- There is one more type, `Paginated<T>`.
- A package cannot provide a field today, as the pagination design explains. `@isograph/react` can export `ConnectionList` now.
- It works against the next step of pagination. With [`loadable` in a selection](loadable.md), `allTerms(first, after)` returns one page, the component owns the list, and `paginated` is deleted. `ConnectionList` then takes the function that loads a page, and its callers keep their selections and their JSX. `List` would need `Paginated<T>` only for itself.

## 3. A selection set as an argument

Nothing here parses today. `List({ id })` reports "Expected a value, found a group opened by '{'." Arguments have no names in i2, so the consistent form is this:

```text
field<T> Paginated<T>.Table(row: SelectionSet<T>, header: SelectionSet<PageInfo>)

Table({ number, Card }, { hasNextPage })
```

A selection set is like a function, not like a number. The field that receives it calls it with a record and gets an object and a cleanup. This is `construct` and `read` again. The set after a field declared `to T` is already one such parameter, without a name.

`loadable { number, Card }` is also a function that constructs a selection set. The difference is who has the record. The reader calls a `loadable` function, and the record is fixed. A field calls `construct`, and supplies a record for each row.

### What it could do that a field `to T` cannot

I tried three uses of such a parameter, and a field `to T` covers each of them.

The first use is two selection sets, one for a row and one for a header. A field can lead to an enum with one variant for each set:

```iso
enum TablePart<T> { Row(T), Header(PageInfo) }
```

```iso
field<T> Paginated<T>.Table to TablePart<T>
```

The caller writes both sets, and leaving out an arm is an error ("This match needs an arm for `Header`."):

```iso
field Root.TablePage {
  allTerms(10) {
    match Table {
      Row => { number, Card }
      Header => { hasNextPage }
    }
  }
}
```

```tsx
// from test/variants.test.tsx in the prototype, shortened
<Table header={({ hasNextPage }) => String(hasNextPage)}>
  {({ number, Card }) => <li id={String(number)}><Card /></li>}
</Table>
```

Both types are exact, so `row.hasNextPage` and `header.number` are errors. The author needs a few casts in the function of `Table`. Often no second set is needed, because the caller can select the header next to the list and render it itself.

The second use is a selection on another type. `Header` is one, because it selects on `PageInfo`.

The third use is a field that passes the set on to another field. `FramedList` puts a title around `List`. Its function calls the function of `List` and passes `construct` and `read` through. This happens in TypeScript, so the literal of `FramedList` does not show it.

Two uses remain. A field with rows could take a second set whose name is in the declaration, without an enum. And a literal could pass its set to another field, as in `List(row)`, where the editor can follow it.

### What it costs

- In the parser, a set becomes a [value](../../../crates/isograph_parser/src/arguments.rs#L74-L85), and every place that knows where a set can stand gets one more parent.
- In the types, a new kind appears. [Iso types](../../../crates/iso_types/src/iso_type.rs#L9-L15) are entities and type parameters. `SelectionSet<T>` is neither a value that iso can write nor a type that a struct should contain, so it needs a rule for where it can stand.
- In the checks, the set is checked against `T` after `T` is known. The checks for fields that need their own value and for arguments that grow have to look inside.
- In the plans, [a step is identified by its field and arguments](../../../crates/isograph_compiler/src/execution_plan.rs#L86-L101). If the set counted as an argument, `Table({ number })` and `Table({ name })` would be two lists with two lists of requests. So sets must stay out of the identity and be merged for each parameter, as the set after the field is today.
- In the generated types, each parameter adds a type parameter to the type of the field, as `TRead` does for the one set today.
- In the editor, completion, hover, go to definition and the formatter need the type of the parameter to handle the set.

## 4. A field as an argument

```text
allTerms(10) { List<Card> }
```

For a field that has a type parameter, this reports "Entity `Card` is not defined." A type argument is a type, and `Card` is a field. Its result has no name in the [mental model](../../../docs-website/docs/design-docs/mental-model.md#entity). A form that accepts fields would accept one field without arguments, which is less than `List { Card }` accepts. It also hides from the caller which props `Card` gets, such as `onSelect`. I see no use for it.

## What others do

- In GraphQL, [every fragment names one type](https://spec.graphql.org/draft/#sec-Type-Conditions), and there are no type parameters, so a fragment for "a connection of anything" cannot be written. In 2017 a [comment on the issue about generic types](https://github.com/graphql/graphql-spec/issues/190#issuecomment-343487643) asked for form 3: `fragment PaginatedList($itemFragment on T) on Pagination<T>`. The page of the current draft for [fragment arguments](https://rfcs.graphql.org/rfcs/1081/) does not mention fragments as arguments.
- In Relay, [`@argumentDefinitions`](https://relay.dev/docs/api-reference/graphql-and-directives/) gives a fragment parameters such as `count`. [`usePaginationFragment`](https://relay.dev/docs/api-reference/use-pagination-fragment/) needs a fragment with `@refetchable` and `@connection`, so each list has its own fragment and calls the hook itself. A shared component can only take the results, as in form 1.
- In upstream Isograph, the hook is generic over the item, and each list selects a loadable field and writes its own JSX, as in [UserRepositoryList.tsx](https://github.com/isographlabs/isograph/blob/262ee53df/demos/github-demo/src/isograph-components/UserRepositoryList.tsx). It has no generic types.

## Recommendation

Add `ConnectionList` to `@isograph/react` after pagination lands, and add nothing to the language. It gives the caller exact rows and one place for loading, errors and Retry. It works with the types of the pagination design as they are, it can be in a package, and it survives the change to `loadable`. The field saves the caller two lines of selection and costs a type that nothing else needs.

A field stays the right form when the list must decide which rows to construct. That needs a type such as `Paginated<T>` in the project, and nothing new in the compiler or the runtime.

## Decisions

1. Is the ordinary component enough? Default: yes.
2. Does i2 get a type for a whole list, such as `Paginated<T>`? Default: no. It comes with the first list that must construct its rows itself.
3. Does i2 get selection sets as arguments? Default: no. The reason to look again is a field that needs two sets and for which the enum is too awkward, or a field that must pass its set on in iso.
4. Does the render function get the node or the edge? Default: the node. An edge has only `cursor` and `node` today. With the edge, a caller could also render fields that a project declares on `Edge<T>`.
5. Does `ConnectionList` render the pending state, the error and the button itself? Default: yes, in a plain form. A page with another design, such as the All terms page that loads while the user scrolls, calls the hook.

## What was run

The prototype was compiled with the `isograph` binary built from i2 on December 23. It uses copies of `paginated`, `createRequests` and the hook from the unfinished pagination work. TypeScript 5.6.3 accepts it, with an expected error for each wrong property and for a missing `cursor` or `pageInfo`. Ten tests with `react-test-renderer` pass. They cover the statements about requests, components and mounting. The quoted compiler errors are output of the binary.

These statements come from reading only: the costs of form 3, how the forms fit with `loadable`, what a package can provide, and the section about others. I did not test the forms in a browser, with a long list, or in the editor.
