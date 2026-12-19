import { iso } from '../__isograph/iso';
import type { Name } from '../__isograph/types';

export const Root = iso(`entity Root`)<null>();

export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: Name;
  readonly yearsInOffice: string;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
}>();

/**
 * A name. Its value at run time is a string. It is a type of its own, so a
 * field on String, such as `uppercase`, is not a field on a name.
 */
iso(`struct Name(String)`);

iso(`enum Neighbor { Predecessor, Successor }`);
