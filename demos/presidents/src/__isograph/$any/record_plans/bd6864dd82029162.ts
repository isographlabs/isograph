import type { NestedPlan } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [],
  selectionSets: [
    readFields([]),
  ],
});
