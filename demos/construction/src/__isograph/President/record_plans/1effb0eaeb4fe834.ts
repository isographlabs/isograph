import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  othersOnMountRushmore as President__othersOnMountRushmore__resolver,
  predecessor as President__predecessor__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../HomePage';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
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
        alias: 'othersOnMountRushmore' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'predecessor' as SelectionName,
        valueIndex: 4,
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
  steps: [
    {
      args: [],
      data: null,
      field: President__name__resolver,
      kind: 'ConstructField',
      nested: Name__record_plan__38e06ebe44aad386,
      selectedWithoutSelectionSet: true,
    },
    {
      args: [],
      data: null,
      field: President__othersOnMountRushmore__resolver,
      kind: 'ConstructDisposableField',
      nested: President__record_plan__71ca518004934a0b,
      selectedWithoutSelectionSet: false,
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
          valueIndex: 3,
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
