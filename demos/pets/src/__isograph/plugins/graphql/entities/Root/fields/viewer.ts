import * as store from '../../../store';

export const Root$viewer = store.readLink('Query', 'viewer', store.record<import('../../../../../types').Person>);
