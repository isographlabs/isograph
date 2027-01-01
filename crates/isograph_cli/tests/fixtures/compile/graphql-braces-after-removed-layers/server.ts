const makayla = { id: '1', name: 'Makayla' };

export const rootValue = { pet: () => makayla };

export const args = {
  'fn(id: String) => Page(id)': ['1'],
  'fn(id: String) => PageWithWhen(id)': ['1'],
};
