import type { ItemCleanupPair } from '@isograph/disposable-types';

// The generated `iso.ts` and the generated output types use these types.

type WhitespaceCharacter = ' ' | '\t' | '\n' | '\r' | '\f' | '\uFEFF';
type Whitespace<In> = In extends `${WhitespaceCharacter}${infer In}`
  ? Whitespace<In>
  : In;
export type MatchesWhitespaceAndString<TString extends string, T> =
  Whitespace<T> extends `${TString}${string}` ? T : never;

/**
 * `T` when it is `TString`, including the whitespace. TypeScript offers a
 * parameter type of `TString` itself as a completion in every `iso` literal.
 */
export type MatchesExactString<TString extends string, T> = T extends TString
  ? T
  : never;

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

/** Says whether two values are equal. */
export type Equal<T> = (a: T, b: T) => boolean;

/**
 * The type of `iso` for an entity. The const it is assigned to has the entity's
 * backing type. Without `equal`, two values are equal by `Object.is`.
 *
 * The parameters of `equal` have the type in the angle brackets. They cannot be
 * annotated with the generated type of the entity, because that type refers to
 * the const, and the type of the const would then refer to itself.
 */
export type Entity = <TBacking>(
  // An optional parameter would accept `undefined`, which cannot be called.
  ...equal: [] | [equal: Equal<TBacking>]
) => TBacking;

/**
 * The type of `iso` for an entity with type parameters. `TEquals` has the
 * comparison of each type argument, in order. A value of a type argument is
 * `unknown` in `equal`, so only its comparison can compare it.
 */
export type GenericEntity<TEquals extends ReadonlyArray<Equal<unknown>>> = <
  TBacking extends () => unknown,
>(
  ...equal: [] | [equal: (...equals: TEquals) => Equal<ReturnType<TBacking>>]
) => TBacking;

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
