import { iso } from '../__isograph/iso';

export const Root = iso(`
  entity Root
  "Each page starts here and can look up presidents by number."
`)<null>();

iso(`
  struct Name(String)
  "The almanack keeps the original capitalization of each name."
`);

iso(`
  struct Term {
    start: Number,
    end: Number,
  }
  "The years mark the start and end of one continuous stretch in office."
`);

iso(`
  enum Neighbor {
    Predecessor,
    Successor,
  }
  "The two directions follow the order in which presidents took office."
`);

iso(`
  struct President {
    number: Number,
    name: Name,
    term: Term,
    portraitUrl: String,
    portraitCredit: String,
  }
  "Each record pairs one uninterrupted presidency with a portrait."
`);
