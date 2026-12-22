import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { Nameplate as President__Nameplate__resolver } from '../../../application/components/Nameplate';
import { NameplateControls as President__NameplateControls__resolver } from '../../../application/components/NameplateControls';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { TabTitle as President__TabTitle__resolver } from '../../../application/components/TabTitle';
import {
  ZoomControls as President__ZoomControls__resolver,
  ZoomablePortrait as President__ZoomablePortrait__resolver,
} from '../../../application/components/ZoomablePortrait';
import {
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  number as President__number__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  term as President__term__resolver,
  zoom as President__zoom__resolver,
} from '../../../data-layer/fields';
import Name__record_plan__11a01b0949fd2786 from '../../Name/record_plans/11a01b0949fd2786';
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
      kind: 'ConstructOpaqueField',
      field: President__NameplateControls__resolver,
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: Name__record_plan__11a01b0949fd2786,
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
      field: President__term__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__7cd764162940cc74,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__Nameplate__resolver,
      args: [],
      data: [
        {
          alias: 'NameplateControls' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 3,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 5,
        },
        {
          alias: 'term' as SelectionName,
          valueIndex: 6,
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
          valueIndex: 2,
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
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 5,
        },
        {
          alias: 'portraitUrl' as SelectionName,
          valueIndex: 9,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__zoom__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomControls__resolver,
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__ZoomablePortrait__resolver,
      args: [],
      data: [
        {
          alias: 'Portrait' as SelectionName,
          valueIndex: 10,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 12,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 7,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 8,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 13,
      },
    ],
  ],
});
