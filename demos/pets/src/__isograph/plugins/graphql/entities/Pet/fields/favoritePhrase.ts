import { outputOption } from '../../../outputOption';
import { readField } from '../../../readField';

export const Pet$favoritePhrase = readField('Pet', 'favoritePhrase', outputOption((value) => value as string));
