import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { Nameplate as President__Nameplate__resolver } from '../../../application/components/Nameplate';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { Stepper as President__Stepper__resolver } from '../../../application/components/Stepper';
import { TabTitle as President__TabTitle__resolver } from '../../../application/components/TabTitle';
import {
  name as President__name__resolver,
  number as President__number__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  predecessor as President__predecessor__resolver,
  successor as President__successor__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
} from '../../../data-layer/fields';
import Name__record_plan__38e06ebe44aad386 from '../../Name/record_plans/38e06ebe44aad386';
import President__record_plan__309d5181a9416efa from './309d5181a9416efa';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: Name__record_plan__38e06ebe44aad386,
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
      field: President__portraitCredit__resolver,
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
      field: President__Nameplate__resolver,
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 3,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 4,
        },
      ],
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
          valueIndex: 3,
        },
        {
          alias: 'portraitUrl' as SelectionName,
          valueIndex: 6,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: President__successor__resolver,
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 2,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__309d5181a9416efa,
    },
    {
      kind: 'ConstructDisposableField',
      field: President__predecessor__resolver,
      args: [],
      data: [
        {
          alias: 'number' as SelectionName,
          valueIndex: 2,
        },
      ],
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__309d5181a9416efa,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Stepper__resolver,
      args: [],
      data: [
        {
          alias: 'next' as SelectionName,
          valueIndex: 9,
        },
        {
          alias: 'previous' as SelectionName,
          valueIndex: 11,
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
        alias: 'Nameplate' as SelectionName,
        valueIndex: 5,
      },
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 7,
      },
      {
        alias: 'Stepper' as SelectionName,
        valueIndex: 12,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 13,
      },
      {
        alias: 'number' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'predecessor' as SelectionName,
        valueIndex: 10,
      },
      {
        alias: 'successor' as SelectionName,
        valueIndex: 8,
      },
    ],
  ],
});
