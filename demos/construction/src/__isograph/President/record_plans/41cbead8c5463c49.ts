import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  predecessor as President__predecessor__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../HomePage';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
import President__record_plan__8c61174c1741ea24 from './8c61174c1741ea24';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: Name__record_plan__38e06ebe44aad386,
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
          valueIndex: 2,
        },
      ],
      selectedWithoutSelectionSet: true,
      nested: President__record_plan__8c61174c1741ea24,
    },
    {
      kind: 'ConstructField',
      field: President__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'fullName' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'hasPredecessor' as SelectionName,
        valueIndex: 3,
      },
      {
        alias: 'predecessor' as SelectionName,
        valueIndex: 4,
      },
      {
        alias: 'shouted' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'yearsInOffice' as SelectionName,
        valueIndex: 5,
      },
    ],
    [
      {
        alias: 'name' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'yearsInOffice' as SelectionName,
        valueIndex: 5,
      },
    ],
  ],
});
