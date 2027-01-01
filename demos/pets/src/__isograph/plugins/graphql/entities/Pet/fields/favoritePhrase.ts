import * as store from '../../../store';

export const Pet$favoritePhrase = store.readScalar('Pet', 'favoritePhrase', store.option(store.value<string>));
