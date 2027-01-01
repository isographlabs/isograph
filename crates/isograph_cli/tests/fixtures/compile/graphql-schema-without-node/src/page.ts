// The query type has no field `node`, so no query asks for the `age`.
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
