// Each field is a list of pets, or a list of lists. The server returns `null` at
// each place where the type allows it.
export const Page = iso(`
  field Root.Page {
    pets {
      name
    }
    petsOrNull {
      name
    }
    somePets {
      when Some {
        name
      }
    }
    somePetsOrNull {
      when Some {
        name
      }
    }
    grid {
      name
    }
    gridOrNull {
      name
    }
    someRows {
      name
    }
    someRowsOrNull {
      name
    }
    somePetsInRows {
      when Some {
        name
      }
    }
    somePetsInRowsOrNull {
      when Some {
        name
      }
    }
    somePetsInSomeRows {
      when Some {
        name
      }
    }
    somePetsInSomeRowsOrNull {
      when Some {
        name
      }
    }
    noPets {
      name
    }
    noGrid {
      when Some {
        name
      }
    }
    cube {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
