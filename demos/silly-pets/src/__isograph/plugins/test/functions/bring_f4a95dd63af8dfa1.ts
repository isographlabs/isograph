type Input<U> = { readonly parameters: { readonly toy: U } };

export const bring = <U>({ parameters: { toy } }: Input<U>) => toy;
