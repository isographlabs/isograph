import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type ConvertInput, objectOf } from './input';
import {
  type NetworkResponseObject,
  type NormalizationAstNodes,
  normalizeDataIntoRecord,
  type Variables,
} from './normalize';
import type { ToLink } from './read';
import {
  callSubscriptions,
  type EncounteredIds,
  getOrInsertRecord,
  type GraphQLStore,
  ROOT_ID,
  type TypeName,
} from './store';

/** Returns the body of the response, with `data` or `errors`. */
export type GraphQLFetch = (
  text: string,
  variables: Variables,
) => Promise<unknown>;

type NetworkResponse = {
  readonly data?: NetworkResponseObject | null;
  readonly errors?: unknown;
};

type Input<Self> = {
  readonly self: Self;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly graphqlFetch: GraphQLFetch;
    readonly variables: ReadonlyArray<unknown>;
  };
};

export const sendRequest =
  <Self>(
    text: string,
    queryType: TypeName,
    normalizationAst: NormalizationAstNodes,
    conversions: ReadonlyArray<ConvertInput>,
    toLink: ToLink<Self> | null,
  ) =>
  ({
    self,
    parameters: { graphqlStore: mutableStore, graphqlFetch, variables: values },
  }: Input<Self>): ItemCleanupPair<null> => {
    const variables: Variables = objectOf([
      ['id', toLink?.(self).__link],
      ...conversions.map(
        (convert, index) => [`v${index}`, convert(values[index])] as const,
      ),
    ]);
    let isCleanedUp = false;
    void graphqlFetch(text, variables).then((response) => {
      const { data, errors } = response as NetworkResponse;
      if (errors != null) {
        throw new Error('Network response had errors', { cause: response });
      }
      if (isCleanedUp) {
        return;
      }
      const root = { __link: ROOT_ID, __typename: queryType };
      const encounteredIds: EncounteredIds = new Map();
      normalizeDataIntoRecord(
        mutableStore,
        queryType,
        normalizationAst,
        data ?? {},
        getOrInsertRecord(mutableStore, root),
        root,
        variables,
        encounteredIds,
      );
      callSubscriptions(mutableStore, encounteredIds);
    });
    return [
      null,
      () => {
        isCleanedUp = true;
      },
    ];
  };
