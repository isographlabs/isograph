import { applyDirectly } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const root = iso(`
  field Pet.root to Root
`)(() => applyDirectly(null));
