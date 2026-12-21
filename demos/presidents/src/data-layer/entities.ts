import { iso } from '../__isograph/iso';
import type { Name, Term } from '../__isograph/types';

export const Root = iso(`entity Root`)<null>();

iso(`struct Name(String)`);

iso(`struct Term { start: Number, end: Number }`);

iso(`enum Neighbor { Predecessor, Successor }`);

export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: Name;
  readonly term: Term;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
}>();
