import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import {
  readFields,
  returnData,
  selectMember,
  wholeRecord,
} from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../application/components/Portrait.tsx';
import {
  facts as President__facts__resolver,
  isFavorite as President__isFavorite__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      name: 'President.isFavorite',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('name'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitCredit'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitUrl'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      selfKey: null,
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
      name: 'President.Portrait',
      selfKey: null,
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
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      name: 'every_type.luckyNumber',
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__facts__resolver,
      name: 'President.facts',
      selfKey: null,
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
        alias: 'luckyNumber' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'facts' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
    ]),
  ],
});
