import type { NestedPlan } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import $any__record_plan__bd6864dd82029162 from '../../$any/record_plans/bd6864dd82029162';
import Assassination__record_plan__8a20ecf688a5da68 from '../../Assassination/record_plans/8a20ecf688a5da68';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Assassination__record_plan__8a20ecf688a5da68,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.CerebralHemorrhage'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: $any__record_plan__bd6864dd82029162,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Gastroenteritis'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: $any__record_plan__bd6864dd82029162,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.HeartAttack'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: $any__record_plan__bd6864dd82029162,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.ReportedPneumonia'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: $any__record_plan__bd6864dd82029162,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'DeathReason.Assassination',
        valueIndex: 0,
        payload: 'Selected',
      },
      {
        kind: 'DeathReason.CerebralHemorrhage',
        valueIndex: 1,
        payload: 'Unit',
      },
      {
        kind: 'DeathReason.Gastroenteritis',
        valueIndex: 2,
        payload: 'Unit',
      },
      {
        kind: 'DeathReason.HeartAttack',
        valueIndex: 3,
        payload: 'Unit',
      },
      {
        kind: 'DeathReason.ReportedPneumonia',
        valueIndex: 4,
        payload: 'Unit',
      },
    ]),
  ],
});
