import { iso } from '../__isograph/iso';

export const Root = iso(`
  entity Root
  "Favorites uses president IDs. The other pages use term numbers."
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
  struct TermNumber(Number)
  "Cleveland served as both the 22nd and the 24th president."
`);

iso(`
  struct Year(Number)
  "A calendar year, such as 1789."
`);

iso(`
  struct Term {
    number: TermNumber
    president: President
    start: Year
    end: Year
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
