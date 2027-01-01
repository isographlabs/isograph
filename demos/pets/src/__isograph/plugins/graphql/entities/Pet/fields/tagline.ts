import { readField } from '../../../readField';

export const Pet$tagline = readField('Pet', 'tagline', (value) => value as string);
