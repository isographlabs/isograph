import { iso } from '../__isograph/iso';

export const Root = iso(`
  entity Root
  "Each page starts at Root and looks up presidents by number."
`)<null>();

iso(`
  struct PresidentId(String)
  "A president keeps the same ID across terms and changes to the display name."
`);

iso(`
  struct Name(String)
  "The name includes middle initials, as in James A. Garfield."
`);

iso(`
  struct Term {
    number: Number
    president: President
    start: Number
    end: Number
  }
  "A term covers one continuous stretch in office, even across elections."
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
    id: PresidentId
    name: Name
    portraitUrl: String
    portraitCredit: String
  }
  "Cleveland served two separate terms. Both point to the same president."
`);
