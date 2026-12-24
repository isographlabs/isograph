import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  disposableOpaque,
  loadable,
  opaque,
  readFields,
  returnData,
  wholeRecord,
} from '@isograph/runtime';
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
      field: opaque(President__isFavorite__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: President__name__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: President__portraitCredit__resolver,
      args: [],
      data: null,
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
          valueIndex: 2,
        },
        {
          alias: 'url' as SelectionName,
          valueIndex: 3,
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
          valueIndex: 1,
        },
        {
          alias: 'portrait' as SelectionName,
          valueIndex: 4,
        },
      ],
      nested: wholeRecord,
    },
    {
      field: disposableOpaque(President__facts__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: loadable(President__record_plan__630c58d73be1b2cf),
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Portrait' as SelectionName,
        valueIndex: 5,
      },
      {
        alias: 'name' as SelectionName,
        valueIndex: 1,
      },
    ]),
    readFields([
      {
        alias: 'facts' as SelectionName,
        valueIndex: 6,
      },
      {
        alias: 'loadFacts' as SelectionName,
        valueIndex: 7,
      },
    ]),
  ],
});
