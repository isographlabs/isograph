import { afterEach, expect, test, vi } from 'vitest';
import { createLocalStorage } from '../src/index';

function openPage() {
  const entries = new Map<string, string>();
  vi.stubGlobal('localStorage', {
    getItem: (key: string) => entries.get(key) ?? null,
    setItem: (key: string, value: string) => entries.set(key, value),
    removeItem: (key: string) => entries.delete(key),
  });
  vi.stubGlobal('window', new EventTarget());
  return createLocalStorage();
}

function storageEvent(key: string | null) {
  window.dispatchEvent(
    Object.assign(new Event('storage'), { key, storageArea: localStorage }),
  );
}

afterEach(() => {
  vi.unstubAllGlobals();
});

test('all values share one browser listener until the adapter is disposed', () => {
  const events = new EventTarget();
  vi.stubGlobal('window', events);
  const add = vi.spyOn(events, 'addEventListener');
  const remove = vi.spyOn(events, 'removeEventListener');
  const [createStoredValue, dispose] = createLocalStorage();
  createStoredValue('read', 'no').subscribe(vi.fn());
  createStoredValue('name', '').subscribe(vi.fn());
  expect(add).toHaveBeenCalledTimes(1);
  dispose();
  expect(remove).toHaveBeenCalledWith('storage', add.mock.calls[0]?.[1]);
});

test('a local write notifies other readers of the same key', () => {
  const [createStoredValue, dispose] = openPage();
  const first = createStoredValue('favorite', 'no');
  const second = createStoredValue('favorite', 'no');
  const read = vi.fn(() => second.get());
  const unsubscribe = second.subscribe(read);

  first.set('yes');
  first.set('yes');
  expect(read).toHaveReturnedWith('yes');
  unsubscribe();
  first.set('no');
  expect(read).toHaveBeenCalledTimes(1);
  expect(second.get()).toBe('no');
  dispose();
});

test('changes in other tabs notify the affected key and clearing storage notifies every key', () => {
  const [createStoredValue, dispose] = openPage();
  const first = createStoredValue('read', 'no');
  const readFirst = vi.fn(() => first.get());
  first.subscribe(readFirst);
  const readSecond = vi.fn();
  createStoredValue('starred', 'no').subscribe(readSecond);

  localStorage.setItem('read', 'yes');
  expect(first.get()).toBe('yes');
  storageEvent('read');
  expect(readFirst).toHaveReturnedWith('yes');
  expect(readSecond).not.toHaveBeenCalled();

  localStorage.removeItem('read');
  storageEvent(null);
  expect(readFirst).toHaveLastReturnedWith('no');
  expect(readSecond).toHaveBeenCalledTimes(1);
  dispose();
  storageEvent(null);
  expect(readFirst).toHaveBeenCalledTimes(2);
  expect(readSecond).toHaveBeenCalledTimes(1);
});

test('a failed write leaves subscribers alone', () => {
  const [createStoredValue, dispose] = openPage();
  const favorite = createStoredValue('read', 'no');
  const read = vi.fn();
  favorite.subscribe(read);
  vi.spyOn(localStorage, 'setItem').mockImplementation(() => {
    throw new Error('quota exceeded');
  });
  expect(() => favorite.set('yes')).toThrow('quota exceeded');
  expect(read).not.toHaveBeenCalled();
  expect(favorite.get()).toBe('no');
  dispose();
});

test('a replacement subscription starts with the next write', () => {
  const [createStoredValue, dispose] = openPage();
  const value = createStoredValue('read', 'no');
  let calls = 0;
  function read() {
    if (++calls === 1) {
      unsubscribe();
      value.subscribe(read);
    }
  }
  const unsubscribe = value.subscribe(read);
  value.set('yes');
  expect(calls).toBe(1);
  value.set('no');
  expect(calls).toBe(2);
  dispose();
});

test('two subscriptions to the same key can share a callback independently', () => {
  const [createStoredValue, dispose] = openPage();
  const value = createStoredValue('read', 'no');
  const read = vi.fn();
  const unsubscribe = value.subscribe(read);
  value.subscribe(read);
  value.set('yes');
  expect(read).toHaveBeenCalledTimes(2);
  unsubscribe();
  value.set('no');
  expect(read).toHaveBeenCalledTimes(3);
  dispose();
});

test('clear skips removed readers and defers new readers across keys', () => {
  const [createStoredValue, dispose] = openPage();
  const first = createStoredValue('read', 'no');
  const second = createStoredValue('starred', 'no');
  const read = vi.fn();
  first.subscribe(() => {
    unsubscribe();
    second.subscribe(read);
  });
  const unsubscribe = second.subscribe(read);
  storageEvent(null);
  expect(read).not.toHaveBeenCalled();
  storageEvent('starred');
  expect(read).toHaveBeenCalledOnce();
  dispose();
});

test('a missing key uses its initial string without writing to storage', () => {
  const [createStoredValue, dispose] = openPage();
  const value = createStoredValue('note', 'draft');
  const read = vi.fn();
  value.subscribe(read);
  expect(value.get()).toBe('draft');
  value.set('draft');
  expect(localStorage.getItem('note')).toBeNull();
  expect(read).not.toHaveBeenCalled();
  dispose();
});

test('an empty string remains a stored value until the key is removed', () => {
  const [createStoredValue, dispose] = openPage();
  const note = createStoredValue('note', 'draft');
  const read = vi.fn(() => note.get());
  note.subscribe(read);
  createStoredValue('note', 'draft').set('');
  expect(localStorage.getItem('note')).toBe('');
  expect(read).toHaveReturnedWith('');
  localStorage.removeItem('note');
  storageEvent('note');
  expect(read).toHaveLastReturnedWith('draft');
  dispose();
});
