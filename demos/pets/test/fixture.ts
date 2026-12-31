import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { inspect } from 'node:util';
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper, ReadonlyCell } from '@isograph/runtime';
import { buildSchema, graphql, parse, validate } from 'graphql';
import { expect } from 'vitest';
import type { GraphQLFetch } from '../src/__isograph/plugins/graphql/fetch';
import type { GraphQLStore } from '../src/__isograph/plugins/graphql/store';

export const fixtures = fileURLToPath(
  new URL(
    '../../../crates/isograph_cli/tests/fixtures/compile/',
    import.meta.url,
  ),
);

/** The file `server.ts` of a fixture. */
export type Server = {
  readonly rootValue: unknown;
  /**
   * The arguments of each top-level `fn` by its text, and of each nested `fn`
   * that has parameters by its key on the page.
   */
  readonly args: { readonly [fn: string]: ReadonlyArray<unknown> };
};

export const loadServer = (fixture: string): Promise<Server> =>
  import(`${fixtures}${fixture}/server.ts`);

/** The name of the folder of a top-level `fn` in `loadables`. */
export const loadableFolder = (fn: string) =>
  createHash('sha256').update(fn).digest('hex').slice(0, 16);

type Fn = (
  globals: {
    readonly graphqlStore: GraphQLStore;
    readonly graphqlFetch: GraphQLFetch;
  },
  ...args: ReadonlyArray<unknown>
) => ItemCleanupPair<unknown>;

/** The function of the top-level `fn` with this text. */
export async function loadFn(fixture: string, fn: string): Promise<Fn> {
  const file = `loadables/${loadableFolder(fn)}/loadable`;
  const loadable = await import(`${fixtures}${fixture}/__isograph/${file}`);
  return loadable.default;
}

const readJson = (value: unknown): unknown => JSON.parse(JSON.stringify(value));

/** A `graphqlFetch` that runs each query against the schema of the fixture. */
export function createServer(fixture: string, rootValue: unknown) {
  const read = (file: string) =>
    readFileSync(`${fixtures}${fixture}/${file}`, 'utf8');
  const { schema: file, schema_extensions: extensions = [] } = JSON.parse(
    read('isograph.config.json'),
  ).plugins.graphql;
  const schema = buildSchema([file, ...extensions].map(read).join('\n'));
  return (source: string, variables: { readonly [name: string]: unknown }) => {
    expect(validate(schema, parse(source))).toEqual([]);
    const variableValues = readJson(variables) as typeof variables;
    return graphql({ schema, source, rootValue, variableValues }).then(
      readJson,
    );
  };
}

/** A new store, and a function that returns everything in it by its name. */
export async function createStore(fixture: string) {
  const store: { readonly createGraphQLStore: () => GraphQLStore } =
    await import(`${fixtures}${fixture}/__isograph/plugins/graphql/store`);
  const { cell: cellOf } = store.createGraphQLStore();
  const cells = new Map<string, ReadonlyCell<unknown>>();
  const graphqlStore: GraphQLStore = {
    cell: (type, id, field, args) => {
      const cell = cellOf(type, id, field, args);
      const object = id == null ? type : `${type} ${id}`;
      const values = Object.entries(args).map(
        ([name, value]) =>
          `${name}: ${inspect(value, { depth: Infinity, breakLength: Infinity })}`,
      );
      const suffix = values.length === 0 ? '' : `(${values.join(', ')})`;
      cells.set(`${object}.${field}${suffix}`, cell);
      return cell;
    },
  };
  const contents = () =>
    Object.fromEntries(
      [...cells.keys()].sort().map((name) => [name, show(cells.get(name))]),
    );
  return { graphqlStore, contents };
}

/** `inspect` prints `text` without quotes. */
class Word {
  constructor(readonly text: string) {}
  [inspect.custom]() {
    return this.text;
  }
}

export const waits = new Word('waits');
export const throws = (error: unknown) => new Word(`throws ${String(error)}`);

/**
 * What `value` contains now, without its cells and promises. `showFn` returns
 * what replaces the nested `fn` with this key.
 */
export function show(
  value: unknown,
  showFn: (key: string, fn: Function) => unknown = (_, fn) => fn,
  key = '',
): unknown {
  if (typeof value === 'function') {
    return showFn(key, value);
  }
  if (Array.isArray(value)) {
    return value.map((item) => show(item, showFn, key));
  }
  if (typeof value !== 'object' || value == null) {
    return value;
  }
  if ('getUnsafe' in value) {
    return show((value as ReadonlyCell<unknown>).getUnsafe(), showFn, key);
  }
  if ('promise' in value) {
    const { result } = value as PromiseWrapper<unknown>;
    if (result == null) {
      return waits;
    }
    return result.kind === 'Ok'
      ? show(result.value, showFn, key)
      : throws(result.error);
  }
  return Object.fromEntries(
    Object.entries(value).map(([key, item]) => [key, show(item, showFn, key)]),
  );
}
