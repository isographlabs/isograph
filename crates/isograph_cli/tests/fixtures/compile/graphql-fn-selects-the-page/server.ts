export const rootValue = {
  count: 1,
  pet: { id: '1', name: 'Makayla', age: 11 },
};

export const args = {
  'fn(id: String) => Cell* { match pet(id) { Pending => {}, Ready => match { Err => {}, Ok => match { None => {}, Some => { age, PetCard } } } }, count }': ['1'],
  'fn() => count': [],
};
