// A `when` and an arm are on a payload without the layers that the unwraps in
// scope remove. This holds for an item of a list, for a payload that the
// variant declares itself and for the arm `_`.
import { applyDirectly, createCell } from '@isograph/runtime';

iso(`struct Pet { name: String }`);
iso(`enum Home { Outside, Inside(Cell<Async<Pet>>) }`);
iso(`enum Visit { Nobody, Guest(Result<Pet>) }`);
iso(`enum Visits { Nobody, Guests(Array<Option<Pet>>) }`);
iso(`enum Fetched<T> { Failed, Done(Option<T>) }`);

const makayla = { name: 'Makayla' };
const ready = { kind: 'Async.Ready', value: makayla };
const ok = { kind: 'Result.Ok', value: makayla };
const some = { kind: 'Option.Some', value: makayla };

export const home = iso(`field Root.home to Home`)(() =>
  applyDirectly({ kind: 'Home.Inside', value: createCell(ready) }),
);
export const visit = iso(`field Root.visit to Visit`)(() =>
  applyDirectly({ kind: 'Visit.Guest', value: ok }),
);
export const visits = iso(`field Root.visits to Visits`)(() =>
  applyDirectly({ kind: 'Visits.Guests', value: [some, some] }),
);
export const fetched = iso(`field Root.fetched to Fetched<Pet>`)(() =>
  applyDirectly({ kind: 'Fetched.Done', value: some }),
);
export const results = iso(`field Root.results to Array<Result<Pet>>`)(() =>
  applyDirectly([ok, { kind: 'Result.Err', value: null }]),
);
export const both = iso(`field Root.both to Async<Result<Pet>>`)(() =>
  applyDirectly({ kind: 'Async.Ready', value: ok }),
);
export const deep = iso(`field Root.deep to Option<Cell<Async<Pet>>>`)(() =>
  applyDirectly({ kind: 'Option.Some', value: createCell(ready) }),
);
export const later = iso(`field<T> T.later to Cell<T>`)(({ self }) =>
  applyDirectly(createCell(self)),
);

iso(`fn() => Cell* Async* { home { when Inside { name } } }`);
iso(`fn() => Cell* Async* { match home { Outside => {}, Inside => { name } } }`);
iso(`fn() => Async* { match home { Outside => {}, Inside => {} } }`);
iso(`fn() => Option* { match fetched { Failed => {}, _ => { later } } }`);
iso(`fn() => Option* { match visits { Nobody => {}, _ => { later } } }`);
iso(`fn() => { match both { Pending => {}, _ => { Cell* *_ later } } }`);
iso(`fn() => Result(*r) { results { when Ok { name } } }`);
iso(`fn() => Result(*r) { visit { when Guest { when Ok { name } } } }`);
iso(`fn() => Result(*r) { *r *_ both { Cell* when Ready { name } } }`);
iso(`fn() => Async* { deep { Cell* Async* when Some { name } } }`);
iso(`fn() => Cell* Async(*a) { *a *_ deep { Cell* Async(*b) when Some { name } } }`);
