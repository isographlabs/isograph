import { outputValue } from '../../../outputValue';
import { readField } from '../../../readField';

export const Pet$age = readField('Pet', 'age', outputValue<number>);
