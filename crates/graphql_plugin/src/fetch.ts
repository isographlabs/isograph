import type { GraphQLStore } from './store';

/**
 * Sends a request and returns the body of the response, an object with `data`
 * or `errors`.
 */
export type GraphQLFetch = (
  text: string,
  variables: { readonly [name: string]: unknown },
) => Promise<unknown>;

/** Makes the value for the server from the value in iso. */
export type ConvertInput = (value: unknown) => unknown;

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
  readonly link: Link | null;
};

type Link = {
  readonly type: string;
  readonly listDepth: number;
  readonly selections: ReadonlyArray<Selection>;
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

function mapLinks(
  value: unknown,
  listDepth: number,
  writeObject: (object: ResponseObject) => string,
): unknown {
  if (value == null) return null;
  if (listDepth === 0) return writeObject(value as ResponseObject);
  return (value as ReadonlyArray<unknown>).map((item) =>
    mapLinks(item, listDepth - 1, writeObject),
  );
}

function* itemsOf(value: unknown, listDepth: number): Iterable<string> {
  if (value == null) return;
  if (listDepth === 0) {
    yield value as string;
    return;
  }
  for (const item of value as ReadonlyArray<unknown>) {
    yield* itemsOf(item, listDepth - 1);
  }
}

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
    convertVariables: ReadonlyArray<ConvertInput>,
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
        const ids = mapLinks(value, link.listDepth, (object) => {
          const id = object.id as string;
          write(link.type, id, link.selections, object);
          return id;
        });
        cell.write(ids);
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
        const { value: result } = cell.getUnsafe();
        const { link } = selection;
        if (result?.kind !== 'Result.Ok') {
          visit(cell);
        } else if (link != null) {
          for (const id of itemsOf(result.value, link.listDepth)) {
            visitCellsWithoutValue(link.type, id, link.selections, visit);
          }
        }
      }
    }

    visitCellsWithoutValue(type, id, selections, (cell) => cell.clearError());
    let isCleanedUp = false;
    const requestVariables: Record<string, unknown> = id == null ? {} : { id };
    convertVariables.forEach((convert, index) => {
      const value = convert(variables[index]);
      if (value !== undefined) {
        requestVariables[`v${index}`] = value;
      }
    });
    graphqlFetch(text, requestVariables)
      .then((body) => {
        const { data, errors } = body as ResponseBody;
        const object = id == null ? data : data['node'];
        if (errors != null || object == null) {
          throw new Error('The GraphQL request failed.');
        }
        return object as ResponseObject;
      })
      .then(
        (object) => {
          if (!isCleanedUp) {
            write(type, id, selections, object);
          }
        },
        () => {
          if (!isCleanedUp) {
            visitCellsWithoutValue(type, id, selections, (cell) =>
              cell.writeError(),
            );
          }
        },
      );
    return [
      null,
      () => {
        isCleanedUp = true;
      },
    ] as const;
  };
