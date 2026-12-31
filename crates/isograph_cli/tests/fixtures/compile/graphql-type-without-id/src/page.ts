// `PetStats` and `Collar` have no field `id`. The query asks for the `weight`,
// and for the `__typename` of the collar, because the page selects no field of
// it. A call of `loadId` sends no request, because `node(id)` cannot find the
// query type, which has the ID `__ROOT` in the store.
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
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
