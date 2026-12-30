import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { presidents as Root__presidents__resolver } from '../../data-layer/fields.ts';
import { log as every_type__log__resolver } from '../plugins/test/0ec497607250a342/log';
import record_plan__3840ef827775a534 from './3840ef827775a534';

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
      kind: 'ConstructDisposableField',
      field: Root__presidents__resolver,
      selfKey: null,
      args: [
        [
          'ids',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
      nested: record_plan__3840ef827775a534,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'presidents' as SelectionName,
          valueIndex: 1 as ValueIndex,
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
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
