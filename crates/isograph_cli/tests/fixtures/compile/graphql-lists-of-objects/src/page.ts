// A list can be null or empty, have items that are null, and contain lists. A
// walk has no ID, so its place in the lists identifies it.
export const Page = iso(`
  field Root.Page => Cell* Result* Async* {
    petsOrNull {
      when Some {
        name
      }
    }
    petOrNullList {
      when Some {
        name
      }
    }
    petOrNullListOrNull {
      when Some {
        when Some {
          name
        }
      }
    }
    petLists {
      name
    }
    walks {
      when Some {
        minutes
      }
    }
    walkLists {
      minutes
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
