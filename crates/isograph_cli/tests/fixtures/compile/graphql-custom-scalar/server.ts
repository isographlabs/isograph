export const rootValue = {
  pets: () => [{ id: '1', born: '2021-05-04' }],
  walks: () => 2,
};

export const args = {
  'fn(bornAfter: DateTime, along: Route) => Page(bornAfter, along)': [
    '2020-01-01',
    {
      ends: { second: { lng: 9, lat: 48 }, first: { lng: 8, lat: 47 } },
      detours: [
        {
          ends: { first: { lat: 1, lng: 2 }, second: { lat: 3, lng: 4 } },
          detours: [],
        },
      ],
    },
  ],
};
