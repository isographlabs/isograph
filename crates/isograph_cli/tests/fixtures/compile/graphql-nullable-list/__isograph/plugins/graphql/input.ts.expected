/**
 * Makes the value that the server receives from a value in iso. `undefined` is
 * left out of the request.
 */
export type ConvertInput = (value: unknown) => unknown;

/** A variant of an enum, also of `Option`. */
export type Variant<T> = { readonly kind: string; readonly value: T };

export const value: ConvertInput = (value) => value;

/** The server receives the name of the enum value in the schema. */
export const enumValue: ConvertInput = (value) =>
  (value as Variant<unknown>).kind.split('.')[1];

/** The items after an `Option.None` keep their places, so it is `null`. */
export const list =
  (convert: ConvertInput): ConvertInput =>
  (value) =>
    (value as ReadonlyArray<unknown>).map((item) => convert(item) ?? null);

export const option =
  (convert: ConvertInput): ConvertInput =>
  (value) => {
    const { kind, value: some } = value as Variant<unknown>;
    return kind === 'Option.None' ? undefined : convert(some);
  };

/** The object with these keys and values, without each `undefined`. */
export const objectOf = (
  entries: ReadonlyArray<readonly [key: string, value: unknown]>,
): { readonly [key: string]: unknown } =>
  Object.fromEntries(entries.filter(([, value]) => value !== undefined));

/**
 * The object with `members`, in their order. `members` is a function because an
 * object can contain itself.
 */
export const inputObject =
  (
    members: () => ReadonlyArray<
      readonly [name: string, convert: ConvertInput]
    >,
  ): ConvertInput =>
  (value) =>
    objectOf(
      members().map(([name, convert]) => [
        name,
        convert((value as { readonly [member: string]: unknown })[name]),
      ]),
    );
