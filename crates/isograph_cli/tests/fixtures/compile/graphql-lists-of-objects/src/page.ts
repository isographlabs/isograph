// A list can be null or empty, have items that are null, and contain lists.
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
  }
`)(({ data }) => data);

iso(`fn() => Page`);
