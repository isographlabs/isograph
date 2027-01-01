// The query has the variables
// `{ v0: { species: ['CAT'], minimumAge: 3, or: [{ minimumAge: 9 }] } }`.
export const Page = iso(`
  field Root.Page {
    pets(Option.Some(PetFilter {
      species: Option.Some([Species.CAT])
      minimumAge: 3
      or: Option.Some([PetFilter {
        species: Option.None
        minimumAge: 9
        or: Option.None
      }])
    })) {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
