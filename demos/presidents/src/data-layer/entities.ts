import { iso } from '../__isograph/iso';

export const Root = iso(`entity Root`)<null>();

iso(`struct Name(String)`);

iso(`struct Term { start: Number, end: Number }`);

iso(`enum Neighbor { Predecessor, Successor }`);

iso(`struct President {
  number: Number,
  name: Name,
  term: Term,
  portraitUrl: String,
  portraitCredit: String
}`);
