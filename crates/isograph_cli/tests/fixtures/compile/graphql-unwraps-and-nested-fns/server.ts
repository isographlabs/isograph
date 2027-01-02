export const rootValue = {};

export const args = {
  'fn() => { load: fn() => Async* { pets { name } } }': [],
  'fn() => Async* { pets { name, load: fn() => name } }': [],
  'fn() => { pets { load: fn() => Async* { name } } }': [],
  'fn() => Cell* { cells { load: fn() => Async(*await) { *await name } } }': [],
  'fn() => { home { load: fn() => Cell* Async* when Inside { name } } }': [],
  'fn() => Result* { twice { load: fn() => { when Some { when Ok { name } } } } }': [],
  'fn() => Result* { both { load: fn() => Result* { when Ready { name } } } }': [],
  'fn() => Result* { both { load: fn() => Result* when Ready { name } } }': [],
};
