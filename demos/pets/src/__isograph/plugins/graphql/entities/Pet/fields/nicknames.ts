import { outputList } from '../../../outputList';
import { outputValue } from '../../../outputValue';
import { readScalar } from '../../../readScalar';

export const Pet$nicknames = readScalar('Pet', 'nicknames', outputList(outputValue<string>));
