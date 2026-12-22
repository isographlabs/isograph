import { iso } from '../__isograph/iso';

export const Root = iso(`
  entity Root
  "Each page starts at Root and looks up presidents by number."
`)<null>();

iso(`
  struct Name(String)
  "The name includes middle initials, as in James A. Garfield."
`);

iso(`
  struct Term {
    start: Number
    end: Number
  }
  "The first and last years in office can coincide, as they did for Garfield."
`);

iso(`
  enum Neighbor {
    Predecessor
    "Washington has no predecessor."
    Successor
    "The collection ends with Nixon, so he has no successor here."
  }
  "For John Adams, Predecessor gives Washington and Successor gives Jefferson."
`);

iso(`
  struct President {
    number: Number
    name: Name
    term: Term
    portraitUrl: String
    portraitCredit: String
  }
  "Each record covers one continuous stretch in office, even across elections."
`);
