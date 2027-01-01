import { outputList } from '../../../outputList';
import { readField } from '../../../readField';

export const Pet$nicknames = readField('Pet', 'nicknames', outputList((value) => value as string));
