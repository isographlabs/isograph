import { iso } from '../__isograph/iso';

export const Root = iso(`
  entity Root
  "Pages look up presidents here by their number in the order of succession."
`)<null>();

iso(`
  struct Name(String)
  "A Name is the full name printed under a portrait."
`);

iso(`
  struct Term {
    start: Number,
    end: Number
  }
  "The first and last years in office can coincide, as they did for Garfield."
`);

iso(`
  enum Neighbor {
    Predecessor,
    Successor
  }
  "Neighbor picks a direction in the order of succession."
`);

iso(`
  struct President {
    number: Number,
    name: Name,
    term: Term,
    portraitUrl: String,
    portraitCredit: String
  }
  "Each record covers one continuous stretch in office, even across elections."
`);
