type IdentityWithParam<TParam> = <TClientFieldReturn>(
  clientField: (param: TParam) => TClientFieldReturn,
) => (param: TParam) => TClientFieldReturn;
export function iso(_isographLiteralText: string): IdentityWithParam<any> {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
