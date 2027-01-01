import { expectTypeOf, test } from 'vitest';
import type { InfalliblePromise } from '../src/index';

test('an ordinary promise is not an infallible promise', () => {
  expectTypeOf<Promise<string>>().not.toExtend<InfalliblePromise<string>>();
});
