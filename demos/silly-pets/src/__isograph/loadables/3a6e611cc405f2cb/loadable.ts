import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import {
  cellFunctions,
  constructOnCellValue,
  enumFunctions,
  execute,
  readFields,
  readMatch,
  readValue,
  removeLayers,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { SillyPage as Root__SillyPage__resolver } from '../../../SillyPage.tsx';
import { Wish as SillyPet__Wish__resolver } from '../../../Wish.tsx';
import {
  greeting as SillyPet__greeting__resolver,
  mood as SillyPet__mood__resolver,
  uppercase as String__uppercase__resolver,
} from '../../../sillyFields.ts';
import type { Root__SillyPage__output_type } from '../../entities/Root/fields/SillyPage/output_type';
import { birthday as SillyPet__birthday__resolver } from '../../plugins/test/functions/birthday_ae312d129b19c707';
import { bring as SillyPet__bring__resolver } from '../../plugins/test/functions/bring_f4a95dd63af8dfa1';
import {
  log as every_type__log__resolver,
  log,
} from '../../plugins/test/functions/log_6a13bf395934c728';
import { shout as SillyPet__shout__resolver } from '../../plugins/test/functions/shout_037d7e19d521993b';
import {
  sillyPet as Root__sillyPet__resolver,
  silly as Root__silly__resolver,
} from '../../plugins/test/functions/silly_92a5b2bc8e4813e9';
import type { Voice } from '../../types';

let recordPlan0: NestedPlan | null = null;
const getRecordPlan0 = (): NestedPlan => (recordPlan0 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
      selfKey: null,
      args: [
        {
          name: 'text' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'fn',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: every_type__log__resolver,
      selfKey: null,
      args: [
        {
          name: 'text' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'Silly pets',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: Root__silly__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructField',
      field: Root__sillyPet__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan2,
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Object',
        selections: [
          {
            alias: 'log' as SelectionName,
            layers: null,
          },
          {
            alias: 'silly' as SelectionName,
            layers: null,
          },
          {
            alias: 'sillyPet' as SelectionName,
            layers: {
              kind: 'Object',
              selections: [
                {
                  alias: 'Wish' as SelectionName,
                  layers: null,
                },
                {
                  alias: 'birthday' as SelectionName,
                  layers: null,
                },
                {
                  alias: 'bring' as SelectionName,
                  layers: null,
                },
                {
                  alias: 'greeting' as SelectionName,
                  layers: null,
                },
                {
                  alias: 'name' as SelectionName,
                  layers: null,
                },
                {
                  alias: 'shout' as SelectionName,
                  layers: null,
                },
                {
                  alias: 'toys' as SelectionName,
                  layers: {
                    kind: 'Unwrapped',
                    unwraps: [
                      cellFunctions,
                    ],
                    payload: {
                      kind: 'Removed',
                      unwrapped: 0,
                      index: 0,
                      payload: null,
                    },
                  },
                },
              ],
            },
          },
        ],
      }, Root__SillyPage__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'log' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'silly' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'sillyPet' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
      selfKey: null,
      args: [
        {
          name: 'text' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'the last step of fn',
          },
        },
      ],
      data: null,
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
let recordPlan1: NestedPlan | null = null;
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: String__uppercase__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'uppercase' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
      selfKey: null,
      args: [
        {
          name: 'text' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'Root.sillyPet',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: SillyPet__mood__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan3,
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
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Unwrapped',
        unwraps: [
          enumFunctions('SillyMood.Hungry'),
        ],
        payload: {
          kind: 'Object',
          selections: [
            {
              alias: 'mood' as SelectionName,
              layers: {
                kind: 'Removed',
                unwrapped: 0,
                index: 0,
                payload: null,
              },
            },
            {
              alias: 'name' as SelectionName,
              layers: null,
            },
          ],
        },
      }, SillyPet__Wish__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'mood' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: SillyPet__birthday__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: SillyPet__bring__resolver,
      selfKey: null,
      args: [
        {
          name: 'toy' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'a ball',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: SillyPet__greeting__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: SillyPet__shout__resolver,
      selfKey: null,
      args: [
        {
          name: 'voice' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'voice',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('toys'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan4,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: log,
      selfKey: null,
      args: [
        {
          name: 'text' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'the last step of Root.sillyPet',
          },
        },
      ],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Wish' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
      {
        alias: 'birthday' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'bring' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'greeting' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
      {
        alias: 'shout' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'toys' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('SillyMood.Happy'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('SillyMood.Hungry'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan5,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'SillyMood.Happy',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'SillyMood.Hungry',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan6,
    },
  ],
  selectionSets: [
    readValue(0 as ValueIndex),
  ],
});
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('wants'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'wants' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('first'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('second'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'first' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'second' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
export default (globals: {
  readonly voice: Voice;
}) =>
  execute(getRecordPlan0(), [], globals, null) as ItemCleanupPair<
    Root__SillyPage__output_type
  >;
