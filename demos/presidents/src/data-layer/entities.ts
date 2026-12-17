import { iso } from '../__isograph/iso';

export const Root = iso(`entity Root`)<null>();

export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: string;
  readonly yearsInOffice: string;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
}>();

/**
 * A name, backed by a string. It is an entity of its own, so a field on
 * String, such as `uppercase`, is not a field on a name.
 */
export const Name = iso(`entity Name`)<string>();

export const StringEntity = iso(`entity String`)<string>();

export const Int = iso(`entity Int`)<number>();
