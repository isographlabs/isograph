import { outputValue } from '../../../outputValue';
import { readField } from '../../../readField';

export const Pet$tagline = readField('Pet', 'tagline', outputValue<string>);
