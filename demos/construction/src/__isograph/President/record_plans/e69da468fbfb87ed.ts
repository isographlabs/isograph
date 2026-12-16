import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  name as President__name__resolver,
  othersOnMountRushmore as President__othersOnMountRushmore__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../HomePage';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
import President__record_plan__88e8481264071f07 from './88e8481264071f07';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  selectionSets: [
    [
      {
        alias: 'name' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'yearsInOffice' as SelectionName,
        valueIndex: 1,
      },
    ],
    [
      {
        alias: 'othersOnMountRushmore' as SelectionName,
        valueIndex: 2,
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
    {
      args: [],
      data: null,
      field: President__othersOnMountRushmore__resolver,
      kind: 'ConstructDisposableField',
      nested: President__record_plan__88e8481264071f07,
      selectedWithoutSelectionSet: false,
    },
  ],
});
