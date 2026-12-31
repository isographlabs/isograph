// None of these types has the field `id: ID!`, so each one is opaque, and its
// value is the ID in the store. The value of the field `id` is this ID, whatever
// its type is. The store generates an ID if there is no such value.
export const Page = iso(`
  field Root.Page {
    withoutId
    withNullableId
    withNull
    withStringId
    withNumberId {
      id
    }
  }
`)(({ data }) => data);

export const card = iso(`
  field WithoutId.card
`)(() => null);

iso(`fn() => Page`);
