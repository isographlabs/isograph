import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  email as User__email__resolver,
  friends as User__friends__resolver,
  name as User__name__resolver,
} from '../../../HomePage';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
import User__record_plan__fda9388c7c88fc7f from './fda9388c7c88fc7f';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: User__email__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: User__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Name__record_plan__38e06ebe44aad386,
    },
    {
      kind: 'ConstructDisposableField',
      field: User__friends__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: User__record_plan__fda9388c7c88fc7f,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'email' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 1,
      },
    ],
    [
      {
        alias: 'friends' as SelectionName,
        valueIndex: 2,
      },
    ],
  ],
});
