import { type ConvertInput, objectOf } from './input';
import {
  callSubscriptions,
  type DataId,
  type EncounteredIds,
  getOrInsertRecord,
  getParentRecordKey,
  type GraphQLStore,
  type ObjectValue,
  ROOT_ID,
  type StoreLink,
} from './store';

/**
 * Sends a request and returns the body of the response, an object with `data`
 * or `errors`.
 */
export type GraphQLFetch = (
  text: string,
  variables: Variables,
) => Promise<unknown>;

type NetworkResponse = {
  readonly data?: NetworkResponseObject | null;
  readonly errors?: unknown;
};

type NetworkResponseObject = {
  readonly id?: unknown;
  readonly [networkResponseKey: string]: unknown;
};

/** The value of a field that is an object or a list of objects. */
type LinkedNetworkResponse =
  | NetworkResponseObject
  | ReadonlyArray<NetworkResponseObject>
  | null
  | undefined;

type NormalizationAstNode = NormalizationScalarField | NormalizationLinkedField;

type NormalizationAstNodes = ReadonlyArray<NormalizationAstNode>;

type NormalizationScalarField = {
  readonly kind: 'Scalar';
  readonly fieldName: string;
  readonly arguments: Arguments;
};

type NormalizationLinkedField = {
  readonly kind: 'Linked';
  readonly fieldName: string;
  readonly arguments: Arguments;
  readonly concreteType: string;
  readonly selections: NormalizationAstNodes;
};

/** Each argument with the name of its variable. */
type Arguments = ReadonlyArray<readonly [name: string, variable: string]>;

type Variables = { readonly [name: string]: unknown };

const getNetworkResponseKey = ({
  fieldName,
  arguments: args,
}: NormalizationAstNode) =>
  [
    fieldName,
    ...args.map(([name, variable]) => `${name}___v_${variable}`),
  ].join('____');

const isArray = (value: unknown): value is ReadonlyArray<unknown> =>
  Array.isArray(value);

/** `index` is the position of the object in a list. */
function getDataIdOfNetworkResponse(
  parent: StoreLink,
  networkResponse: NetworkResponseObject,
  { concreteType, fieldName }: NormalizationLinkedField,
  args: ReadonlyArray<readonly [name: string, value: unknown]>,
  index: number | null,
): DataId {
  if (concreteType === 'Query') {
    return ROOT_ID;
  }
  if (typeof networkResponse.id === 'string') {
    return networkResponse.id;
  }
  const field = index == null ? fieldName : `${fieldName}.${index}`;
  return `${parent.__typename}:${parent.__link}.${getParentRecordKey(field, args)}`;
}

/**
 * Writes the fields of the object `parent` into the store, and adds each object
 * that it writes to `mutableEncounteredIds`. `variables` are the values that
 * the server received.
 */
function normalize(
  mutableStore: GraphQLStore,
  normalizationAst: NormalizationAstNodes,
  networkResponse: NetworkResponseObject,
  variables: Variables,
  parent: StoreLink,
  mutableEncounteredIds: EncounteredIds,
): void {
  const mutableRecord = getOrInsertRecord(mutableStore, parent);
  const ids = mutableEncounteredIds.get(parent.__typename) ?? new Set();
  mutableEncounteredIds.set(parent.__typename, ids.add(parent.__link));
  for (const node of normalizationAst) {
    const networkResponseData = networkResponse[getNetworkResponseKey(node)];
    const args = node.arguments.map(
      ([name, variable]) => [name, variables[variable]] as const,
    );
    const parentRecordKey = getParentRecordKey(node.fieldName, args);
    switch (node.kind) {
      case 'Scalar':
        mutableRecord[parentRecordKey] = networkResponseData ?? null;
        break;
      case 'Linked': {
        const normalizeObject = (
          object: NetworkResponseObject,
          index: number | null,
        ): StoreLink => {
          const link = {
            __link: getDataIdOfNetworkResponse(
              parent,
              object,
              node,
              args,
              index,
            ),
            __typename: node.concreteType,
          };
          normalize(
            mutableStore,
            node.selections,
            object,
            variables,
            link,
            mutableEncounteredIds,
          );
          return link;
        };
        const linked = networkResponseData as LinkedNetworkResponse;
        if (linked == null) {
          mutableRecord[parentRecordKey] = null;
        } else if (isArray(linked)) {
          mutableRecord[parentRecordKey] = linked.map(normalizeObject);
        } else {
          mutableRecord[parentRecordKey] = normalizeObject(linked, null);
        }
        break;
      }
    }
  }
}

/**
 * The record of a plan with a request. It is `null` for `Root`. It can be a
 * variant, such as `Option.Some`.
 */
type PlanRecord =
  | ObjectValue
  | { readonly kind: string; readonly value: PlanRecord }
  | null;

type Input = {
  readonly self: PlanRecord;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly graphqlFetch: GraphQLFetch;
    readonly variables: ReadonlyArray<unknown>;
  };
};

/** The object inside each variant of `record`. `undefined` for a `None`. */
function objectInRecord(record: PlanRecord): ObjectValue | null | undefined {
  if (record == null || typeof record !== 'object' || !('kind' in record)) {
    return record;
  }
  return record.kind === 'Option.None'
    ? undefined
    : objectInRecord(record.value);
}

/**
 * The function of the first step of a plan with a request. A field that starts
 * to wait before `endRequest` runs fails if the request fails. The response is
 * written into the store. If the cleanup runs first, the request fails, so that
 * these fields stop waiting. If the record has an ID, the request finds it with
 * `node(id: $id)`. If the record is `None`, nothing is sent, and the promise of
 * the plan is a resolved one. `conversions` has the function for each variable.
 */
export const sendRequest =
  (
    text: string,
    normalizationAst: NormalizationAstNodes,
    conversions: ReadonlyArray<ConvertInput>,
  ) =>
  ({
    self,
    parameters: { graphqlStore: mutableStore, graphqlFetch, variables: values },
  }: Input) => {
    const object = objectInRecord(self);
    if (object === undefined) {
      mutableStore.requests.push(Promise.resolve());
      return [null, () => {}] as const;
    }
    const id = typeof object === 'string' ? undefined : object?.id;
    const variables = objectOf([
      ['id', id],
      ...conversions.map(
        (convert, index) => [`v${index}`, convert(values[index])] as const,
      ),
    ]);
    let isCleanedUp = false;
    const request = graphqlFetch(text, variables).then((response) => {
      if (isCleanedUp) {
        throw new Error('The cleanup ran before the GraphQL response arrived.');
      }
      const { data, errors } = response as NetworkResponse;
      if (errors != null) {
        throw new Error('Network response had errors', { cause: response });
      }
      if (data == null) {
        throw new Error('Network response had no data', { cause: response });
      }
      const [node] = normalizationAst;
      if (
        node?.kind === 'Linked' &&
        // Only `node(id: $id)` has this variable.
        node.arguments[0]?.[1] === 'id' &&
        data[getNetworkResponseKey(node)] == null
      ) {
        const message = `The server has no ${node.concreteType} with the ID ${id}.`;
        throw new Error(message, { cause: response });
      }
      const root = { __link: ROOT_ID, __typename: 'Query' };
      const encounteredIds: EncounteredIds = new Map();
      normalize(
        mutableStore,
        normalizationAst,
        data,
        variables,
        root,
        encounteredIds,
      );
      callSubscriptions(mutableStore, encounteredIds);
    });
    // If the store has every value, no field waits for the request. A failure
    // would then be an unhandled rejection.
    request.catch(() => {});
    mutableStore.requests.push(request);
    return [
      null,
      () => {
        isCleanedUp = true;
      },
    ] as const;
  };

/**
 * The function of the last step of a plan with a request. A plan runs
 * synchronously, so the last request is one of this plan, if no step throws.
 */
export const endRequest = ({
  parameters: { graphqlStore: mutableStore },
}: {
  readonly parameters: { readonly graphqlStore: GraphQLStore };
}) => {
  mutableStore.requests.pop();
};
