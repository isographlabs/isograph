import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { DataId, EncounteredIds, TypeName } from '@isograph/store';
import type { ResponseObject } from './graphqlLinkValues';
import { normalizeGraphQLResponse } from './normalizeGraphQLResponse';
import { resolveGraphQLSelections } from './resolveGraphQLSelections';
import {
  releaseGraphQLRequest,
  retainGraphQLRequest,
  settleGraphQLRequest,
} from './retainGraphQLRequest';
import {
  graphQLRecord,
  markGraphQLRecord,
  notifyGraphQLStore,
  type InputConverters,
  type GraphQLStore,
} from './store';
import {
  validateGraphqlResponse,
  type Selections,
} from './validateGraphqlResponse';

export type GraphQLFetch = (
  text: string,
  variables: { readonly [name: string]: unknown },
) => Promise<unknown>;

type ResponseBody = {
  readonly data?: ResponseObject | null;
  readonly errors?: unknown;
};

type Input = {
  readonly self: unknown;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly graphqlFetch: GraphQLFetch;
    readonly variables: ReadonlyArray<unknown>;
  };
};

export const sendRequest =
  (
    text: string,
    root: 'Query' | 'Node',
    type: TypeName,
    selections: Selections,
    convertVariables: InputConverters,
  ) =>
  ({
    self,
    parameters: { graphqlStore, graphqlFetch, variables },
  }: Input): ItemCleanupPair<null> => {
    const id = root === 'Node' ? (self as { readonly id: DataId }).id : null;
    const values = convertVariables.map((convert, index) =>
      convert(variables[index]),
    );
    const requestVariables: Record<string, unknown> = id == null ? {} : { id };
    values.forEach((value, index) => {
      if (value !== undefined) requestVariables[`v${index}`] = value;
    });
    const resolved = resolveGraphQLSelections(selections, id, values);
    const dataRoot = graphQLRecord(type, null);

    const response = graphqlFetch(text, requestVariables);
    const request = retainGraphQLRequest(graphqlStore, dataRoot, resolved);
    let disposed = false;
    response
      .then((body) => {
        if (disposed) return;
        const { data, errors } = body as ResponseBody;
        if (errors != null || data == null)
          throw new Error('The GraphQL request failed.');
        validateGraphqlResponse(data, selections);
        return data;
      })
      .then(
        (data) => {
          if (disposed || data === undefined) return;
          const changed: EncounteredIds = new Map();
          normalizeGraphQLResponse(
            graphqlStore,
            dataRoot,
            resolved,
            data,
            changed,
          );
          settleGraphQLRequest(graphqlStore, request, 'Success');
          markGraphQLRecord(changed, request.root);
          notifyGraphQLStore(graphqlStore, changed);
        },
        () => {
          if (disposed) return;
          settleGraphQLRequest(graphqlStore, request, 'Failure');
          const changed: EncounteredIds = new Map();
          markGraphQLRecord(changed, request.root);
          notifyGraphQLStore(graphqlStore, changed);
        },
      );
    return [
      null,
      () => {
        disposed = true;
        releaseGraphQLRequest(graphqlStore, request);
      },
    ];
  };
