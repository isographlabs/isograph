import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__0de231cbb51ed57f from './0de231cbb51ed57f';
import record_plan__c53f348436b4982f from './c53f348436b4982f';
import record_plan__ff7900bcdf7ba075 from './ff7900bcdf7ba075';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Completed'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__0de231cbb51ed57f,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.DiedInOffice'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__c53f348436b4982f,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__ff7900bcdf7ba075,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'TermEnd.Completed',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'TermEnd.DiedInOffice',
        valueIndex: 1 as ValueIndex,
      },
      {
        kind: 'TermEnd.Resigned',
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
