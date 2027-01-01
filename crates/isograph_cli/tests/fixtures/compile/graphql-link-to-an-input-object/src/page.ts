// An input object is a type like every other one, so a linked client field can
// return it, and it can have fields of the project. Its members send no query.
// `best` leads to a pet of the schema, and `load` sends a query for its `age`.
import { applyDirectly } from '@isograph/runtime';

export const favorite = iso(`
  field Root.favorite to PetFilter
`)(() =>
  applyDirectly({
    name: 'Mimi',
    age: { kind: 'Option.Some', value: { from: 3, to: 9 } },
  }),
);

export const best = iso(`
  field PetFilter.best to Pet
`)(() => applyDirectly({ id: '2' }));

export const Page = iso(`
  field Root.Page {
    favorite {
      name
      age {
        when Some {
          from
        }
      }
      best {
        name
      }
      load: fn() => {
        name
        best {
          age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
