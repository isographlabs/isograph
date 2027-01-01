import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import {
  constructOnCellValue,
  constructOnCellValueDisposable,
  execute,
  readFields,
  readMatch,
  removeLayers,
  returnData,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../../application/components/Card.tsx';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait.tsx';
import {
  MountRushmorePage as Root__MountRushmorePage__resolver,
  greeting as SillyPet__greeting__resolver,
} from '../../../application/pages/MountRushmorePage.tsx';
import {
  fetchPresidentWithId as PresidentId__fetch__resolver,
  fetchPresident as PresidentRef__fetch__resolver,
  isFavorite as President__isFavorite__resolver,
  term as Root__term__resolver,
  mood as SillyPet__mood__resolver,
  uppercase as String__uppercase__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../../data-layer/fields.ts';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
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
} from '../../plugins/test/functions/silly_1fe143b57979d854';
import type { ResponseCache, Voice } from '../../types';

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
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(Root__term__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 3,
          },
        },
        {
          name: 'cache' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'cache',
          },
        },
      ],
      data: null,
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(Root__term__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 16,
          },
        },
        {
          name: 'cache' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'cache',
          },
        },
      ],
      data: null,
      nested: getRecordPlan2,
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
            value: 'Mount Rushmore',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(Root__term__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 26,
          },
        },
        {
          name: 'cache' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'cache',
          },
        },
      ],
      data: null,
      nested: getRecordPlan3,
    },
    {
      kind: 'ConstructField',
      field: Root__silly__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan4,
    },
    {
      kind: 'ConstructField',
      field: Root__sillyPet__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan5,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(Root__term__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 1,
          },
        },
        {
          name: 'cache' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'cache',
          },
        },
      ],
      data: null,
      nested: getRecordPlan6,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        typesInFront: [],
        selections: [
          {
            alias: 'jefferson' as SelectionName,
            layers: {
              kind: 'Block',
              block: {
                typesInFront: [
                  'Cell',
                  'Async.Ready',
                  'Result.Ok',
                  'Option.Some',
                ],
                selections: [
                  {
                    alias: 'term' as SelectionName,
                    layers: {
                      kind: 'Removed',
                      block: 0,
                      index: 0,
                      payload: {
                        kind: 'Removed',
                        block: 0,
                        index: 1,
                        payload: {
                          kind: 'Removed',
                          block: 0,
                          index: 2,
                          payload: {
                            kind: 'Removed',
                            block: 0,
                            index: 3,
                            payload: null,
                          },
                        },
                      },
                    },
                  },
                ],
              },
            },
          },
          {
            alias: 'lincoln' as SelectionName,
            layers: {
              kind: 'Block',
              block: {
                typesInFront: [
                  'Cell',
                  'Async.Ready',
                  'Result.Ok',
                  'Option.Some',
                ],
                selections: [
                  {
                    alias: 'term' as SelectionName,
                    layers: {
                      kind: 'Removed',
                      block: 0,
                      index: 0,
                      payload: {
                        kind: 'Removed',
                        block: 0,
                        index: 1,
                        payload: {
                          kind: 'Removed',
                          block: 0,
                          index: 2,
                          payload: {
                            kind: 'Removed',
                            block: 0,
                            index: 3,
                            payload: null,
                          },
                        },
                      },
                    },
                  },
                ],
              },
            },
          },
          {
            alias: 'log' as SelectionName,
            layers: null,
          },
          {
            alias: 'roosevelt' as SelectionName,
            layers: {
              kind: 'Block',
              block: {
                typesInFront: [
                  'Cell',
                  'Async.Ready',
                  'Result.Ok',
                  'Option.Some',
                ],
                selections: [
                  {
                    alias: 'term' as SelectionName,
                    layers: {
                      kind: 'Removed',
                      block: 0,
                      index: 0,
                      payload: {
                        kind: 'Removed',
                        block: 0,
                        index: 1,
                        payload: {
                          kind: 'Removed',
                          block: 0,
                          index: 2,
                          payload: {
                            kind: 'Removed',
                            block: 0,
                            index: 3,
                            payload: null,
                          },
                        },
                      },
                    },
                  },
                ],
              },
            },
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
                  alias: 'hunger' as SelectionName,
                  layers: {
                    kind: 'Block',
                    block: {
                      typesInFront: [
                        'SillyMood.Hungry',
                      ],
                      selections: [
                        {
                          alias: 'mood' as SelectionName,
                          layers: {
                            kind: 'Removed',
                            block: 0,
                            index: 0,
                            payload: null,
                          },
                        },
                      ],
                    },
                  },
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
                  layers: null,
                },
              ],
            },
          },
          {
            alias: 'washington' as SelectionName,
            layers: {
              kind: 'Block',
              block: {
                typesInFront: [
                  'Cell',
                  'Async.Ready',
                  'Result.Ok',
                  'Option.Some',
                ],
                selections: [
                  {
                    alias: 'term' as SelectionName,
                    layers: {
                      kind: 'Removed',
                      block: 0,
                      index: 0,
                      payload: {
                        kind: 'Removed',
                        block: 0,
                        index: 1,
                        payload: {
                          kind: 'Removed',
                          block: 0,
                          index: 2,
                          payload: {
                            kind: 'Removed',
                            block: 0,
                            index: 3,
                            payload: null,
                          },
                        },
                      },
                    },
                  },
                ],
              },
            },
          },
        ],
      }, Root__MountRushmorePage__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'jefferson' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
        {
          alias: 'lincoln' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
        {
          alias: 'log' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'roosevelt' as SelectionName,
          valueIndex: 10 as ValueIndex,
        },
        {
          alias: 'silly' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'sillyPet' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
        {
          alias: 'washington' as SelectionName,
          valueIndex: 11 as ValueIndex,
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
        valueIndex: 12 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan1: NestedPlan | null = null;
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Ready'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan7,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan2: NestedPlan | null = null;
const getRecordPlan2 = (): NestedPlan => (recordPlan2 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Ready'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan7,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Ready'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan7,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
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
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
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
      kind: 'ConstructField',
      field: SillyPet__mood__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan8,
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
      nested: getRecordPlan9,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'mood' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'birthday' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'bring' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'greeting' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
      {
        alias: 'hunger' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'shout' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
      {
        alias: 'toys' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Ready'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan7,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Result.Err'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Result.Ok'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan10,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Result.Err',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Result.Ok',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan8: NestedPlan | null = null;
const getRecordPlan8 = (): NestedPlan => (recordPlan8 ??= {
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
      nested: getRecordPlan11,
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
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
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
let recordPlan10: NestedPlan | null = null;
const getRecordPlan10 = (): NestedPlan => (recordPlan10 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.None'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan12,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Option.None',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Option.Some',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan11: NestedPlan | null = null;
const getRecordPlan11 = (): NestedPlan => (recordPlan11 ??= {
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
let recordPlan12: NestedPlan | null = null;
const getRecordPlan12 = (): NestedPlan => (recordPlan12 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: every_type__luckyNumber__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan13,
    },
    {
      kind: 'ConstructField',
      field: selectMember('end'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('start'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'end' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'start' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
      nested: wholeRecord,
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        typesInFront: [
          'Cell',
          'Async.Ready',
          'Result.Ok',
        ],
        selections: [
          {
            alias: 'id' as SelectionName,
            layers: null,
          },
          {
            alias: 'luckyNumber' as SelectionName,
            layers: null,
          },
          {
            alias: 'president' as SelectionName,
            layers: {
              kind: 'Object',
              selections: [
                {
                  alias: 'fetch' as SelectionName,
                  layers: {
                    kind: 'Removed',
                    block: 0,
                    index: 0,
                    payload: {
                      kind: 'Removed',
                      block: 0,
                      index: 1,
                      payload: {
                        kind: 'Removed',
                        block: 0,
                        index: 2,
                        payload: null,
                      },
                    },
                  },
                },
              ],
            },
          },
          {
            alias: 'yearsInOffice' as SelectionName,
            layers: null,
          },
        ],
      }, Term__Card__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'luckyNumber' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Card' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan13: NestedPlan | null = null;
const getRecordPlan13 = (): NestedPlan => (recordPlan13 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan14,
    },
    {
      kind: 'ConstructField',
      field: constructOnCellValue(PresidentRef__fetch__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
      nested: getRecordPlan15,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(PresidentId__fetch__resolver),
      selfKey: null,
      args: [
        {
          name: 'cache' as ArgumentName,
          value: {
            kind: 'Global',
            name: 'cache',
          },
        },
      ],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan15: NestedPlan | null = null;
const getRecordPlan15 = (): NestedPlan => (recordPlan15 ??= {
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
            value: 'PresidentRef.fetch',
          },
        },
      ],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Ready'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan16,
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
            value: 'the last step of PresidentRef.fetch',
          },
        },
      ],
      data: null,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 1 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan16: NestedPlan | null = null;
const getRecordPlan16 = (): NestedPlan => (recordPlan16 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Result.Err'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('Result.Ok'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan17,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'Result.Err',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Result.Ok',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan17: NestedPlan | null = null;
const getRecordPlan17 = (): NestedPlan => (recordPlan17 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue(President__isFavorite__resolver),
      selfKey: 'id',
      args: [],
      data: null,
      nested: wholeRecord,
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
      selfKey: 'id',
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
  ],
});
export default (globals: {
  readonly cache: ResponseCache;
  readonly voice: Voice;
}) =>
  execute(getRecordPlan0(), [], globals, null) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
