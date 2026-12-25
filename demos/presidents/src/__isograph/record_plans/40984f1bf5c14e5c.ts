import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData, wholeRecord } from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../application/components/Portrait.tsx';
import {
  facts as President__facts__resolver,
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
} from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      name: 'President.isFavorite',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      name: 'President.name',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      name: 'President.portraitCredit',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: President__portraitUrl__resolver,
      name: 'President.portraitUrl',
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 3,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      name: 'President.Portrait',
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 4,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__facts__resolver,
      name: 'President.facts',
      args: [],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 5,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 1,
      },
    ]),
    readFields([
      {
        alias: 'facts' as SelectionName,
        valueIndex: 6,
      },
    ]),
  ],
});
