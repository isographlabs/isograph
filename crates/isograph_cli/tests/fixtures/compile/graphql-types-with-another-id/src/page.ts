// Only a field `id: ID!` identifies an object. Another `id` is a field like
// every other one.
export const Page = iso(`
  field Root.Page => Cell* Result* Async* {
    withoutId {
      card
    }
    withNullableId {
      id
    }
    withStringId {
      id
      name
    }
    withTheSameStringId {
      id
      name
    }
  }
`)(({ data }) => data);

export const card = iso(`
  field WithoutId.card
`)(({ self }) => self);

iso(`fn() => Page`);
