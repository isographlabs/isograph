// `Walk` and `Stop` have no field `id`. The generated ID of such an object has
// its index in each list around it, and a `null` keeps its place in the list.
export const Page = iso(`
  field Root.Page {
    pets {
      walks(2020) {
        minutes
        stops {
          street
        }
      }
      walksOrNull {
        when Some {
          minutes
        }
      }
      weeks {
        minutes
      }
      someWeeks {
        when Some {
          minutes
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
