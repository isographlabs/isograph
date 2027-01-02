// Each selection has an argument with a type that the plugin does not support,
// and an error with that type.
export const Page = iso(`
  field Root.Page => {
    time
    timeOrNull
    times
    order
    orderOrNull
    orders
    filter
    filterOrNull
    filters
    clinics
    second
  }
`)(({ data }) => data);

iso(`fn() => Page`);
