// `PetStats` and `Collar` have no field `id`. The query asks for the `weight`,
// and for the `__typename` of the collar, because the page selects no field of
// it. A call of `loadId` sends a query for the `id` of the query type. It does
// not use `node(id)`, because the store has the query type with the ID
// `__ROOT`.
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
