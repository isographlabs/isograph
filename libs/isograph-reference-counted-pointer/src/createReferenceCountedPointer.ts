import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

// TODO cloneIfNotDisposed should also return the underlying item

/**
 * Create an undisposed reference-counted pointer guarding a given item.
 *
 * Once all reference-counted pointers guarding a given item have been
 * disposed, the underlying item will be disposed.
 *
 * Additional reference-counted pointers guarding the same item can be
 * created by calling cloneIfNotDisposed().
 *
 * ## Structural sharing
 *
 * Reference counted pointers enable reusing disposable items between
 * application states, so-called structural sharing.
 *
 * If state 1 contains a reference counted pointer to an item, in order
 * to transition to state 2, one would first create an additional
 * reference-counted pointer by calling cloneIfNotDisposed, transition
 * to state 2, then clean up state 1 by disposing of its reference-
 * counted pointers. In this transition, at no time were there zero
 * undisposed reference countend pointers to the disposable item, so it
 * was never disposed, and we could reuse it between states.
 */
export function createReferenceCountedPointer<T>(
  pair: ItemCleanupPair<T>,
): ItemCleanupPair<ReferenceCountedPointer<T>> {
  const originalReferenceCountedPointer = new RefCounter(pair);

  return originalReferenceCountedPointer.retainIfNotDisposed()!;
}

export interface ReferenceCountedPointer<T> {
  isDisposed(): boolean;
  /**
   * Safety: the item returned here is valid for use only as long as the
   * reference counted pointer is not disposed.
   */
  getItemIfNotDisposed(): T | null;
  cloneIfNotDisposed(): ItemCleanupPair<ReferenceCountedPointer<T>> | null;
}

type RefCountState<T> = {
  readonly item: T;
  readonly dispose: CleanupFn;
  // Invariant: >0
  activeReferenceCount: number;
};

// N.B. this could implement ReferenceCountedPointer<T>, but it would not be
// correct to use it as such, since it does not have an associated dispose
// function that can be called.
//
// Note that there is no way, and should be no way, to determine whether the
// underlying item has been disposed, let alone force it to be disposed! If you
// need that, you need to keep track of all calls to retainIfNotDisposed.
class RefCounter<T> {
  #state: RefCountState<T> | null;

  /**
   * Private. Do not expose this class directly, as this contructor creates a
   * ReferenceCountedPointer in an invalid state. We must immediately, after
   * creation, call retainIfNotDisposed().
   */
  constructor([item, dispose]: ItemCleanupPair<T>) {
    this.#state = {
      item,
      dispose,
      activeReferenceCount: 0,
    };
  }

  getIfNotDisposed(): T | null {
    return this.#state == null ? null : this.#state.item;
  }

  retainIfNotDisposed(): ItemCleanupPair<ReferenceCountedPointer<T>> | null {
    if (this.#state != null) {
      this.#state.activeReferenceCount++;

      const activeReference = new ActiveReference(this);

      let disposed = false;
      const dispose = () => {
        if (disposed) {
          throw new Error(
            'Do not dispose an already-disposed ActiveReference.',
          );
        }
        disposed = true;
        activeReference.releaseOriginal();
        if (this.#state == null) {
          throw new Error(
            'Attempted to dispose, but the underlying reference counted pointer was disposed. ' +
              'This indicates a bug in reference-counted-pointer.',
          );
        }
        this.#state.activeReferenceCount--;
        this.#maybeDispose();
      };

      return [activeReference, dispose];
    } else {
      return null;
    }
  }

  #maybeDispose() {
    if (this.#state == null) {
      throw new Error(
        '#maybeDispose was called, but the reference counted pointer was disposed. ' +
          'This indicates a bug in reference-counted-pointer.',
      );
    }
    if (this.#state.activeReferenceCount === 0) {
      this.#state.dispose();
      this.#state = null;
    }
  }
}

class ActiveReference<T> implements ReferenceCountedPointer<T> {
  // Invariant: #original !== null => the original is not disposed.
  #original: RefCounter<T> | null;

  constructor(original: RefCounter<T>) {
    this.#original = original;
  }

  releaseOriginal(): void {
    if (this.#original == null) {
      throw new Error(
        'Attempted to dispose an active reference, but it was already disposed. ' +
          'This indicates a bug in reference-counted-pointer.',
      );
    }
    this.#original = null;
  }

  isDisposed(): boolean {
    return this.#original == null;
  }

  cloneIfNotDisposed(): ItemCleanupPair<ReferenceCountedPointer<T>> | null {
    return this.#original?.retainIfNotDisposed() ?? null;
  }

  getItemIfNotDisposed(): T | null {
    return this.#original?.getIfNotDisposed() ?? null;
  }
}
