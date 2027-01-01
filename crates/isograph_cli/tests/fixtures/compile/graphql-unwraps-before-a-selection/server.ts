const makayla = { id: '1', name: 'Makayla', bestFriend: null };
const mimi = { id: '2', name: 'Mimi', bestFriend: makayla };

export const rootValue = {
  pet: ({ id }: { readonly id: string }) => (id === '2' ? mimi : null),
};

export const args = { 'fn() => Page': [] };
