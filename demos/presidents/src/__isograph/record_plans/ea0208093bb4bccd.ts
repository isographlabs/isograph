import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import {
  readFields,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import {
  VicePresidentsPage as Root__VicePresidentsPage__resolver,
  VicePresidentNameplate as VicePresident__Nameplate__resolver,
} from '../../application/pages/VicePresidentsPage.tsx';
import {
  Query$firstVicePresident as Root__firstVicePresident__resolver,
  Query$vicePresidentCount as Root__vicePresidentCount__resolver,
  Query$vicePresident as Root__vicePresident__resolver,
  Query$vicePresidents as Root__vicePresidents__resolver,
} from '../plugins/graphql/Query$fields';
import {
  VicePresident$name as VicePresident__name__resolver,
  VicePresident$nickname as VicePresident__nickname__resolver,
} from '../plugins/graphql/VicePresident$fields';
import { request } from '../plugins/graphql/requests/Query_9da42e330892f675';
import { log } from '../plugins/test/functions/log_6a13bf395934c728';

let recordPlan0: NestedPlan | null = null;
const getRecordPlan0 = (): NestedPlan => (recordPlan0 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: request,
      selfKey: null,
      args: [
        [
          'variables',
          {
            kind: 'List',
            value: [
              {
                kind: 'Variable',
                index: 0 as VariableIndex,
              },
              {
                kind: 'Literal',
                value: 1805,
              },
            ],
          },
        ],
        [
          'graphqlFetch',
          {
            kind: 'Global',
            name: 'graphqlFetch',
          },
        ],
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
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
      kind: 'ConstructField',
      field: Root__firstVicePresident__resolver,
      selfKey: null,
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructField',
      field: Root__vicePresident__resolver,
      selfKey: null,
      args: [
        [
          'id',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
      nested: getRecordPlan2,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__vicePresidentCount__resolver,
      selfKey: null,
      args: [
        [
          'until',
          {
            kind: 'Literal',
            value: 1805,
          },
        ],
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: Root__vicePresidents__resolver,
      selfKey: null,
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
      nested: getRecordPlan3,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__VicePresidentsPage__resolver,
      selfKey: null,
      args: [
        [
          'id',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
      ],
      data: [
        {
          alias: 'firstVicePresident' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'vicePresident' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'vicePresidentCount' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'vicePresidents' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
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
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan1: NestedPlan | null = null;
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__name__resolver,
      selfKey: 'id',
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__nickname__resolver,
      selfKey: 'id',
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__Nameplate__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'nickname' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan1,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__name__resolver,
      selfKey: 'id',
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__nickname__resolver,
      selfKey: 'id',
      args: [
        [
          'graphqlStore',
          {
            kind: 'Global',
            name: 'graphqlStore',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: VicePresident__Nameplate__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'nickname' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
      {
        alias: 'id' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
export default getRecordPlan0;
