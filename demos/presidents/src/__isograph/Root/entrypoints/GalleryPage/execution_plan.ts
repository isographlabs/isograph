import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { Stepper as Root__Stepper__resolver } from '../../../../application/components/Stepper';
import { GalleryPage as Root__GalleryPage__resolver } from '../../../../application/pages/GalleryPage';
import {
  neighbor as Root__neighbor__resolver,
  president as Root__president__resolver,
} from '../../../../data-layer/fields';
import President__record_plan__309d5181a9416efa from '../../../President/record_plans/309d5181a9416efa';
import President__record_plan__b208e66aff3fa33c from '../../../President/record_plans/b208e66aff3fa33c';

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
    nested: President__record_plan__309d5181a9416efa,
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
    nested: President__record_plan__309d5181a9416efa,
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
    nested: President__record_plan__b208e66aff3fa33c,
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
