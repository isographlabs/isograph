import { outputRecord } from '../../../outputRecord';
import { readLink } from '../../../readLink';

export const Root$viewer = readLink('Query', 'viewer', outputRecord<import('../../../../../types').Person>);
