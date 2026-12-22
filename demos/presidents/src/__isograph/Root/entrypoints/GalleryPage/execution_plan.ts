import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { Stepper as Root__Stepper__resolver } from '../../../../application/components/Stepper';
import { GalleryPage as Root__GalleryPage__resolver } from '../../../../application/pages/GalleryPage';
import {
  neighbor as Root__neighbor__resolver,
  term as Root__term__resolver,
} from '../../../../data-layer/fields';
import Option__record_plan__143bea67869a1fc6 from '../../../Option/record_plans/143bea67869a1fc6';
import Option__record_plan__fe42928b1f1f6298 from '../../../Option/record_plans/fe42928b1f1f6298';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__neighbor__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
      {
        kind: 'Object',
        value: [
          [
            'kind',
            {
              kind: 'Literal',
              value: 'Neighbor.Successor',
            },
          ],
          [
            'value',
            {
              kind: 'Literal',
              value: null,
            },
          ],
        ],
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__143bea67869a1fc6,
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__neighbor__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
      {
        kind: 'Object',
        value: [
          [
            'kind',
            {
              kind: 'Literal',
              value: 'Neighbor.Predecessor',
            },
          ],
          [
            'value',
            {
              kind: 'Literal',
              value: null,
            },
          ],
        ],
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__143bea67869a1fc6,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Root__Stepper__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: [
      {
        alias: 'next' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'previous' as SelectionName,
        valueIndex: 3,
      },
    ],
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__term__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__fe42928b1f1f6298,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Root__GalleryPage__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: [
      {
        alias: 'Stepper' as SelectionName,
        valueIndex: 4,
      },
      {
        alias: 'predecessor' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'successor' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'term' as SelectionName,
        valueIndex: 5,
      },
    ],
  },
]);
