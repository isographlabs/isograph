// The query of `loadFriends` has the parameter `skip` of the field around it,
// the parameter `first` of the `fn` and the ID of the pet.
export const Page = iso(`
  field Root.Page(id: String, skip: Number) {
    pet(id) {
      when Some {
        loadFriends: fn(first: Number) => friends(first, skip) {
          name
          friends(first, 0) {
            age
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String, skip: Number) => Page(id, skip)`);
