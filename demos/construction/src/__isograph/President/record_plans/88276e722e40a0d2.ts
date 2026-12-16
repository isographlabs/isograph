import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { PredecessorChain as President__PredecessorChain__resolver } from '../../../ChainPage';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  predecessor as President__predecessor__resolver,
} from '../../../HomePage';
import President__record_plan__88276e722e40a0d2 from './88276e722e40a0d2';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__number__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructDisposableField',
      field: President__predecessor__resolver,
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 1,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__88276e722e40a0d2,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__PredecessorChain__resolver,
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 2,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'PredecessorChain' as SelectionName,
        valueIndex: 3,
      },
    ],
  ],
});
