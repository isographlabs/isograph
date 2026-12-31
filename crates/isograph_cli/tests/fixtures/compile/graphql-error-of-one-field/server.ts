export const rootValue = {
  count: 1,
  pet: {
    id: '1',
    name: 'Makayla',
    quote: () => {
      throw new Error('Makayla is too old for an insurance.');
    },
  },
};

export const args = { 'fn() => Page': [] };
