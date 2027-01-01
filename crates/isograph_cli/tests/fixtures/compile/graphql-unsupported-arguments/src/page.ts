// Each selection has an argument with a type that the plugin does not support,
// and an error with that type.
export const Page = iso(`
  field Root.Page => {
    time
    timeOrNull
    times
    species
    speciesOrNull
    speciesList
    filter
    filterOrNull
    filters
    second
  }
`)(({ data }) => data);

iso(`fn() => Page`);
