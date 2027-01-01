import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ArgumentName,
  NestedPlan,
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
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait.tsx';
import { TimelineRow as Term__TimelineRow__resolver } from '../../../application/components/TimelineRow.tsx';
import { TimelinePage as Root__TimelinePage__resolver } from '../../../application/pages/TimelinePage.tsx';
import {
  fetchPresidentWithId as PresidentId__fetch__resolver,
  fetchPresident as PresidentRef__fetch__resolver,
  facts as President__facts__resolver,
  isFavorite as President__isFavorite__resolver,
  presidentsConnection as Root__presidentsConnection__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../../data-layer/fields.ts';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import { log } from '../../plugins/test/functions/log_6a13bf395934c728';
import type { ResponseCache } from '../../types';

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
      field: constructOnCellValueDisposable(
        Root__presidentsConnection__resolver,
      ),
      selfKey: null,
      args: [
        {
          name: 'first' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
        {
          name: 'after' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Option.None',
                },
              },
              {
                name: 'value' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: null,
                },
              },
            ],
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
      kind: 'Loadable',
      plan: getRecordPlan2,
      capturedVariables: [
        0 as VariableIndex,
      ],
      capturedValues: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'presidentsConnection' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        typesInFront: [],
        selections: [
          {
            alias: 'firstPage' as SelectionName,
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
                    alias: 'presidentsConnection' as SelectionName,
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
          {
            alias: 'loadMoreTerms' as SelectionName,
            layers: null,
          },
        ],
      }, Root__TimelinePage__resolver),
      selfKey: null,
      args: [
        {
          name: 'pageSize' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
      ],
      data: [
        {
          alias: 'firstPage' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'loadMoreTerms' as SelectionName,
          valueIndex: 2 as ValueIndex,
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
      nested: getRecordPlan3,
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
      field: constructOnCellValueDisposable(
        Root__presidentsConnection__resolver,
      ),
      selfKey: null,
      args: [
        {
          name: 'first' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
        {
          name: 'after' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 1 as VariableIndex,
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
      nested: getRecordPlan4,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'presidentsConnection' as SelectionName,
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
                ],
                selections: [
                  {
                    alias: 'presidentsConnection' as SelectionName,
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
let recordPlan3: NestedPlan | null = null;
const getRecordPlan3 = (): NestedPlan => (recordPlan3 ??= {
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
      nested: getRecordPlan5,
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
let recordPlan4: NestedPlan | null = null;
const getRecordPlan4 = (): NestedPlan => (recordPlan4 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Async.Pending'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan6,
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
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan8,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan9,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'pageInfo' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
  steps: [],
  selectionSets: [
    readFields([]),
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
      nested: getRecordPlan6,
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
      field: selectMember('node'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan11,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'node' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan9: NestedPlan | null = null;
const getRecordPlan9 = (): NestedPlan => (recordPlan9 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('endCursor'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('hasNextPage'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'endCursor' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'hasNextPage' as SelectionName,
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
      field: selectListMember('edges'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan12,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan9,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'pageInfo' as SelectionName,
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
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'start' as SelectionName,
          valueIndex: 5 as ValueIndex,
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
          valueIndex: 6 as ValueIndex,
        },
      ],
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
            alias: 'Card' as SelectionName,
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
                        payload: {
                          kind: 'Object',
                          selections: [
                            {
                              alias: 'facts' as SelectionName,
                              layers: {
                                kind: 'Block',
                                block: {
                                  typesInFront: [
                                    'Async.Ready',
                                    'Result.Ok',
                                  ],
                                  selections: [
                                    {
                                      alias: 'facts' as SelectionName,
                                      layers: {
                                        kind: 'Removed',
                                        block: 1,
                                        index: 0,
                                        payload: {
                                          kind: 'Removed',
                                          block: 0,
                                          index: 0,
                                          payload: {
                                            kind: 'Removed',
                                            block: 0,
                                            index: 1,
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
                      },
                    },
                  },
                },
              ],
            },
          },
        ],
      }, Term__TimelineRow__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'TimelineRow' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
      {
        alias: 'id' as SelectionName,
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
      field: selectMember('node'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan14,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'node' as SelectionName,
        valueIndex: 0 as ValueIndex,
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
      nested: getRecordPlan15,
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
      nested: getRecordPlan16,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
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
      nested: getRecordPlan17,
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
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'start' as SelectionName,
          valueIndex: 5 as ValueIndex,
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
          valueIndex: 6 as ValueIndex,
        },
      ],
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
            alias: 'Card' as SelectionName,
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
                        payload: {
                          kind: 'Object',
                          selections: [
                            {
                              alias: 'facts' as SelectionName,
                              layers: {
                                kind: 'Block',
                                block: {
                                  typesInFront: [
                                    'Async.Ready',
                                    'Result.Ok',
                                  ],
                                  selections: [
                                    {
                                      alias: 'facts' as SelectionName,
                                      layers: {
                                        kind: 'Removed',
                                        block: 1,
                                        index: 0,
                                        payload: {
                                          kind: 'Removed',
                                          block: 0,
                                          index: 0,
                                          payload: {
                                            kind: 'Removed',
                                            block: 0,
                                            index: 1,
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
                      },
                    },
                  },
                },
              ],
            },
          },
        ],
      }, Term__TimelineRow__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'TimelineRow' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
      {
        alias: 'id' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan15: NestedPlan | null = null;
const getRecordPlan15 = (): NestedPlan => (recordPlan15 ??= {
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
let recordPlan16: NestedPlan | null = null;
const getRecordPlan16 = (): NestedPlan => (recordPlan16 ??= {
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
      nested: getRecordPlan18,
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
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 1 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan17: NestedPlan | null = null;
const getRecordPlan17 = (): NestedPlan => (recordPlan17 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan15,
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
      nested: getRecordPlan19,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan18: NestedPlan | null = null;
const getRecordPlan18 = (): NestedPlan => (recordPlan18 ??= {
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
      nested: getRecordPlan20,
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
    readMatch([
      {
        kind: 'Result.Err',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Result.Ok',
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan19: NestedPlan | null = null;
const getRecordPlan19 = (): NestedPlan => (recordPlan19 ??= {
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
      nested: getRecordPlan18,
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
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 1 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan20: NestedPlan | null = null;
const getRecordPlan20 = (): NestedPlan => (recordPlan20 ??= {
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
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(President__facts__resolver),
      selfKey: 'id',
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
      nested: getRecordPlan21,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'facts' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
      ],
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
        valueIndex: 8 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan21: NestedPlan | null = null;
const getRecordPlan21 = (): NestedPlan => (recordPlan21 ??= {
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
      nested: getRecordPlan22,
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
let recordPlan22: NestedPlan | null = null;
const getRecordPlan22 = (): NestedPlan => (recordPlan22 ??= {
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
      nested: getRecordPlan23,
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
let recordPlan23: NestedPlan | null = null;
const getRecordPlan23 = (): NestedPlan => (recordPlan23 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('birthplace'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('funFact'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'birthplace' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'funFact' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [pageSize: number]) =>
  execute(getRecordPlan0(), parameters, globals, null) as ItemCleanupPair<
    Root__TimelinePage__output_type
  >;
