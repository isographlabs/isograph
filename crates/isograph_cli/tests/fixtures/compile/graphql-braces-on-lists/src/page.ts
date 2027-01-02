// Braces and a `match` after a list are on each item, and the list stays. This
// holds for a list in a field, in a member, in a payload and in another list.
// `later` is a field of each item and not of the list.
import { applyDirectly, createCell } from '@isograph/runtime';

iso(`struct Pet { name: String }`);
iso(`struct Kennel { pets: Array<Pet> }`);
iso(`struct Crate<T> { content: T }`);
iso(`enum Visit { Nobody, Guests(Array<Pet>) }`);

const makayla = { name: 'Makayla' };
const mimi = { name: 'Mimi' };
const henry = { name: 'Henry' };

export const pets = iso(`field Root.pets to Array<Pet>`)(() =>
  applyDirectly([makayla, mimi]),
);
export const groups = iso(`field Root.groups to Array<Array<Pet>>`)(() =>
  applyDirectly([[makayla, mimi], [henry]]),
);
export const kennel = iso(`field Root.kennel to Kennel`)(() =>
  applyDirectly({ pets: [makayla, mimi] }),
);
export const crate = iso(`field Root.crate to Crate<Array<Pet>>`)(() =>
  applyDirectly({ content: [makayla, mimi] }),
);
export const visit = iso(`field Root.visit to Visit`)(() =>
  applyDirectly({ kind: 'Visit.Guests', value: [makayla, mimi] }),
);
export const found = iso(`field Root.found to Result<Array<Pet>>`)(() =>
  applyDirectly({ kind: 'Result.Ok', value: [makayla, mimi] }),
);
export const results = iso(`field Root.results to Array<Result<Pet>>`)(() =>
  applyDirectly([
    { kind: 'Result.Ok', value: makayla },
    { kind: 'Result.Err', value: null },
  ]),
);
export const later = iso(`field<T> T.later to Cell<T>`)(({ self }) =>
  applyDirectly(createCell(self)),
);

iso(`fn() => { pets { name }, all: pets }`);
iso(`fn() => { pets { later } }`);
iso(`fn() => { groups { name }, kennel { pets { name } }, crate { content { name } } }`);
iso(`fn() => { visit { when Guests { name } }, found { when Ok { name } } }`);
iso(`fn() => { match visit { Nobody => {}, _ => { later } } }`);
iso(`fn() => { results { when Ok { name } } }`);
iso(`fn() => { match results { Err => {}, Ok => { name } } }`);
