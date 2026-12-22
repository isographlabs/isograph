import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { Card as President__Card__resolver } from '../../../application/components/Card';
import { Lineage as President__Lineage__resolver } from '../../../application/components/Lineage';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { TabTitle as President__TabTitle__resolver } from '../../../application/components/TabTitle';
import {
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  number as President__number__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  predecessor as President__predecessor__resolver,
  term as President__term__resolver,
} from '../../../data-layer/fields';
import Option__record_plan__b7c2de57e5b1c5fb from '../../Option/record_plans/b7c2de57e5b1c5fb';
import Term__record_plan__7cd764162940cc74 from '../../Term/record_plans/7cd764162940cc74';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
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
      field: President__Portrait__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'portraitUrl' as SelectionName,
          valueIndex: 3,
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
      field: President__term__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__7cd764162940cc74,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Card__resolver,
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 5,
        },
        {
          alias: 'term' as SelectionName,
          valueIndex: 6,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: President__predecessor__resolver,
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 5,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: Option__record_plan__b7c2de57e5b1c5fb,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Lineage__resolver,
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 7,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 8,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__TabTitle__resolver,
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'Lineage' as SelectionName,
        valueIndex: 9,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 10,
      },
    ],
  ],
});
