// Arguments with the same expression and the same type share a variable of the
// query. `byName` has another type, so it has a variable of its own.
export const Page = iso(`
  field Root.Page(value: String, from: Number, to: Number) => {
    byId(value)
    byOtherId(value)
    byName(value)
    range(from, to)
    reversed: range(to, from)
    one: range(1, 1)
  }
`)(({ data }) => data);

iso(`fn(value: String, from: Number, to: Number) => Page(value, from, to)`);
