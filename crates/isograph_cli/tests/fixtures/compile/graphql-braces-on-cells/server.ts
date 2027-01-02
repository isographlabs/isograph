export const rootValue = {};

export const args = {
  'fn() => Cell* { kennel { favorite { name }, pets { name } }, crate { content { name } } }': [],
  'fn() => Cell* { groups { name } }': [],
  'fn() => Cell* { maybe { when Some { name } }, home { when Inside { name } } }': [],
  'fn() => { home { later: Cell* { when Inside { name } } }, maybe { later: Cell* { when Some { name } } } }': [],
  'fn() => Cell* { match either { Left => { name }, Right => {} } }': [],
  'fn() => Cell* { plural { when One { name }, when Many { name } } }': [],
  'fn() => { pet { slow } }': [],
  'fn() => Async* { pet { slow } }': [],
  'fn() => { Async* pet { slow } }': [],
};
