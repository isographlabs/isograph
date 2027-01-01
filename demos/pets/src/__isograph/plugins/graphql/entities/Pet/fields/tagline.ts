import { outputValue } from '../../../outputValue';
import { readScalar } from '../../../readScalar';

export const Pet$tagline = readScalar('Pet', 'tagline', outputValue<string>);
