export const rootValue = {
  id: 'query',
  pet: ({ id }: { readonly id: string }) => ({
    id,
    stats: { weight: 12 },
    collar: null,
    query: rootValue,
  }),
};

export const args = { 'fn(id: String) => Page(id)': ['1'] };
