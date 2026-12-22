import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { Stepper as Root__Stepper__resolver } from '../../../../application/components/Stepper';
import { GalleryPage as Root__GalleryPage__resolver } from '../../../../application/pages/GalleryPage';
import {
  neighbor as Root__neighbor__resolver,
  president as Root__president__resolver,
} from '../../../../data-layer/fields';
import Option__record_plan__dd8f4ce68725439c from '../../../Option/record_plans/dd8f4ce68725439c';
import Option__record_plan__e9df875b72fca06c from '../../../Option/record_plans/e9df875b72fca06c';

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
    nested: Option__record_plan__e9df875b72fca06c,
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
    nested: Option__record_plan__e9df875b72fca06c,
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
    field: Root__president__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__dd8f4ce68725439c,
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
        alias: 'president' as SelectionName,
        valueIndex: 5,
      },
      {
        alias: 'successor' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
