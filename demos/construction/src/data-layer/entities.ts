// The entities of the data layer. An entity is declared with its backing
// type: the type of the value that a field on the entity receives as `self`.
import { iso } from '../__isograph/iso';

/** The root. It has no data of its own. */
export const Query = iso(`entity Query`)<null>();

/** A presidency, backed by its number. George Washington's is 1. */
export const Presidency = iso(`entity Presidency`)<number>();

/** A president, backed by the record that the endpoint answers with. */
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
