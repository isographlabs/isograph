const makayla = { id: '1', name: 'Makayla' };
const mimi = { id: '2', name: 'Mimi' };

export const rootValue = {
  petsOrNull: null,
  petOrNullList: [makayla, null],
  petOrNullListOrNull: [null, mimi],
  petLists: [[makayla, mimi], [], [makayla]],
  walks: [{ minutes: 10 }, null, { minutes: 20 }],
  walkLists: [[{ minutes: 30 }, { minutes: 40 }], [{ minutes: 50 }]],
};

export const args = { 'fn() => Page': [] };
