import {
  type DataId,
  getOrCreateCell,
  getParentRecordKey,
  type GraphQLStore,
  graphqlValue,
  ROOT_ID,
  type StoreLink,
} from './store';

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
    /**
     * Where the ID of an object comes from: its field `id`, the constant
     * `ROOT_ID` for the query type, or the link itself.
     */
    readonly id: 'Field' | 'Root' | 'Generated';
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
    const rootLink = { __link: id ?? ROOT_ID, __typename: type };
    const argumentsOf = ({ args }: Selection) =>
      Object.fromEntries(args.map(([name, index]) => [name, variables[index]]));
    const cellOf = (link: StoreLink, selection: Selection) =>
      getOrCreateCell(
        graphqlStore,
        link,
        selection.field,
        argumentsOf(selection),
      );

    // The fields of an object are written before the link to it, so a reader
    // that follows a new link finds them.
    function write(
      parent: StoreLink,
      selections: ReadonlyArray<Selection>,
      data: ResponseObject,
    ) {
      for (const selection of selections) {
        const value = data[selection.responseKey];
        const cell = cellOf(parent, selection);
        const { link } = selection;
        if (link == null) {
          cell.write(value);
          continue;
        }
        const objects = itemsOf(value) as ReadonlyArray<ResponseObject>;
        const links = objects.map((object, index) => {
          const suffix = Array.isArray(value) ? `.${index}` : '';
          const key = getParentRecordKey(
            `${selection.field}${suffix}`,
            argumentsOf(selection),
          );
          const id = {
            Field: object['id'] as DataId,
            Root: ROOT_ID,
            Generated: `${parent.__typename}:${parent.__link}.${key}`,
          }[link.id];
          const child = { __link: id, __typename: link.type };
          write(child, link.selections, object);
          return child;
        });
        cell.write(Array.isArray(value) ? links : (links[0] ?? null));
      }
    }

    function visitCellsWithoutValue(
      parent: StoreLink,
      selections: ReadonlyArray<Selection>,
      visit: (cell: ReturnType<typeof cellOf>) => void,
    ) {
      for (const selection of selections) {
        const cell = cellOf(parent, selection);
        const { result } = cell.getUnsafe();
        const { link } = selection;
        if (result?.kind !== 'Ok') {
          visit(cell);
        } else if (link != null) {
          for (const child of itemsOf(result.value)) {
            visitCellsWithoutValue(child as StoreLink, link.selections, visit);
          }
        }
      }
    }

    visitCellsWithoutValue(rootLink, selections, (cell) => cell.clearError());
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
          write(rootLink, selections, object as ResponseObject);
        }
      })
      .catch((error: unknown) => {
        if (!isCleanedUp) {
          visitCellsWithoutValue(rootLink, selections, (cell) =>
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
