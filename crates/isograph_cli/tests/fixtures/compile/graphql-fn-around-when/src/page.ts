// If there is a pet, a call of `load` sends a query for its `age`.
export const Page = iso(`
  field Root.Page(id: String) => Cell* {
    pet(id) {
      load: fn() => when Ready {
        when Ok {
          when Some {
            age
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
