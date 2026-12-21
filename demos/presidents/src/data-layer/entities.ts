import { iso } from '../__isograph/iso';
import type { Term } from '../__isograph/types';

export const Root = iso(`entity Root`)<null>();

iso(`struct Term { start: Number, end: Number }`);

iso(`enum Neighbor { Predecessor, Successor }`);

export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: string;
  readonly term: Term;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
}>();

/**
 * A name, backed by a string. It is an entity of its own, so a field on
 * String, such as `uppercase`, is not a field on a name.
 */
export const Name = iso(`entity Name`)<string>();
