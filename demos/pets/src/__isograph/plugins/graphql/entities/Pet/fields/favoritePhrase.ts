import { outputOption } from '../../../outputOption';
import { outputValue } from '../../../outputValue';
import { readField } from '../../../readField';

export const Pet$favoritePhrase = readField('Pet', 'favoritePhrase', outputOption(outputValue<string>));
