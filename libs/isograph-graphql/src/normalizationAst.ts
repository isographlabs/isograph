/**
 * What a request selects on one record. `field` is the name of a field in the
 * schema and its key in the answer. `args` has one value for each parameter of
 * the field that is no global, under the iso name of the parameter, as the
 * function of the field receives it.
 */
export type NormalizationAst = ReadonlyArray<
  | {
      readonly kind: 'Scalar';
      readonly field: string;
      readonly args: Arguments;
    }
  | {
      readonly kind: 'Linked';
      readonly field: string;
      readonly args: Arguments;
      readonly selections: NormalizationAst;
    }
>;

type Arguments = { readonly [parameter: string]: Argument };

type Argument =
  | { readonly kind: 'Variable'; readonly name: string }
  | {
      readonly kind: 'Literal';
      readonly value: string | number | boolean | null;
    }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, Argument]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<Argument> };

export type Variables = { readonly [name: string]: unknown };

/** The values that the function of the field receives for `args`. */
export function argumentValues(
  args: Arguments,
  variables: Variables,
): { readonly [parameter: string]: unknown } {
  return Object.fromEntries(
    Object.entries(args).map(([parameter, argument]) => [
      parameter,
      argumentValue(argument, variables),
    ]),
  );
}

function argumentValue(argument: Argument, variables: Variables): unknown {
  switch (argument.kind) {
    case 'Variable':
      return variables[argument.name];
    case 'Literal':
      return argument.value;
    case 'Object':
      return Object.fromEntries(
        argument.value.map(([key, entry]) => [
          key,
          argumentValue(entry, variables),
        ]),
      );
    case 'List':
      return argument.value.map((item) => argumentValue(item, variables));
  }
}
