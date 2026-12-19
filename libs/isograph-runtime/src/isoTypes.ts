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
 * `TMessage` when `TArgument`, the type of an argument that a selection
 * passes, is not assignable to `TParameter`, the type of the parameter that
 * the argument fills, and `never` otherwise.
 */
export type ArgumentMismatch<TArgument, TParameter, TMessage extends string> = [
  TArgument,
] extends [TParameter]
  ? never
  : TMessage;

/**
 * `TIso` when `TMismatch` is `never`. Otherwise a function whose parameter
 * also requires a property named by each message of `TMismatch`, so that
 * passing the field's function to it is an error that names the messages.
 */
export type CheckedArguments<TIso, TMismatch extends string> = [
  TMismatch,
] extends [never]
  ? TIso
  : TIso extends (field: infer TField) => unknown
    ? (field: TField & { readonly [TKey in TMismatch]: never }) => never
    : never;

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
