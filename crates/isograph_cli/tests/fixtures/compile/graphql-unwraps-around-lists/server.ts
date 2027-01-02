export const rootValue = {};

export const args = {
  'fn() => Cell* Async* pets { mood }': [],
  'fn() => Cell* Async* arriving { mood }': [],
  'fn() => Cell* Async* nobody { mood }': [],
  'fn() => Cell* Async* { guests { mood } }': [],
  'fn() => Async* Result* { friends { name } }': [],
  'fn() => Cell* { kennel { pets { Async* mood } } }': [],
  'fn() => Async(*await) { pets { *await name, later: name } }': [],
  'fn() => Cell(*live) { kennel { pets { later: Async* *live mood } } }': [],
  'fn() => Async* { kennel { pets { name, later: Async* { name } } } }': [],
};
