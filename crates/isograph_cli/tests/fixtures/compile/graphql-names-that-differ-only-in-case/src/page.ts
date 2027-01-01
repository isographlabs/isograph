// GraphQL allows these names, and Isograph does not.
export const Page = iso(`
  field Root.Page => {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          name
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
