import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { Card as President__Card__resolver } from '../../../application/components/Card';
import { Lineage as President__Lineage__resolver } from '../../../application/components/Lineage';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { TabTitle as President__TabTitle__resolver } from '../../../application/components/TabTitle';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  predecessor as President__predecessor__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import President__record_plan__79a57c7f28070624 from './79a57c7f28070624';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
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
          alias: 'name' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'portraitUrl' as SelectionName,
          valueIndex: 2,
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
          valueIndex: 3,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 5,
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
          valueIndex: 4,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__79a57c7f28070624,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Lineage__resolver,
      args: [],
      data: [
        {
          alias: 'Card' as SelectionName,
          valueIndex: 6,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 7,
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
          valueIndex: 0,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'Lineage' as SelectionName,
        valueIndex: 8,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 9,
      },
    ],
  ],
});
