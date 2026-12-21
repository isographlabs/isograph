import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ConstructedField } from './executionPlan';

// The generated `iso.ts` and the generated output types use these types.

type WhitespaceCharacter = ' ' | '\t' | '\n';
type Whitespace<In> = In extends `${WhitespaceCharacter}${infer In}`
  ? Whitespace<In>
  : In;
export type MatchesWhitespaceAndString<TString extends string, T> =
  Whitespace<T> extends `${TString}${string}` ? T : never;

/**
 * The type of `iso` for a field declared with `to`. `TRecord` is the backing
 * type of the entity that the field points to. The return types of the three
 * functions are inferred from the field's function.
 */
export type IdentityWithInputTo<TInput, TRecord> = <
  TConstructedField extends ConstructedField<TRecord>,
>(
  field: (input: TInput) => TConstructedField,
) => (input: TInput) => TConstructedField;

/** The type of `iso` for a field declared with `to` and `@disposable`. */
export type DisposableIdentityWithInputTo<TInput, TRecord> = <
  TConstructedField extends ConstructedField<TRecord>,
>(
  field: (input: TInput) => ItemCleanupPair<TConstructedField>,
) => (input: TInput) => ItemCleanupPair<TConstructedField>;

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

export declare const nominal: unique symbol;

type Branded = { readonly [nominal]: ReadonlyArray<unknown> };

type ObjectInput<T> = T extends Branded
  ? keyof T extends typeof nominal
    ? Readonly<Record<PropertyKey, never>>
    : Omit<T, typeof nominal>
  : Omit<T, typeof nominal>;

/** The underlying value of a branded type. */
export type Unbranded<T> = T extends string
  ? string
  : T extends number
    ? number
    : T extends boolean
      ? boolean
      : ObjectInput<T>;

/** The brand exists only in the type. */
export function brand<T extends Branded>(value: Unbranded<T>): T {
  return value as unknown as T;
}
