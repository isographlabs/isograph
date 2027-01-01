import * as store from './store';

export const Query$pet = store.readLink('Query', 'pet', store.option(store.record<import('../../types').Pet>));
export const Query$petByName = store.readLink('Query', 'petByName', store.option(store.record<import('../../types').Pet>));
export const Query$viewer = store.readLink('Query', 'viewer', store.record<import('../../types').Person>);
