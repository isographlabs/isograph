import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import {
  constructOnCellValue,
  constructOnCellValueDisposable,
  execute,
  readFields,
  readMatch,
  readWithoutLayers,
  removeLayers,
  returnData,
  selectListMember,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import { Card as Term__Card__resolver } from '../../../application/components/Card.tsx';
import { FavoriteCard as TermRef__FavoriteCard__resolver } from '../../../application/components/FavoriteCard.tsx';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait.tsx';
import {
  fetchPresidentWithId as PresidentId__fetch__resolver,
  fetchPresident as PresidentRef__fetch__resolver,
  isFavorite as President__isFavorite__resolver,
  presidents as Root__presidents__resolver,
  fetchTermWithId as TermId__fetch__resolver,
  fetchTerm as TermRef__fetch__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../../data-layer/fields.ts';
import type { TermRef__FavoriteCard__output_type } from '../../entities/TermRef/fields/FavoriteCard/output_type';
import { log } from '../../plugins/test/functions/log_6a13bf395934c728';
import type { Async, PresidentId, ResponseCache, Result } from '../../types';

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
      field: constructOnCellValueDisposable(Root__presidents__resolver),
      selfKey: null,
      args: [
        {
          name: 'ids' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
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
    readWithoutLayers(
      {
        typesInFront: [],
        selections: [
          {
            alias: 'value' as SelectionName,
            layers: {
              kind: 'Block',
              block: {
                typesInFront: [
                  'Cell',
                  'Async.Ready',
                  'Result.Ok',
                ],
                selections: [
                  {
                    alias: 'presidents' as SelectionName,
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
          },
        ],
      },
      readFields([
        {
          alias: 'value' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ]),
    ),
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
      nested: getRecordPlan2,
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
      nested: getRecordPlan3,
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
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('presidents'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan4,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'presidents' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('terms'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan5,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'terms' as SelectionName,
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
      field: selectVariant('TermRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan6,
    },
    {
      kind: 'ConstructField',
      field: constructOnCellValue(TermRef__fetch__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'Id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
      nested: getRecordPlan7,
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
      }, TermRef__FavoriteCard__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'fetch' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'FavoriteCard' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(TermId__fetch__resolver),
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
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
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
      nested: getRecordPlan8,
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
let recordPlan8: NestedPlan | null = null;
const getRecordPlan8 = (): NestedPlan => (recordPlan8 ??= {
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
      nested: getRecordPlan9,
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
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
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
      nested: getRecordPlan10,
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
let recordPlan10: NestedPlan | null = null;
const getRecordPlan10 = (): NestedPlan => (recordPlan10 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan11,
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
      nested: getRecordPlan12,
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
let recordPlan11: NestedPlan | null = null;
const getRecordPlan11 = (): NestedPlan => (recordPlan11 ??= {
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
let recordPlan12: NestedPlan | null = null;
const getRecordPlan12 = (): NestedPlan => (recordPlan12 ??= {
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
      nested: getRecordPlan13,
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
let recordPlan13: NestedPlan | null = null;
const getRecordPlan13 = (): NestedPlan => (recordPlan13 ??= {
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
      nested: getRecordPlan14,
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
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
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
}, ...parameters: readonly [ids: ReadonlyArray<PresidentId>]) =>
  execute(getRecordPlan0(), parameters, globals, null) as ItemCleanupPair<
    ReadonlyCell<
      Async<
        Result<{
          /** The endpoint returns everyone, and only the presidents with these IDs stay. */
          readonly presidents: {
            /** Cleveland appears once, although he served two terms. */
            readonly presidents: ReadonlyArray<{
              /** Cleveland has two, 22 and 24. Everyone else in the collection has one. */
              readonly terms: ReadonlyArray<{
                /** The card appears as soon as its term is there. */
                readonly FavoriteCard: TermRef__FavoriteCard__output_type;
              }>;
            }>;
          };
        }>
      >
    >
  >;
