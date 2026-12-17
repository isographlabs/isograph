import { describe, expect, test } from 'vitest';

import { getPromiseState, wrapPromise } from '../core/PromiseWrapper';

describe('wrapPromise', () => {
  test('a rejection callback on the promise reads the error', async () => {
    const error = new Error('rejected');
    const wrapper = wrapPromise(Promise.reject(error));
    const state = wrapper.promise.catch(() => getPromiseState(wrapper));

    expect(await state).toEqual({ kind: 'Err', error });
  });
});
