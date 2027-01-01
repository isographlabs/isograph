import { onNextChangeToRecord } from '@isograph/store';
import { expect, onTestFinished, test } from 'vitest';
import type { FieldName } from '../src/__isograph/plugins/graphql/graphQLFieldKey';
import type { ResponseKey } from '../src/__isograph/plugins/graphql/graphqlLinkValues';
import { validateGraphqlResponse } from '../src/__isograph/plugins/graphql/validateGraphqlResponse';
import { createStore, loadFn, show } from './fixture';

test('scalar lists use the nullability of each list and item', () => {
  const responseKey = 'numbers' as ResponseKey;
  const selections = [
    {
      field: 'numbers' as FieldName,
      responseKey,
      args: [],
      nullable: [false, true, false],
      link: null,
    },
  ];
  expect(() => validateGraphqlResponse({}, selections)).not.toThrow();
  expect(() =>
    validateGraphqlResponse({ [responseKey]: [null, [], [1]] }, selections),
  ).not.toThrow();
  expect(() =>
    validateGraphqlResponse({ [responseKey]: null }, selections),
  ).toThrow();
  expect(() =>
    validateGraphqlResponse({ [responseKey]: [[], [1, null]] }, selections),
  ).toThrow();
});

test.each([
  { violation: 'a non-null item', pets: [null] },
  { violation: 'a non-null synthetic ID', pets: [{ id: null, name: 'Mimi' }] },
])(
  'null for $violation rejects the response before the earlier pet is published',
  async ({ pets }) => {
    const fixture = 'graphql-objects';
    const { graphqlStore, contents } = await createStore(fixture);
    const pageFn = await loadFn(fixture, 'fn() => Page');
    const response = Promise.withResolvers<unknown>();
    const [page, dispose] = pageFn({
      graphqlStore,
      graphqlFetch: () => response.promise,
    });
    onTestFinished(dispose);
    const [request] = graphqlStore.retention.retainedQueries;
    const changed = onNextChangeToRecord(graphqlStore, request!.root);
    response.resolve({ data: { noPet: { id: '1', name: 'Makayla' }, pets } });
    await changed;
    expect(contents()).toEqual({
      $Request: {
        '1': {
          state: 'Failure',
          root: { __typename: 'Query', __link: '__ROOT' },
        },
      },
    });
    expect(show(page)).toMatchObject({ noPet: { kind: 'Async.Pending' } });
  },
);
