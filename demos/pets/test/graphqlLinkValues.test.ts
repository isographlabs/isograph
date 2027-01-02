import type { DataId, ListDepth, TypeName } from '@isograph/store';
import { expect, test, vi } from 'vitest';
import {
  mapLinks,
  type ResponseObject,
} from '../src/__isograph/plugins/graphql/graphqlLinkValues';
import { graphQLRecord } from '../src/__isograph/plugins/graphql/store';

const petType = 'Pet' as TypeName;
const nestedList = 2 as ListDepth;

function petLink({ id }: ResponseObject) {
  return id === undefined ? undefined : graphQLRecord(petType, id);
}

test('writing linked fields preserves every list and visits objects in response order', () => {
  const writeObject = vi.fn(petLink);
  const makayla = { id: 'pet-1' as DataId };
  const mimi = { id: 'pet-2' as DataId };
  const response = [null, [], [mimi, null, makayla], [mimi]];
  expect(mapLinks(response, nestedList, writeObject)).toEqual([
    null,
    [],
    [graphQLRecord(petType, mimi.id), null, graphQLRecord(petType, makayla.id)],
    [graphQLRecord(petType, mimi.id)],
  ]);
  expect(writeObject.mock.calls).toEqual([
    [mimi, [2, 0]],
    [makayla, [2, 2]],
    [mimi, [3, 0]],
  ]);
});

test('missing and null link fields retain their values at any depth', () => {
  const writeObject = vi.fn();
  for (const depth of [0 as ListDepth, 1 as ListDepth, nestedList]) {
    expect(mapLinks(undefined, depth, writeObject)).toBeUndefined();
    expect(mapLinks(null, depth, writeObject)).toBeNull();
  }
  expect(writeObject).not.toHaveBeenCalled();
});

test('an object without an ID leaves the link field missing while its siblings are visited', () => {
  const writeObject = vi.fn(petLink);
  const response = [[{}, { id: 'pet-2' }]];
  expect(mapLinks(response, nestedList, writeObject)).toBeUndefined();
  expect(writeObject.mock.calls).toEqual([
    [{}, [0, 0]],
    [{ id: 'pet-2' }, [0, 1]],
  ]);
});
