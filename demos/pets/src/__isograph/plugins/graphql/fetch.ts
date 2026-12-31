import type { GraphQLStore } from './store';

/**
 * Sends a request and returns the body of the response, an object with `data`
 * or `errors`.
 */
export type GraphQLFetch = (
  text: string,
  variables: { readonly [name: string]: unknown },
) => Promise<unknown>;

type ResponseBody = {
  readonly data: ResponseObject;
  readonly errors?: unknown;
};

type ResponseObject = { readonly [responseKey: string]: unknown };

type Selection = {
  readonly responseKey: string;
  readonly field: string;
  /** Each argument with the position of its value in the variables. */
  readonly args: ReadonlyArray<readonly [string, number]>;
  readonly link: {
    readonly type: string;
    readonly selections: ReadonlyArray<Selection>;
  } | null;
};

type Input = {
  /** The record of the `fn`. */
  readonly self: unknown;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly graphqlFetch: GraphQLFetch;
    readonly variables: ReadonlyArray<unknown>;
  };
};

/** GraphQL has `null` or the value itself where iso has an `Option`. */
function graphqlValue(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(graphqlValue);
  }
  return typeof value === 'object' && value != null && 'value' in value
    ? graphqlValue(value.value)
    : value;
}

/** The items of a list, the one object of a link, or nothing for `null`. */
const itemsOf = (value: unknown): ReadonlyArray<unknown> =>
  [value].flat().filter((item) => item != null);

/**
 * The function of the step that sends a request. It writes the response into
 * the store, unless its cleanup runs first. `selections` are on the query type,
 * or on the record of the nested `fn`, which the request finds with
 * `node(id: $id)`. `type` is the type of that object.
 */
export const sendRequest =
  (
    text: string,
    root: 'Query' | 'Node',
    type: string,
    selections: ReadonlyArray<Selection>,
  ) =>
  ({ self, parameters: { graphqlStore, graphqlFetch, variables } }: Input) => {
    const id = root === 'Node' ? (self as { readonly id: string }).id : null;
    const cellOf = (type: string, id: string | null, selection: Selection) =>
      graphqlStore.cell(
        type,
        id,
        selection.field,
        Object.fromEntries(
          selection.args.map(([name, index]) => [name, variables[index]]),
        ),
      );

    // The fields of an object are written before the link to it, so a reader
    // that follows a new link finds them.
    function write(
      type: string,
      id: string | null,
      selections: ReadonlyArray<Selection>,
      data: ResponseObject,
    ) {
      for (const selection of selections) {
        const value = data[selection.responseKey];
        const cell = cellOf(type, id, selection);
        const { link } = selection;
        if (link == null) {
          cell.write(value);
          continue;
        }
        const objects = itemsOf(value) as ReadonlyArray<
          ResponseObject & { readonly id: string }
        >;
        for (const object of objects) {
          write(link.type, object.id, link.selections, object);
        }
        const ids = objects.map(({ id }) => id);
        cell.write(Array.isArray(value) ? ids : (ids[0] ?? null));
      }
    }

    function visitCellsWithoutValue(
      type: string,
      id: string | null,
      selections: ReadonlyArray<Selection>,
      visit: (cell: ReturnType<typeof cellOf>) => void,
    ) {
      for (const selection of selections) {
        const cell = cellOf(type, id, selection);
        const { result } = cell.getUnsafe();
        const { link } = selection;
        if (result?.kind !== 'Ok') {
          visit(cell);
        } else if (link != null) {
          for (const id of itemsOf(result.value)) {
            visitCellsWithoutValue(
              link.type,
              id as string,
              link.selections,
              visit,
            );
          }
        }
      }
    }

    visitCellsWithoutValue(type, id, selections, (cell) => cell.clearError());
    let isCleanedUp = false;
    graphqlFetch(text, {
      ...(id == null ? {} : { id }),
      ...Object.fromEntries(
        variables.map((value, index) => [`v${index}`, graphqlValue(value)]),
      ),
    })
      .then((body) => {
        const { data, errors } = body as ResponseBody;
        if (errors != null) {
          throw new Error('The GraphQL request failed.', { cause: errors });
        }
        const object = id == null ? data : data['node'];
        if (id != null && object == null) {
          throw new Error(`The server has no ${type} with the ID ${id}.`);
        }
        if (!isCleanedUp) {
          write(type, id, selections, object as ResponseObject);
        }
      })
      .catch((error: unknown) => {
        if (!isCleanedUp) {
          visitCellsWithoutValue(type, id, selections, (cell) =>
            cell.writeError(error),
          );
        }
      });
    return [
      null,
      () => {
        isCleanedUp = true;
      },
    ] as const;
  };
