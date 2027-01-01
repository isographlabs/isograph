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
  readRecord,
  readWithoutLayers,
  removeLayers,
  returnData,
  selectMember,
  selectVariant,
  wholeRecord,
} from '@isograph/runtime';
import {
  BiographySection as President__BiographySection__resolver,
  Biography as President__Biography__resolver,
} from '../../../application/components/BiographySection.tsx';
import { Card as Term__Card__resolver } from '../../../application/components/Card.tsx';
import { Nameplate as Term__Nameplate__resolver } from '../../../application/components/Nameplate.tsx';
import { NameplateControls as President__NameplateControls__resolver } from '../../../application/components/NameplateControls.tsx';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait.tsx';
import { RevealFunFact as President__RevealFunFact__resolver } from '../../../application/components/RevealFunFact.tsx';
import { Stepper as Root__Stepper__resolver } from '../../../application/components/Stepper.tsx';
import {
  ZoomControls as President__ZoomControls__resolver,
  ZoomablePortrait as President__ZoomablePortrait__resolver,
} from '../../../application/components/ZoomablePortrait.tsx';
import { GalleryPage as Root__GalleryPage__resolver } from '../../../application/pages/GalleryPage.tsx';
import { tabTitle as President__tabTitle__resolver } from '../../../application/tabTitle.ts';
import {
  asString as Name__asString__resolver,
  fetchPresidentWithId as PresidentId__fetch__resolver,
  fetchPresident as PresidentRef__fetch__resolver,
  birthplace as President__birthplace__resolver,
  funFact as President__funFact__resolver,
  isFavorite as President__isFavorite__resolver,
  toggleFavorite as President__toggleFavorite__resolver,
  zoom as President__zoom__resolver,
  neighbor as Root__neighbor__resolver,
  term as Root__term__resolver,
  uppercase as String__uppercase__resolver,
  yearsInOffice as Term__yearsInOffice__resolver,
  luckyNumber as every_type__luckyNumber__resolver,
} from '../../../data-layer/fields.ts';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import { log } from '../../plugins/test/functions/log_6a13bf395934c728';
import type { ResponseCache, TermId } from '../../types';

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
      field: constructOnCellValueDisposable(Root__neighbor__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
        {
          name: 'side' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Neighbor.Successor',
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
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(Root__neighbor__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
        {
          name: 'side' as ArgumentName,
          value: {
            kind: 'Object',
            value: [
              {
                name: 'kind' as ArgumentName,
                value: {
                  kind: 'Literal',
                  value: 'Neighbor.Predecessor',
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
      nested: getRecordPlan2,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'neighbor' as SelectionName,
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
          alias: 'neighbor' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: removeLayers({
        typesInFront: [],
        selections: [
          {
            alias: 'next' as SelectionName,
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
                    alias: 'neighbor' as SelectionName,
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
            alias: 'previous' as SelectionName,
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
                    alias: 'neighbor' as SelectionName,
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
      }, Root__Stepper__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
      ],
      data: [
        {
          alias: 'next' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'previous' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(Root__term__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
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
      nested: getRecordPlan3,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 8 as ValueIndex,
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
          alias: 'neighbor' as SelectionName,
          valueIndex: 3 as ValueIndex,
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
          alias: 'neighbor' as SelectionName,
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
            alias: 'Stepper' as SelectionName,
            layers: null,
          },
          {
            alias: 'hero' as SelectionName,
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
                            payload: {
                              kind: 'Object',
                              selections: [
                                {
                                  alias: 'Nameplate' as SelectionName,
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
                              ],
                            },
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
            alias: 'predecessor' as SelectionName,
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
                    alias: 'neighbor' as SelectionName,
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
            alias: 'successor' as SelectionName,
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
                    alias: 'neighbor' as SelectionName,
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
      }, Root__GalleryPage__resolver),
      selfKey: null,
      args: [
        {
          name: 'termId' as ArgumentName,
          value: {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        },
      ],
      data: [
        {
          alias: 'Stepper' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
        {
          alias: 'hero' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 10 as ValueIndex,
        },
        {
          alias: 'successor' as SelectionName,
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
      nested: getRecordPlan4,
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
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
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
      nested: getRecordPlan4,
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
    readMatch([
      {
        kind: 'Async.Pending',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Async.Ready',
        valueIndex: 2 as ValueIndex,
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
      nested: getRecordPlan5,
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
      nested: getRecordPlan6,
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
let recordPlan5: NestedPlan | null = null;
const getRecordPlan5 = (): NestedPlan => (recordPlan5 ??= {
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
      nested: getRecordPlan7,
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
let recordPlan6: NestedPlan | null = null;
const getRecordPlan6 = (): NestedPlan => (recordPlan6 ??= {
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
      nested: getRecordPlan8,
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
    readMatch([
      {
        kind: 'Option.None',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'Option.Some',
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan7: NestedPlan | null = null;
const getRecordPlan7 = (): NestedPlan => (recordPlan7 ??= {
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
      nested: getRecordPlan9,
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
let recordPlan8: NestedPlan | null = null;
const getRecordPlan8 = (): NestedPlan => (recordPlan8 ??= {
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
    readFields([
      {
        alias: 'id' as SelectionName,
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
      field: selectMember('id'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('president'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan11,
    },
    {
      kind: 'ConstructField',
      field: selectMember('termEnd'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan12,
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
            alias: 'termEnd' as SelectionName,
            layers: null,
          },
          {
            alias: 'yearsInOffice' as SelectionName,
            layers: null,
          },
        ],
      }, Term__Nameplate__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'id' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'president' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'termEnd' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
      {
        alias: 'president' as SelectionName,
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
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan13,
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
      nested: getRecordPlan14,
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
      kind: 'ConstructField',
      field: selectVariant('PresidentRef.Id'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan13,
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
    readFields([
      {
        alias: 'fetch' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan12: NestedPlan | null = null;
const getRecordPlan12 = (): NestedPlan => (recordPlan12 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Completed'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan16,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.DiedInOffice'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan17,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan18,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'TermEnd.Completed',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'TermEnd.DiedInOffice',
        valueIndex: 1 as ValueIndex,
      },
      {
        kind: 'TermEnd.Resigned',
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan13: NestedPlan | null = null;
const getRecordPlan13 = (): NestedPlan => (recordPlan13 ??= {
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
let recordPlan14: NestedPlan | null = null;
const getRecordPlan14 = (): NestedPlan => (recordPlan14 ??= {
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
      nested: getRecordPlan19,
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
      nested: getRecordPlan20,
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
let recordPlan16: NestedPlan | null = null;
const getRecordPlan16 = (): NestedPlan => (recordPlan16 ??= {
  steps: [],
  selectionSets: [
    readFields([]),
  ],
});
let recordPlan17: NestedPlan | null = null;
const getRecordPlan17 = (): NestedPlan => (recordPlan17 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('date'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('reason'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan21,
    },
    {
      kind: 'ConstructField',
      field: selectMember('successorName'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'date' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'reason' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'successorName' as SelectionName,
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
      field: selectMember('effectiveDate'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('letterUrl'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'effectiveDate' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'letterUrl' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan19: NestedPlan | null = null;
const getRecordPlan19 = (): NestedPlan => (recordPlan19 ??= {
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
      nested: getRecordPlan22,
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
let recordPlan20: NestedPlan | null = null;
const getRecordPlan20 = (): NestedPlan => (recordPlan20 ??= {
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
let recordPlan21: NestedPlan | null = null;
const getRecordPlan21 = (): NestedPlan => (recordPlan21 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan24,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan25,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'DeathReason.Assassination',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'DeathReason.Medical',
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
let recordPlan23: NestedPlan | null = null;
const getRecordPlan23 = (): NestedPlan => (recordPlan23 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: constructOnCellValue(President__Biography__resolver),
      selfKey: 'id',
      args: [],
      data: null,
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
            alias: 'Biography' as SelectionName,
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
      }, President__BiographySection__resolver),
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'Biography' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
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
      nested: getRecordPlan26,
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
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 6 as ValueIndex,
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
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__zoom__resolver,
      selfKey: 'id',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomControls__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomablePortrait__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 8 as ValueIndex,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 10 as ValueIndex,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 9 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__tabTitle__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__toggleFavorite__resolver,
      selfKey: 'id',
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__NameplateControls__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'toggleFavorite' as SelectionName,
          valueIndex: 13 as ValueIndex,
        },
      ],
    },
    {
      kind: 'Loadable',
      plan: getRecordPlan27,
      capturedVariables: [],
      capturedValues: [
        3 as ValueIndex,
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__RevealFunFact__resolver,
      selfKey: 'id',
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 15 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'BiographySection' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'RevealFunFact' as SelectionName,
        valueIndex: 16 as ValueIndex,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 11 as ValueIndex,
      },
      {
        alias: 'tabTitle' as SelectionName,
        valueIndex: 12 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'NameplateControls' as SelectionName,
        valueIndex: 14 as ValueIndex,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
      {
        alias: 'portraitCredit' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan24: NestedPlan | null = null;
const getRecordPlan24 = (): NestedPlan => (recordPlan24 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('assassin'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'assassin' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan25: NestedPlan | null = null;
const getRecordPlan25 = (): NestedPlan => (recordPlan25 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('reason'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'reason' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan26: NestedPlan | null = null;
const getRecordPlan26 = (): NestedPlan => (recordPlan26 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan28,
    },
  ],
  selectionSets: [
    readRecord,
    readFields([
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
let recordPlan27: NestedPlan | null = null;
const getRecordPlan27 = (): NestedPlan => (recordPlan27 ??= {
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
      field: constructOnCellValueDisposable(President__birthplace__resolver),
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
      nested: wholeRecord,
    },
    {
      kind: 'ConstructDisposableField',
      field: constructOnCellValueDisposable(President__funFact__resolver),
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
      nested: wholeRecord,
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
                    alias: 'birthplace' as SelectionName,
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
                  {
                    alias: 'funFact' as SelectionName,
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
                  {
                    alias: 'name' as SelectionName,
                    layers: null,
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
          valueIndex: 4 as ValueIndex,
        },
      ]),
    ),
  ],
});
let recordPlan28: NestedPlan | null = null;
const getRecordPlan28 = (): NestedPlan => (recordPlan28 ??= {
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
export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [termId: TermId]) =>
  execute(getRecordPlan0(), parameters, globals, null) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
