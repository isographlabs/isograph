import * as store from './store';

export const Person$pets = store.readLinks('Person', 'pets', store.record<import('../../types').Pet>);
export const Person$posts = store.readLinks('Person', 'posts', store.record<import('../../types').BlogPost>);
