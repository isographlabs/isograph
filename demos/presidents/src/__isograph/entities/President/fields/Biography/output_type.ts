import type { ReadonlyCell } from '@isograph/runtime';
import type { Biography as resolver } from '../../../../../application/components/BiographySection.tsx';
import type { Async, Result } from '../../../../types';

export type President__Biography__opaque = ReturnType<typeof resolver> extends
  ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never;
