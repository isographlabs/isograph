const owner = { id: '1', phone: '555 0100', pets: () => [makayla, mimi] };
const makayla = { id: '1', name: 'Makayla', age: 11, owner };
const mimi = { id: '2', name: 'Mimi', age: 7, owner };

export const rootValue = { pet: makayla };

export const args = { 'fn() => Page': [] };
