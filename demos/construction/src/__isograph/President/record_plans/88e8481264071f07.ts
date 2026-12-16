import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  predecessor as President__predecessor__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../HomePage';
import President__record_plan__71ca518004934a0b from './71ca518004934a0b';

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
      nested: President__record_plan__71ca518004934a0b,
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
        alias: 'name' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'predecessor' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'yearsInOffice' as SelectionName,
        valueIndex: 3,
      },
    ],
  ],
});
