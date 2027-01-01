import * as store from '../../../store';

export const Pet$potentialBestFriends = store.readLinks('Pet', 'potentialBestFriends', store.record<import('../../../../../types').Pet>);
