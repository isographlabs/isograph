import type { ItemCleanupPair } from '@isograph/disposable-types';

// The generated `iso.ts` and the generated output types use these types.

type WhitespaceCharacter = ' ' | '\t' | '\n';
type Whitespace<In> = In extends `${WhitespaceCharacter}${infer In}`
  ? Whitespace<In>
  : In;
export type MatchesWhitespaceAndString<TString extends string, T> =
  Whitespace<T> extends `${TString}${string}` ? T : never;

/**
 * The type of `iso` for a field declared without `to`. The type of the field's
 * value is inferred from its function.
 */
export type IdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => TValue,
) => (input: TInput) => TValue;

/**
 * The type of `iso` for a field declared without `to` and with `@disposable`.
 */
export type DisposableIdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => ItemCleanupPair<TValue>,
) => (input: TInput) => ItemCleanupPair<TValue>;

/**
 * The type of `iso` for an entity. The const it is assigned to has the entity's
 * backing type.
 */
export type Entity = <TBacking>() => TBacking;

/**
 * The key of the brand of a struct or a generic enum. It exists only in
 * types.
 */
export declare const nominal: unique symbol;

type Branded = { readonly [nominal]: ReadonlyArray<unknown> };

/** `T` without its brand: the value that `make` takes. */
export type Unbranded<T> = T extends infer U & Branded
  ? U extends Branded
    ? Omit<U, typeof nominal>
    : U
  : T;

/** The value with its brand, which exists only in the type. */
export function make<T extends Branded>(value: Unbranded<T>): T {
  return value as T;
}

declare const constructedOnRecordBrand: unique symbol;

/**
 * A branded type for the fields constructed on one record. No other type is
 * assignable to it.
 */
export type ConstructedOnRecord = { readonly [constructedOnRecordBrand]: true };

/**
 * Resolves to `TConstructedField`. The type compiles only when the return type
 * of `TMergedSelectionSet` is assignable to the `constructed` parameter of
 * `TReaderSelectionSet`.
 */
export type CheckedConstructedField<
  TConstructedField,
  TMergedSelectionSet extends (
    constructRecord: never,
  ) => ItemCleanupPair<Parameters<TReaderSelectionSet>[0]>,
  TReaderSelectionSet extends (constructed: never, read: never) => unknown,
> = TMergedSelectionSet extends unknown ? TConstructedField : never;
