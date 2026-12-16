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
  steps: [
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Name__record_plan__38e06ebe44aad386,
    },
    {
      kind: 'ConstructField',
      field: President__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructDisposableField',
      field: President__othersOnMountRushmore__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__88e8481264071f07,
    },
  ],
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
});
