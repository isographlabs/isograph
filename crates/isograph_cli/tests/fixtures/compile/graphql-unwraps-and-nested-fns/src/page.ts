// An unwrap outside of a nested `fn` removes no layer in it. The unwraps of the
// nested `fn` do, in an item of a list, in a payload and around a list.
import { applyDirectly, createCell } from '@isograph/runtime';

iso(`struct Pet { name: Async<String> }`);
iso(`enum Home { Outside, Inside(Cell<Async<Pet>>) }`);

const makayla = { name: { kind: 'Async.Ready', value: 'Makayla' } };
const mimi = { name: { kind: 'Async.Ready', value: 'Mimi' } };
const ok = { kind: 'Result.Ok', value: makayla };

export const pets = iso(`field Root.pets to Array<Pet>`)(() =>
  applyDirectly([makayla, mimi]),
);
export const cells = iso(`field Root.cells to Array<Cell<Pet>>`)(() =>
  applyDirectly([createCell(makayla), createCell(mimi)]),
);
export const home = iso(`field Root.home to Home`)(() =>
  applyDirectly({
    kind: 'Home.Inside',
    value: createCell({ kind: 'Async.Ready', value: makayla }),
  }),
);
export const both = iso(`field Root.both to Async<Result<Pet>>`)(() =>
  applyDirectly({ kind: 'Async.Ready', value: ok }),
);
export const twice = iso(`field Root.twice to Option<Result<Pet>>`)(() =>
  applyDirectly({ kind: 'Option.Some', value: ok }),
);

iso(`fn() => { load: fn() => Async* { pets { name } } }`);
iso(`fn() => Async* { pets { name, load: fn() => name } }`);
iso(`fn() => { pets { load: fn() => Async* { name } } }`);
iso(`fn() => Cell* { cells { load: fn() => Async(*await) { *await name } } }`);
iso(`fn() => { home { load: fn() => Cell* Async* when Inside { name } } }`);
iso(`fn() => Result* { twice { load: fn() => { when Some { when Ok { name } } } } }`);
iso(`fn() => Result* { both { load: fn() => Result* { when Ready { name } } } }`);
iso(`fn() => Result* { both { load: fn() => Result* when Ready { name } } }`);
