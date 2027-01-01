// The pet and the clinic have the same ID. The store keeps their names apart.
export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          id
          name
        }
      }
    }
    match clinic {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          id
          name
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
