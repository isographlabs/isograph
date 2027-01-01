import type { ArgumentName } from '@isograph/runtime';
import type {
  LinkedParentRecordKey,
  ScalarParentRecordKey,
  StoreSelection,
} from '@isograph/store';

declare const fieldNameBrand: unique symbol;
export type FieldName = string & { readonly [fieldNameBrand]: true };

export type GraphQLArguments<T> = ReadonlyArray<T>;
export type ScalarKey = Pick<
  Extract<StoreSelection, { kind: 'StoreSelection.Scalar' }>,
  'kind' | 'key'
>;
export type LinkedKey = Pick<
  Extract<StoreSelection, { kind: 'StoreSelection.Linked' }>,
  'kind' | 'key'
>;
export type GraphQLFieldKey<Link> =
  | (ScalarKey & { readonly link: null })
  | (LinkedKey & { readonly link: NonNullable<Link> });

export function graphQLFieldKey<
  Arg extends { readonly name: ArgumentName },
  Link,
>(
  field: {
    readonly field: FieldName;
    readonly args: GraphQLArguments<Arg>;
    readonly link: Link | null;
  },
  valueOf: (arg: Arg) => unknown,
): GraphQLFieldKey<Link> {
  let key: string = field.field;
  for (const argument of field.args) {
    const value = valueOf(argument);
    if (value !== undefined)
      key += `:${argument.name}=${JSON.stringify(value)}`;
  }
  return field.link == null
    ? {
        kind: 'StoreSelection.Scalar',
        link: null,
        key: key as ScalarParentRecordKey,
      }
    : {
        kind: 'StoreSelection.Linked',
        link: field.link,
        key: key as LinkedParentRecordKey,
      };
}
