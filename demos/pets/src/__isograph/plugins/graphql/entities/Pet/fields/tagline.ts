import * as store from '../../../store';

export const Pet$tagline = store.readScalar('Pet', 'tagline', store.value<string>);
