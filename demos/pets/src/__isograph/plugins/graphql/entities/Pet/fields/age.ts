import { readField } from '../../../readField';

export const Pet$age = readField('Pet', 'age', (value) => value as number);
