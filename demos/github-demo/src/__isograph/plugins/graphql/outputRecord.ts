/** The store has the ID of an object. */
export const outputRecord = <R extends { readonly id: string }>(id: unknown) =>
  ({ id }) as R;
