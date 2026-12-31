const walk = (minutes: number) => ({
  minutes,
  stops: [{ street: `Street ${minutes}` }, { street: 'Park Avenue' }],
});

export const rootValue = {
  pets: [
    {
      id: '1',
      walks: [walk(10), walk(20)],
      walksOrNull: [null, walk(30)],
      weeks: [[walk(40), walk(50)], [], [walk(60)]],
      someWeeks: [null, [null, walk(70)]],
    },
    { id: '2', walks: [], walksOrNull: null, weeks: [], someWeeks: [] },
  ],
};

export const args = { 'fn() => Page': [] };
