// The project says that a `DateTime` is a `string`. Nothing selects the field
// `Pet.color`, so the project does not have to define `Color`.
export const DateTime = iso(`entity DateTime`)<string>();

// The value of a struct is sent with its members in one order. A `Route`
// contains a struct with a type parameter, and it can contain itself.
iso(`struct Location { lat: Number, lng: Number }`);
iso(`struct Pair<T> { first: T, second: T }`);
iso(`struct Route { ends: Pair<Location>, detours: Array<Route> }`);

export const Page = iso(`
  field Root.Page(bornAfter: DateTime, along: Route) {
    pets(bornAfter) {
      born
    }
    walks(along)
  }
`)(({ data }) => data);

iso(`fn(bornAfter: DateTime, along: Route) => Page(bornAfter, along)`);
