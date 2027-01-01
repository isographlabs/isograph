export const rootValue = {
  search: () => [
    { __typename: 'Pet', id: '1', name: 'Makayla' },
    { __typename: 'Clinic', id: '1', name: null },
    { __typename: 'Advertisement', text: 'Treats' },
    { __typename: 'Walk', minutes: 20 },
  ],
};

export const args = { 'fn() => Page': [], 'fn() => Names': [] };
