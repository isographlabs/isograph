// `PetStats` and `Collar` have no field `id`. The query asks for the `weight`,
// and for the `__typename` of the collar, because the page selects no field of
// it. A call of `load` needs the `age`. No query can ask for it with
// `node(id)`. A call of `loadId` sends no request either, because the store has
// the query type with the ID `__ROOT`.
export const Page = iso(`
  field Root.Page(id: String) {
    pet(id) {
      collar
      query {
        loadId: fn() => {
          id
        }
      }
      stats {
        weight
        load: fn() => {
          age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
