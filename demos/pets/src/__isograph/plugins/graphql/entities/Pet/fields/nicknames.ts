import { outputList } from '../../../outputList';
import { outputValue } from '../../../outputValue';
import { readField } from '../../../readField';

export const Pet$nicknames = readField('Pet', 'nicknames', outputList(outputValue<string>));
