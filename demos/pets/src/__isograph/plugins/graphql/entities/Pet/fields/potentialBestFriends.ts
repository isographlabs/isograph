import { outputRecord } from '../../../outputRecord';
import { readLinks } from '../../../readLinks';

export const Pet$potentialBestFriends = readLinks('Pet', 'potentialBestFriends', outputRecord<import('../../../../../types').Pet>);
