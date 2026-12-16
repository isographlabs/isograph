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
  steps: [
    {
      args: [],
      data: null,
      field: President__name__resolver,
      kind: 'ConstructField',
      nested: null,
      selectedWithoutSelectionSet: true,
    },
    {
      args: [],
      data: null,
      field: President__number__resolver,
      kind: 'ConstructField',
      nested: null,
      selectedWithoutSelectionSet: true,
    },
    {
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 1,
        },
      ],
      field: President__predecessor__resolver,
      kind: 'ConstructDisposableField',
      nested: President__record_plan__71ca518004934a0b,
      selectedWithoutSelectionSet: false,
    },
    {
      args: [],
      data: null,
      field: President__yearsInOffice__resolver,
      kind: 'ConstructField',
      nested: null,
      selectedWithoutSelectionSet: true,
    },
  ],
});
