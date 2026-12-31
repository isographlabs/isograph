const makayla = { id: '1', name: 'Makayla' };
const mimi = { id: '2', name: 'Mimi' };

export const rootValue = {
  pets: [makayla, mimi],
  petsOrNull: [makayla],
  somePets: [makayla, null, mimi],
  somePetsOrNull: [null, makayla],
  grid: [[makayla, mimi], [], [mimi]],
  gridOrNull: [[makayla], [mimi]],
  someRows: [null, [makayla, mimi]],
  someRowsOrNull: [[makayla], null],
  somePetsInRows: [[null, makayla], [mimi]],
  somePetsInRowsOrNull: [[makayla, null]],
  somePetsInSomeRows: [null, [null, mimi]],
  somePetsInSomeRowsOrNull: [[makayla, null], null],
  noPets: null,
  noGrid: null,
  cube: [[[makayla], [mimi]], [[]]],
};

export const args = { 'fn() => Page': [] };
