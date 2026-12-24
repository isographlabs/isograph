import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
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
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import Option__record_plan__b7c2de57e5b1c5fb from '../../Option/record_plans/b7c2de57e5b1c5fb';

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
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 3,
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
          valueIndex: 0,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 4,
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
          valueIndex: 5,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 6,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 7,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: President__predecessor__resolver,
      args: [],
      data: null,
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
          valueIndex: 8,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 9,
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
    readFields([
      {
        alias: 'Lineage' as SelectionName,
        valueIndex: 10,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 11,
      },
    ]),
  ],
});
