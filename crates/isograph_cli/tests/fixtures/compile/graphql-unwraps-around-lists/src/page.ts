// An unwrap removes a layer in each item of a list, and the list stays. The
// layer is around the selection that the unwrap stands before. It is
// `Async.Pending` while one item is, and `Async.Ready` for an empty list.
import { applyDirectly, createCell } from '@isograph/runtime';

iso(`struct Pet { name: Async<String>, mood: Cell<Async<String>> }`);
iso(`struct Kennel { pets: Array<Pet> }`);

const pet = (name: string) => ({
  name: { kind: 'Async.Ready', value: name },
  mood: createCell({ kind: 'Async.Ready', value: 'happy' }),
});
const makayla = pet('Makayla');
const mimi = pet('Mimi');
const pending = { kind: 'Async.Pending', value: new Promise(() => {}) };
const henry = { name: pending, mood: createCell(pending) };

export const pets = iso(`field Root.pets to Array<Pet>`)(() =>
  applyDirectly([makayla, mimi]),
);
export const arriving = iso(`field Root.arriving to Array<Pet>`)(() =>
  applyDirectly([makayla, henry]),
);
export const nobody = iso(`field Root.nobody to Array<Pet>`)(() =>
  applyDirectly([]),
);
export const guests = iso(`field Root.guests to Cell<Array<Pet>>`)(() =>
  applyDirectly(createCell([makayla, mimi])),
);
export const friends = iso(`
  field Root.friends to Async<Array<Result<Pet>>>
`)(() =>
  applyDirectly({
    kind: 'Async.Ready',
    value: [
      { kind: 'Result.Ok', value: makayla },
      { kind: 'Result.Ok', value: mimi },
    ],
  }),
);
export const kennel = iso(`field Root.kennel to Kennel`)(() =>
  applyDirectly({ pets: [makayla, mimi] }),
);

iso(`fn() => Cell* Async* pets { mood }`);
iso(`fn() => Cell* Async* arriving { mood }`);
iso(`fn() => Cell* Async* nobody { mood }`);
iso(`fn() => Cell* Async* { guests { mood } }`);
iso(`fn() => Async* Result* { friends { name } }`);
iso(`fn() => Cell* { kennel { pets { Async* mood } } }`);
iso(`fn() => Async(*await) { pets { *await name, later: name } }`);
iso(`fn() => Cell(*live) { kennel { pets { later: Async* *live mood } } }`);
iso(`fn() => Async* { kennel { pets { name, later: Async* { name } } } }`);
