// Braces are on the value in a `Cell` that an unwrap removes, also if the
// `Cell` is in a member, in a payload or in an item of a list. Braces on a
// `Cell` that stays are on the `Cell`, so its `slow` holds the `Cell`.
import { applyDirectly, createCell } from '@isograph/runtime';

iso(`struct Pet { name: String }`);
iso(`struct Kennel { favorite: Cell<Pet>, pets: Array<Cell<Pet>> }`);
iso(`struct Crate<T> { content: T }`);
iso(`enum Home { Outside, Inside(Cell<Pet>) }`);
iso(`enum Either<A, B> { Left(A), Right(B) }`);
iso(`enum Plural<T> { One(T), Many(Array<T>) }`);

const makayla = { name: 'Makayla' };
const mimi = { name: 'Mimi' };

export const pet = iso(`field Root.pet to Cell<Pet>`)(() =>
  applyDirectly(createCell(makayla)),
);
export const groups = iso(`field Root.groups to Array<Cell<Array<Pet>>>`)(
  () => applyDirectly([createCell([makayla, mimi]), createCell([])]),
);
export const kennel = iso(`field Root.kennel to Kennel`)(() =>
  applyDirectly({
    favorite: createCell(makayla),
    pets: [createCell(makayla), createCell(mimi)],
  }),
);
export const crate = iso(`field Root.crate to Crate<Cell<Pet>>`)(() =>
  applyDirectly({ content: createCell(makayla) }),
);
export const home = iso(`field Root.home to Home`)(() =>
  applyDirectly({ kind: 'Home.Inside', value: createCell(makayla) }),
);
export const maybe = iso(`field Root.maybe to Option<Cell<Pet>>`)(() =>
  applyDirectly({ kind: 'Option.Some', value: createCell(makayla) }),
);
export const either = iso(`field Root.either to Either<Cell<Pet>, String>`)(
  () => applyDirectly({ kind: 'Either.Left', value: createCell(makayla) }),
);
export const plural = iso(`field Root.plural to Plural<Cell<Pet>>`)(() =>
  applyDirectly({
    kind: 'Plural.Many',
    value: [createCell(makayla), createCell(mimi)],
  }),
);
export const slow = iso(`field<T> T.slow to Async<T>`)(({ self }) =>
  applyDirectly({ kind: 'Async.Ready', value: self }),
);

iso(`fn() => Cell* { kennel { favorite { name }, pets { name } }, crate { content { name } } }`);
iso(`fn() => Cell* { groups { name } }`);
iso(`fn() => Cell* { maybe { when Some { name } }, home { when Inside { name } } }`);
iso(`fn() => { home { later: Cell* { when Inside { name } } }, maybe { later: Cell* { when Some { name } } } }`);
iso(`fn() => Cell* { match either { Left => { name }, Right => {} } }`);
iso(`fn() => Cell* { plural { when One { name }, when Many { name } } }`);
iso(`fn() => { pet { slow } }`);
iso(`fn() => Async* { pet { slow } }`);
iso(`fn() => { Async* pet { slow } }`);
