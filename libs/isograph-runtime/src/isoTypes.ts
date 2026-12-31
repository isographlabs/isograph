import type { ItemCleanupPair } from '@isograph/disposable-types';

type WhitespaceCharacter = ' ' | '\t' | '\n' | '\r' | '\f' | '\uFEFF';
type Whitespace<In> = In extends `${WhitespaceCharacter}${infer In}`
  ? Whitespace<In>
  : In;
export type MatchesWhitespaceAndString<TString extends string, T> =
  Whitespace<T> extends `${TString}${string}` ? T : never;

/**
 * TypeScript offers a parameter type of `TString` itself as a completion in
 * every `iso` literal.
 */
export type MatchesExactString<TString extends string, T> = T extends TString
  ? T
  : never;

export type IdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => TValue,
) => (input: TInput) => TValue;

export type DisposableIdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => ItemCleanupPair<TValue>,
) => (input: TInput) => ItemCleanupPair<TValue>;

export type Entity = <TBacking>() => TBacking;

declare const constructedOnRecordBrand: unique symbol;

export type ConstructedOnRecord = { readonly [constructedOnRecordBrand]: true };

/**
 * The type compiles only when the return type of `TMergedSelectionSet` is
 * assignable to the `constructed` parameter of `TReaderSelectionSet`.
 */
export type CheckedConstructedField<
  TConstructedField,
  TMergedSelectionSet extends (
    constructRecord: never,
  ) => ItemCleanupPair<Parameters<TReaderSelectionSet>[0]>,
  TReaderSelectionSet extends (constructed: never, read: never) => unknown,
> = TMergedSelectionSet extends unknown ? TConstructedField : never;

export declare const nominal: unique symbol;

type Branded = { readonly [nominal]: ReadonlyArray<unknown> };

type ObjectInput<T> = T extends Branded
  ? keyof T extends typeof nominal
    ? Readonly<Record<PropertyKey, never>>
    : Omit<T, typeof nominal>
  : Omit<T, typeof nominal>;

export type Unbranded<T> = T extends string
  ? string
  : T extends number
    ? number
    : T extends boolean
      ? boolean
      : ObjectInput<T>;

export function brand<T extends Branded>(value: Unbranded<T>): T {
  return value as unknown as T;
}
