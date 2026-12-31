const kiki = { id: '3', name: 'Kiki', friend: null };
const mimi = { id: '2', name: 'Mimi', friend: kiki };
const makayla = { id: '1', name: 'Makayla', friend: mimi };

export const rootValue = { pet: () => makayla };

export const args = { 'fn(id: String) => Page(id)': ['1'] };
