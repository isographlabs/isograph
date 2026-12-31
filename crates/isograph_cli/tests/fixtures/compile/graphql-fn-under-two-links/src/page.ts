// The nested `fn` is on a friend of a friend. Its query finds this pet, and not
// the ones on the way to it.
export const Page = iso(`
  field Root.Page {
    pet {
      friend {
        when Some {
          friend {
            when Some {
              load: fn() => name
            }
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
