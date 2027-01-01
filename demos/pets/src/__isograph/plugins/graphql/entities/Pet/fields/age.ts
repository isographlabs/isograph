import { outputValue } from '../../../outputValue';
import { readScalar } from '../../../readScalar';

export const Pet$age = readScalar('Pet', 'age', outputValue<number>);
