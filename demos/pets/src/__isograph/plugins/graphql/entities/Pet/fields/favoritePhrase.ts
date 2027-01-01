import { outputOption } from '../../../outputOption';
import { outputValue } from '../../../outputValue';
import { readScalar } from '../../../readScalar';

export const Pet$favoritePhrase = readScalar('Pet', 'favoritePhrase', outputOption(outputValue<string>));
