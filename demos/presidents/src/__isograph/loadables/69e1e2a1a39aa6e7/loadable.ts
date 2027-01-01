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
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../../application/pages/MountRushmorePage.tsx';
import {
  fetchPresidentWithId as PresidentId__fetch__resolver,
  fetchPresident as PresidentRef__fetch__resolver,
  isFavorite as President__isFavorite__resolver,
  term as Root__term__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../../data-layer/fields.ts';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import type { ResponseCache } from '../../types';

let recordPlan0: NestedPlan | null = null;
const getRecordPlan0 = (): NestedPlan => (recordPlan0 ??= {
  steps: [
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
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 0 as ValueIndex,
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
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        kind: 'Unwrapped',
        unwraps: [
          'Cell',
        ],
        payload: {
          kind: 'Object',
          selections: [
            {
              alias: 'jefferson' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'term' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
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
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'term' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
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
              alias: 'roosevelt' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'term' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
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
              alias: 'washington' as SelectionName,
              layers: {
                kind: 'Unwrapped',
                unwraps: [
                  'Result.Ok',
                  'Async.Ready',
                  'Option.Some',
                ],
                payload: {
                  kind: 'Object',
                  selections: [
                    {
                      alias: 'term' as SelectionName,
                      layers: {
                        kind: 'Removed',
                        unwrapped: 1,
                        index: 0,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
                          payload: {
                            kind: 'Removed',
                            unwrapped: 0,
                            index: 0,
                            payload: {
                              kind: 'Removed',
                              unwrapped: 0,
                              index: 2,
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
        },
      }, Root__MountRushmorePage__resolver),
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'jefferson' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'lincoln' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'roosevelt' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
        {
          alias: 'washington' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 8 as ValueIndex,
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
      nested: getRecordPlan4,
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
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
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
      nested: getRecordPlan5,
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
        kind: 'Unwrapped',
        unwraps: [
          'Cell',
          'Result.Ok',
          'Async.Ready',
        ],
        payload: {
          kind: 'Object',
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
                      unwrapped: 0,
                      index: 0,
                      payload: {
                        kind: 'Removed',
                        unwrapped: 0,
                        index: 2,
                        payload: {
                          kind: 'Removed',
                          unwrapped: 0,
                          index: 1,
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
        },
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
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan6,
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
      nested: getRecordPlan7,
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
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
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
}) =>
  execute(getRecordPlan0(), [], globals, null) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
