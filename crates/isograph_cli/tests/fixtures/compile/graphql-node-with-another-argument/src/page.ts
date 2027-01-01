// `node` has other arguments, which a query can leave out.
export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          load: fn() => age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
