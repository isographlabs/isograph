import * as store from '../../../store';

export const Person$pets = store.readLinks('Person', 'pets', store.record<import('../../../../../types').Pet>);
