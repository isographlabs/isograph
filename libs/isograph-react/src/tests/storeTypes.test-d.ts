import { expectTypeOf, test } from 'vitest';

import type {
  LinkedParentRecordKey,
  ScalarParentRecordKey,
} from '../core/cache';
import type {
  DataId,
  DataTypeValueLinked,
  Link,
  StoreRecord,
  TypeName,
} from '../core/IsographEnvironment';
import type { ReaderLinkedField } from '../core/reader';

test('a client pointer can resolve to a list of lists', () => {
  type Condition = NonNullable<ReaderLinkedField['condition']>;
  expectTypeOf<((Link<'Economist'> | null)[] | null)[]>().toMatchTypeOf<
    ReturnType<ReturnType<Condition>['resolver']>
  >();
});

test('a type name is not an ID, and a plain string is neither', () => {
  expectTypeOf<TypeName>().not.toMatchTypeOf<DataId>();
  expectTypeOf<DataId>().not.toMatchTypeOf<TypeName>();
  expectTypeOf<string>().not.toMatchTypeOf<TypeName>();
  expectTypeOf<string>().not.toMatchTypeOf<DataId>();
});

test('a record has separate keys for linked fields and scalar fields', () => {
  expectTypeOf<
    StoreRecord[LinkedParentRecordKey]
  >().toEqualTypeOf<DataTypeValueLinked>();
  expectTypeOf<ScalarParentRecordKey>().not.toMatchTypeOf<LinkedParentRecordKey>();
  expectTypeOf<string>().not.toMatchTypeOf<keyof StoreRecord>();
});
