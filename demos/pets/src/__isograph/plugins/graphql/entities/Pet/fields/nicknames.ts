import * as store from '../../../store';

export const Pet$nicknames = store.readScalar('Pet', 'nicknames', store.list(store.value<string>));
