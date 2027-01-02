// The query of `loadFriends` has the parameter `skip` of the field around it,
// the parameter `first` of the `fn` and the ID of the pet.
export const Page = iso(`
  field Root.Page(id: String, skip: Number) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            loadFriends: fn(first: Number) => Cell* Result* Async* friends(first, skip) {
              name
              friends(first, 0) {
                age
              }
            }
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String, skip: Number) => Page(id, skip)`);
