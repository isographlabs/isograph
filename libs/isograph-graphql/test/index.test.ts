import type { PromiseWrapper } from '@isograph/runtime';
import { expect, expectTypeOf, test } from 'vitest';
import {
  readNullableRecords,
  readRecord,
  readRecords,
  request,
} from '../src/index';

/** What a reader receives for one record. */
type Pet = { readonly name: string };

declare const requested: ReturnType<typeof request>[0];
declare const single: ReturnType<typeof readRecord>;
declare const records: ReturnType<typeof readRecords>;
declare const nullableRecords: ReturnType<typeof readNullableRecords>;

test('a reader receives the record in the shape of the GraphQL type', () => {
  expectTypeOf<
    ReturnType<typeof requested.readerSelectionSet<unknown, Pet>>
  >().toEqualTypeOf<PromiseWrapper<Pet>>();
  expectTypeOf<
    ReturnType<typeof single.readerSelectionSet<unknown, Pet>>
  >().toEqualTypeOf<Pet>();
  expectTypeOf<
    ReturnType<typeof records.readerSelectionSet<unknown, Pet>>
  >().toEqualTypeOf<ReadonlyArray<Pet>>();
  expectTypeOf<
    ReturnType<typeof nullableRecords.readerSelectionSet<unknown, Pet>>
  >().toEqualTypeOf<ReadonlyArray<Pet> | null>();
});

test.each([
  ['request', request],
  ['readRecord', readRecord],
  ['readRecords', readRecords],
  ['readNullableRecords', readNullableRecords],
])('%s throws', (name, read) => {
  expect(read).toThrow(`\`${name}\` of @isograph/graphql is not implemented.`);
});
