// `Result*` stands before `Async*`, so an error shows before every field is there.
export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* Option* pet("2") {
      name
      Option(*nonNull) *nonNull bestFriend {
        name
      }
    }
    nobody: Cell* Result* Async* Option* pet("3") {
      name
    }
    friend: Cell* Result* Async* match pet("2") {
      None => {}
      Some => {
        bestFriend {
          Option* when Some {
            name
          }
        }
      }
    }
    loadFriend: fn() => Cell* Result* Async* Option* pet("2") {
      bestFriend {
        name
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
