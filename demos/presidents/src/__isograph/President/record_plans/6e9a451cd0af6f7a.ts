import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import {
  facts as President__facts__resolver,
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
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
      name: 'President.isFavorite',
      field: President__isFavorite__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructField',
      name: 'President.name',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      name: 'President.portraitCredit',
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'ConstructField',
      name: 'President.portraitUrl',
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    {
      kind: 'SelectionSet',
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
      name: 'President.Portrait',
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
      kind: 'ConstructDisposableOpaqueField',
      name: 'President.facts',
      field: President__facts__resolver,
      args: [],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 6,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 2,
      },
    ]),
    readFields([
      {
        alias: 'facts' as SelectionName,
        valueIndex: 7,
      },
      {
        alias: 'loadFacts' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
