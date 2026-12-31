import { expect, test } from 'vitest';

import { getParentRecordKey } from '../core/cache';
import type { NormalizationScalarField } from '../core/entrypoint';

test('null and "null" have different store keys', () => {
  const field: NormalizationScalarField = {
    kind: 'Scalar',
    isFallible: false,
    fieldName: 'search',
    arguments: [['text', { kind: 'Variable', name: 'text' }]],
  };

  expect(getParentRecordKey(field, { text: null })).not.toBe(
    getParentRecordKey(field, { text: 'null' }),
  );
});
