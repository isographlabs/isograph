import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import {
  readFields,
  returnData,
  selectMember,
  wholeRecord,
} from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../application/components/Portrait.tsx';
import { tabTitle as President__tabTitle__resolver } from '../../application/tabTitle.ts';
import {
  isFavorite as President__isFavorite__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../data-layer/fields.ts';
import { log as every_type__log__resolver } from '../plugins/test/0ec497607250a342/log';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: every_type__log__resolver,
      selfKey: null,
      args: [
        [
          'text',
          {
            kind: 'Literal',
            value: 'PresidentRef.fetch',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      selfKey: 'id',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('name'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitCredit'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('portraitUrl'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__tabTitle__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: every_type__log__resolver,
      selfKey: null,
      args: [
        [
          'text',
          {
            kind: 'Literal',
            value: 'the last step of PresidentRef.fetch',
          },
        ],
      ],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
      {
        alias: 'luckyNumber' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'tabTitle' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
    ]),
  ],
});
