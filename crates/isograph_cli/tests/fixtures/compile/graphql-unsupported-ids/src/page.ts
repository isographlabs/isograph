// A type exists in Isograph only with the field `id: ID!`. Each of these types
// has another `id`, so its selection is an error, and so is a field on it.
export const Page = iso(`
  field Root.Page => {
    withoutId
    withNullableId
    withStringId
  }
`)(({ data }) => data);

export const card = iso(`
  field WithoutId.card
`)(() => null);

iso(`fn() => Page`);
