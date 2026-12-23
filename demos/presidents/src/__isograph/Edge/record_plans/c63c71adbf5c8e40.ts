import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  cursor as Edge__cursor__resolver,
  node as Edge__node__resolver,
} from '../../../data-layer/connection';
import Term__record_plan__0d654d664a994b95 from '../../Term/record_plans/0d654d664a994b95';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Edge__cursor__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: Edge__node__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__0d654d664a994b95,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'cursor' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'node' as SelectionName,
        valueIndex: 1,
      },
    ]),
  ],
});
