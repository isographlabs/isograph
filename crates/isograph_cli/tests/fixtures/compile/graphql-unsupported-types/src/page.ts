// Each selection has a type that the plugin does not support, and an error with
// that type.
export const Page = iso(`
  field Root.Page => {
    time
    timeOrNull
    times
    species
    speciesOrNull
    speciesList
    node
    nodeOrNull
    nodes
    animal
    animalOrNull
    animals
    stats
    statsOrNull
    statsList
    petsOrNull
    petOrNullList
    petOrNullListOrNull
    petLists
    unknown
    query
  }
`)(({ data }) => data);

iso(`fn() => Page`);
