const checkIns = [
  { id: '1', location: 'Couch', day: 3 },
  { id: '2', location: 'Dreamland', day: 2 },
  { id: '3', location: 'Roof', day: 1 },
];

export const rootValue = {
  pet: {
    id: '1',
    name: 'Makayla',
    checkIns: ({ limit, skip }: { limit: number | null; skip: number }) =>
      checkIns.slice(skip, skip + (limit ?? checkIns.length)),
    nickname: ({ short }: { short: boolean }) => (short ? 'Kay' : 'Princess'),
  },
};

export const args = { 'fn() => Page': [] };
