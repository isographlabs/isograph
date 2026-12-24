import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  disposableOpaque,
  readFields,
  returnData,
  wholeRecord,
} from '@isograph/runtime';
import {
  birthplace as President__birthplace__resolver,
  funFact as President__funFact__resolver,
} from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      field: disposableOpaque(President__birthplace__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: disposableOpaque(President__funFact__resolver),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      field: returnData,
      args: [],
      data: [
        {
          alias: 'birthplace' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'funFact' as SelectionName,
          valueIndex: 1,
        },
      ],
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
