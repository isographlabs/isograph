import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type Cell,
  getPromiseState,
  type PromiseWrapper,
  wrapResolvedValue,
} from '@isograph/runtime';
import {
  argumentValues,
  type NormalizationAst,
  type Variables,
} from './normalizationAst';
import { keysOfRecords, type StoredRecord } from './records';
import { fieldKey, type GraphQLFetch, type GraphQLStore, ROOT } from './store';

export type Operation = {
  readonly text: string;
  readonly normalizationAst: NormalizationAst;
};

/**
 * The function of the step of a request. If the store has a value for each
 * field of `operation`, it sends nothing. Otherwise it sends the request and
 * writes `data` of the answer into the store. A request fails if the fetch
 * rejects, or if the answer has `errors` or no `data`, and then nothing of the
 * answer is written. Each field that still has no value gets the error as its
 * value, which is the answer if the fetch resolved. The cleanup drops an answer
 * that has not arrived.
 */
export const checkOrFetch =
  ({ text, normalizationAst }: Operation) =>
  ({
    parameters: { graphqlStore, graphqlFetch, ...variables },
  }: {
    readonly parameters: {
      readonly graphqlStore: GraphQLStore;
      readonly graphqlFetch: GraphQLFetch;
      readonly [variable: string]: unknown;
    };
  }): ItemCleanupPair<null> => {
    const cellsWithoutValue = () =>
      reachableCellsWithoutValue(
        graphqlStore,
        normalizationAst,
        variables,
        ROOT,
      );
    if (cellsWithoutValue().length === 0) {
      return [null, () => {}];
    }
    let isDropped = false;
    const fail = (error: unknown) => {
      if (isDropped) {
        return;
      }
      const rejected = rejectedWrapper(error);
      for (const cell of cellsWithoutValue()) {
        cell.set(rejected);
      }
    };
    graphqlFetch({ text, variables })
      .then((answer) => {
        if (isDropped) {
          return;
        }
        const data =
          isObject(answer) && !('errors' in answer)
            ? answer['data']
            : undefined;
        if (isObject(data)) {
          writeFields(graphqlStore, normalizationAst, variables, ROOT, data);
        } else {
          fail(answer);
        }
      })
      .catch(fail);
    return [
      null,
      () => {
        isDropped = true;
      },
    ];
  };

/**
 * The cells without a value that `selections` reach from `record`, through the
 * linked fields that have a value.
 */
function reachableCellsWithoutValue(
  store: GraphQLStore,
  selections: NormalizationAst,
  variables: Variables,
  record: string,
): ReadonlyArray<Cell<PromiseWrapper<unknown>>> {
  return selections.flatMap((selection) => {
    const cell = store.cell(
      record,
      selection.field,
      argumentValues(selection.args, variables),
    );
    const state = getPromiseState(cell.getUnsafe());
    switch (state.kind) {
      case 'Pending':
        return [cell];
      case 'Err':
        return [];
      case 'Ok':
        switch (selection.kind) {
          case 'Scalar':
            return [];
          case 'Linked':
            return keysOfRecords(state.value).flatMap((key) =>
              reachableCellsWithoutValue(
                store,
                selection.selections,
                variables,
                key,
              ),
            );
        }
    }
  });
}

type JsonObject = { readonly [key: string]: unknown };

function isObject(value: unknown): value is JsonObject {
  return typeof value === 'object' && value != null && !Array.isArray(value);
}

/** Sets the cell of each field of `selections` that has a value in `answer`. */
function writeFields(
  store: GraphQLStore,
  selections: NormalizationAst,
  variables: Variables,
  record: string,
  answer: JsonObject,
): void {
  for (const selection of selections) {
    const value = answer[selection.field];
    if (value === undefined) {
      continue;
    }
    const args = argumentValues(selection.args, variables);
    const cell = store.cell(record, selection.field, args);
    switch (selection.kind) {
      case 'Scalar':
        cell.set(wrapResolvedValue(value));
        break;
      case 'Linked':
        cell.set(
          wrapResolvedValue(
            writeLinked(
              store,
              selection.selections,
              variables,
              fieldKey(record, selection.field, args),
              value,
            ),
          ),
        );
        break;
    }
  }
}

type Linked = StoredRecord | null | ReadonlyArray<Linked>;

/**
 * Writes the fields of each record in `value` and returns what the cell of the
 * linked field holds. A record with an `id` in the answer holds it, and it is
 * the key of the record. A record without one holds `path` as its key, with
 * its position in each list.
 */
function writeLinked(
  store: GraphQLStore,
  selections: NormalizationAst,
  variables: Variables,
  path: string,
  value: unknown,
): Linked {
  if (value == null) {
    return null;
  }
  if (Array.isArray(value)) {
    return value.map((item: unknown, position) =>
      writeLinked(store, selections, variables, `${path}.${position}`, item),
    );
  }
  if (!isObject(value)) {
    throw new Error('The answer has a value that is not a record for a link.');
  }
  const id = value['id'];
  if (typeof id === 'string') {
    writeFields(store, selections, variables, id, value);
    return { id };
  }
  writeFields(store, selections, variables, path, value);
  return { storeKey: path };
}

function rejectedWrapper(error: unknown): PromiseWrapper<never> {
  const promise = Promise.reject<never>(error);
  // A rejection that no reader waits for is not an error of the program.
  promise.catch(() => {});
  return { promise, result: { kind: 'Err', error } };
}
