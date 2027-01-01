import * as store from '../../../store';

export const Root$pet = store.readLink('Query', 'pet', store.option(store.record<import('../../../../../types').Pet>));
