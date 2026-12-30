import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import {
  birthplace as President__birthplace__resolver,
  funFact as President__funFact__resolver,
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
            value: 'fn',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__birthplace__resolver,
      selfKey: 'id',
      args: [
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__funFact__resolver,
      selfKey: 'id',
      args: [
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'birthplace' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'funFact' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 0 as ValueIndex,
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
            value: 'the last step of fn',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: (input: {
        readonly data: ReadonlyCell<{
          readonly value: unknown;
        }>;
      }) => input.data.getUnsafe().value,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'value' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
    ]),
  ],
});
