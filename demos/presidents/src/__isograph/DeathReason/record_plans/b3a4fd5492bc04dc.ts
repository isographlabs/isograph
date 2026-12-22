import type { NestedPlan } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import $any__record_plan__bd6864dd82029162 from '../../$any/record_plans/bd6864dd82029162';
import Name__record_plan__7f865390bff5be6f from '../../Name/record_plans/7f865390bff5be6f';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Name__record_plan__7f865390bff5be6f,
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
