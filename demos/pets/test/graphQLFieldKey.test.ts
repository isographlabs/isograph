import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import { expect, test } from 'vitest';
import { cellOf } from '../src/__isograph/plugins/graphql/cellOf';
import type { FieldName } from '../src/__isograph/plugins/graphql/graphQLFieldKey';
import type { ResponseKey } from '../src/__isograph/plugins/graphql/graphqlLinkValues';
import { normalizeGraphQLResponse } from '../src/__isograph/plugins/graphql/normalizeGraphQLResponse';
import { resolveGraphQLSelections } from '../src/__isograph/plugins/graphql/resolveGraphQLSelections';
import {
  createGraphQLStore,
  graphQLRecord,
} from '../src/__isograph/plugins/graphql/store';
import type { GraphQLVariableIndex } from '../src/__isograph/plugins/graphql/validateGraphqlResponse';

test.each([
  { after: 'a:b=c', first: 10, key: 'count:after="a:b=c":first=10' },
  { after: null, first: undefined, key: 'count:after=null' },
  { after: undefined, first: 0, key: 'count:first=0' },
  { after: undefined, first: undefined, key: 'count' },
])('normalization and reads use $key', ({ after, first, key }) => {
  const store = createGraphQLStore();
  const root = graphQLRecord('Query' as TypeName, null);
  const field = 'count' as FieldName;
  const responseKey = 'count_0' as ResponseKey;
  const afterName = 'after' as ArgumentName;
  const firstName = 'first' as ArgumentName;
  const selections = resolveGraphQLSelections(
    [
      {
        field,
        responseKey,
        args: [
          {
            name: afterName,
            value: {
              kind: 'GraphQLArgumentValue.Variable',
              value: 0 as GraphQLVariableIndex,
            },
          },
          {
            name: firstName,
            value: {
              kind: 'GraphQLArgumentValue.Variable',
              value: 1 as GraphQLVariableIndex,
            },
          },
        ],
        nullable: [false],
        link: null,
      },
    ],
    null,
    [after, first],
  );
  normalizeGraphQLResponse(
    store,
    root,
    selections,
    { [responseKey]: 2 },
    new Map(),
  );
  expect(store.store.data[root.__typename]?.[root.__link]).toEqual({
    [key]: 2,
  });

  const args = [afterName, firstName].map((name) => ({
    name,
    convert: (value: unknown) => value,
  }));
  const [cell] = cellOf(
    store,
    {
      type: root.__typename,
      field,
      args,
      link: null,
      listDepth: 0 as ListDepth,
    },
    null,
    { [afterName]: after, [firstName]: first },
  );
  expect(cell.getUnsafe()).toEqual({
    kind: 'Async.Ready',
    value: { kind: 'Result.Ok', value: 2 },
  });
});

test('a missing variable is omitted in an object and becomes null in a list', () => {
  const absent = {
    kind: 'GraphQLArgumentValue.Variable',
    value: 0 as GraphQLVariableIndex,
  } as const;
  const selections = resolveGraphQLSelections(
    [
      {
        field: 'count' as FieldName,
        responseKey: 'count' as ResponseKey,
        args: [
          {
            name: 'filter' as ArgumentName,
            value: {
              kind: 'GraphQLArgumentValue.Object',
              fields: [
                { name: 'after' as ArgumentName, value: absent },
                {
                  name: 'items' as ArgumentName,
                  value: {
                    kind: 'GraphQLArgumentValue.List',
                    items: [
                      absent,
                      { kind: 'GraphQLArgumentValue.Enum', value: 'OPEN' },
                    ],
                  },
                },
                {
                  name: 'limit' as ArgumentName,
                  value: { kind: 'GraphQLArgumentValue.Literal', value: null },
                },
              ],
            },
          },
        ],
        nullable: [false],
        link: null,
      },
    ],
    null,
    [],
  );
  expect(selections[0]?.key).toBe(
    'count:filter={"items":[null,"OPEN"],"limit":null}',
  );
});
