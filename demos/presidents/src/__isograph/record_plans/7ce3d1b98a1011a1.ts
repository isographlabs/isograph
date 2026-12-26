import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import {
  loadable,
  readFields,
  returnData,
  wholeRecord,
} from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../application/components/Portrait.tsx';
import {
  facts as President__facts__resolver,
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
} from '../../data-layer/fields.ts';
import record_plan__482763a48d545d19 from './482763a48d545d19';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__facts__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: loadable(record_plan__482763a48d545d19),
      args: [],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'facts' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
      {
        alias: 'loadFacts' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
    ]),
  ],
});
