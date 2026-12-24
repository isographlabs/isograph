import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  disposableOpaque,
  opaque,
  readFields,
  returnData,
  wholeRecord,
} from '@isograph/runtime';
import { Portrait as President__Portrait__resolver } from '../../../application/components/Portrait';
import { TabTitle as President__TabTitle__resolver } from '../../../application/components/TabTitle';
import {
  isFavorite as President__isFavorite__resolver,
  name as President__name__resolver,
  portraitCredit as President__portraitCredit__resolver,
  portraitUrl as President__portraitUrl__resolver,
} from '../../../data-layer/fields';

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
      field: disposableOpaque(President__TabTitle__resolver),
      args: [],
      data: [
        {
          alias: 'name' as SelectionName,
          valueIndex: 1,
        },
      ],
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
        alias: 'TabTitle' as SelectionName,
        valueIndex: 6,
      },
    ]),
  ],
});
