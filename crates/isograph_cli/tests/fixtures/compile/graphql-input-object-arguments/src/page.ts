// The server returns the JSON of each argument. A literal and a parameter with
// the same value read the same field of the store.
export const Page = iso(`
  field Root.Page(
    filter: PetFilter
    age: Number
    noName: Option<String>
    noFilter: Option<PetFilter>
  ) => {
    literal: filter(
      PetFilter {
        name: Option.None
        species: Option.Some([Option.Some(Species.DOG), Option.None])
        minimumAge: 8
        clinic: Option.Some(
          ClinicFilter {
            city: Option.Some("Dreamland")
            patient: Option.Some(
              PetFilter {
                name: Option.None
                species: Option.None
                minimumAge: 0
                clinic: Option.None
                or: Option.None
              }
            )
          }
        )
        or: Option.Some(
          [
            Option.None
            Option.Some(
              PetFilter {
                name: Option.None
                species: Option.None
                minimumAge: 0
                clinic: Option.None
                or: Option.None
              }
            )
          ]
        )
      }
    )
    parameter: filter(filter)
    parametersInMembers: filter(
      PetFilter {
        name: noName
        species: Option.None
        minimumAge: age
        clinic: Option.None
        or: Option.Some([noFilter])
      }
    )
    noLiteral: filterOrNull(Option.None)
    noParameter: filterOrNull(noFilter)
    defaultOfALiteral: filterOrDefault(Option.None)
    defaultOfAParameter: filterOrDefault(noFilter)
    list: filters([Option.Some(filter), Option.None])
  }
`)(({ data }) => data);

iso(`fn(filter: PetFilter, age: Number, noName: Option<String>, noFilter: Option<PetFilter>) => Page(filter, age, noName, noFilter)`);
