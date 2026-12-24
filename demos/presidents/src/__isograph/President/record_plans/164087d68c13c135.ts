import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { Card as President__Card__resolver } from '../../../application/components/Card';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { TimelineRow as President__TimelineRow__resolver } from '../../../application/components/TimelineRow';
import {
  facts as President__facts__resolver,
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  number as President__number__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import President__record_plan__630c58d73be1b2cf from './630c58d73be1b2cf';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'Loadable',
      plan: President__record_plan__630c58d73be1b2cf,
      captured: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__isFavorite__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 3,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 4,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Portrait__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 5,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: President__number__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      field: President__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Card__resolver,
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 6,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 7,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 8,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__facts__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__TimelineRow__resolver,
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 9,
        },
        {
          alias: 'facts' as SelectionName,
          valueIndex: 10,
        },
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'TimelineRow' as SelectionName,
        valueIndex: 11,
      },
      {
        alias: 'number' as SelectionName,
        valueIndex: 7,
      },
    ]),
  ],
});
