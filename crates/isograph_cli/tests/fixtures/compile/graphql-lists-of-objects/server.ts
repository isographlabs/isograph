const makayla = { id: '1', name: 'Makayla' };
const mimi = { id: '2', name: 'Mimi' };

export const rootValue = {
  petsOrNull: null,
  petOrNullList: [makayla, null],
  petOrNullListOrNull: [null, mimi],
  petLists: [[makayla, mimi], [], [makayla]],
};

export const args = { 'fn() => Page': [] };
