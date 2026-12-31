export const rootValue = {
  byId: ({ id }: { id: string }) => `the ID ${id}`,
  byOtherId: ({ otherId }: { otherId: string }) => `the other ID ${otherId}`,
  byName: ({ name }: { name: string }) => `the name ${name}`,
  range: ({ from, to }: { from: number; to: number }) => [from, to],
};

export const args = {
  'fn(value: String, from: Number, to: Number) => Page(value, from, to)': [
    'Makayla',
    1,
    2,
  ],
};
