import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  disposableOpaque,
  loadable,
  opaque,
  readFields,
  returnData,
  wholeRecord,
} from '@isograph/runtime';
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
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
  zoom as President__zoom__resolver,
} from '../../../data-layer/fields';
import Name__record_plan__78c500c0227a6713 from '../../Name/record_plans/78c500c0227a6713';
import President__record_plan__ea0584c2dd65aed3 from './ea0584c2dd65aed3';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      field: opaque(President__isFavorite__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: opaque(President__NameplateControls__resolver),
      args: [],
      data: [
        {
          alias: 'isFavorite' as SelectionName,
          valueIndex: 0,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: President__name__resolver,
      args: [],
      data: null,
      nested: Name__record_plan__78c500c0227a6713,
    },
    {
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: loadable(President__record_plan__ea0584c2dd65aed3),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: opaque(President__RevealFunFact__resolver),
      args: [],
      data: [
        {
          alias: 'loadFacts' as SelectionName,
          valueIndex: 5,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: disposableOpaque(President__TabTitle__resolver),
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 2,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: President__portraitUrl__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: returnData,
      args: [],
      data: [
        {
          alias: 'credit' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 8,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: opaque(President__Portrait__resolver),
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
          alias: 'portrait' as SelectionName,
          valueIndex: 9,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: opaque(President__zoom__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: opaque(President__ZoomControls__resolver),
      args: [],
      data: [
        {
          alias: 'zoom' as SelectionName,
          valueIndex: 11,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: opaque(President__ZoomablePortrait__resolver),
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
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'NameplateControls' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 3,
      },
      {
        alias: 'portraitCredit' as SelectionName,
        valueIndex: 4,
      },
    ]),
    readFields([
      {
        alias: 'RevealFunFact' as SelectionName,
        valueIndex: 6,
      },
      {
        alias: 'TabTitle' as SelectionName,
        valueIndex: 7,
      },
      {
        alias: 'ZoomablePortrait' as SelectionName,
        valueIndex: 13,
      },
    ]),
  ],
});
