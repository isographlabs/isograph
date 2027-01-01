const mimi = { id: '2', name: 'Mimi', friends: [] };
const makayla = { id: '1', name: 'Makayla', friends: [mimi] };
const kiki = { id: '3', name: 'Kiki', friends: null };

export const rootValue = {
  petsById: ({ ids }: { ids: ReadonlyArray<string> }) =>
    ids.map((id) => [makayla, mimi, kiki].find((pet) => pet.id === id)),
};

export const args = {
  'fn(ids: Array<String>) => Page(ids)': [['1', '99', '2', '3']],
};
