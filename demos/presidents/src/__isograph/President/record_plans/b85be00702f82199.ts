import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { Nameplate as President__Nameplate__resolver } from '../../../application/components/Nameplate';
import { NameplateControls as President__NameplateControls__resolver } from '../../../application/components/NameplateControls';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { RevealFunFact as President__RevealFunFact__resolver } from '../../../application/components/RevealFunFact';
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
  termEnd as President__termEnd__resolver,
  yearsInOffice as President__yearsInOffice__resolver,
  zoom as President__zoom__resolver,
} from '../../../data-layer/fields';
import Name__record_plan__11a01b0949fd2786 from '../../Name/record_plans/11a01b0949fd2786';
import TermEnd__record_plan__49b4339715547ba2 from '../../TermEnd/record_plans/49b4339715547ba2';
import President__record_plan__ea0584c2dd65aed3 from './ea0584c2dd65aed3';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'Loadable',
      plan: President__record_plan__ea0584c2dd65aed3,
      captured: [],
    },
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
          valueIndex: 1,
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
      field: President__termEnd__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: TermEnd__record_plan__49b4339715547ba2,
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
          alias: 'NameplateControls' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'name' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'number' as SelectionName,
          valueIndex: 5,
        },
        {
          alias: 'portraitCredit' as SelectionName,
          valueIndex: 6,
        },
        {
          alias: 'termEnd' as SelectionName,
          valueIndex: 7,
        },
        {
          alias: 'yearsInOffice' as SelectionName,
          valueIndex: 8,
        },
      ],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__RevealFunFact__resolver,
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 0,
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
          valueIndex: 3,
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
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 6,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 12,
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
          valueIndex: 3,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 13,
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
          valueIndex: 15,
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
          valueIndex: 14,
        },
        {
          alias: 'ZoomControls' as SelectionName,
          valueIndex: 16,
        },
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 15,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Nameplate' as SelectionName,
        valueIndex: 9,
      },
      {
        alias: 'RevealFunFact' as SelectionName,
        valueIndex: 10,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 11,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 17,
      },
    ]),
  ],
});
