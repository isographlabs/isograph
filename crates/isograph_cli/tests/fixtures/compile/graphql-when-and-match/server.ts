const makayla = {
  id: '1',
  name: 'Makayla',
  age: 11,
  friend: { id: '2', name: 'Mimi', age: 7, friend: null },
};

export const rootValue = {
  pet: ({ id }: { id: string }) => (id === '1' ? makayla : null),
};

export const args = { 'fn() => Page': [] };
