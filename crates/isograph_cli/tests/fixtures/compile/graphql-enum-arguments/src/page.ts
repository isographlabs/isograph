// The server returns the JSON of each argument. A literal and a parameter with
// the same value read the same field of the store.
export const Page = iso(`
  field Root.Page(
    dog: Species
    none: Option<Species>
    list: Array<Option<Species>>
  ) => {
    literal: species(Species.DOG)
    parameter: species(dog)
    literalInAnOption: speciesOrNull(Option.Some(Species.CAT))
    parameterInAnOption: speciesOrNull(Option.Some(dog))
    noLiteral: speciesOrNull(Option.None)
    noParameter: speciesOrNull(none)
    defaultOfALiteral: speciesOrCat(Option.None)
    defaultOfAParameter: speciesOrCat(none)
    literalList: speciesList([Option.Some(Species.DOG), Option.None])
    parameterList: speciesList(list)
    parametersInAList: speciesList([Option.Some(dog), none])
  }
`)(({ data }) => data);

iso(`fn(dog: Species, none: Option<Species>, list: Array<Option<Species>>) => Page(dog, none, list)`);
