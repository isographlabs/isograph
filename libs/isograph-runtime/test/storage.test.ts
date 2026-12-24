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

test('subscribing returns the stored value', () => {
  const [createStoredCell, dispose] = openPage();
  const cell = createStoredCell('read', 'no');
  cell.set('yes');
  const [value] = cell.subscribe(vi.fn());
  expect(value).toBe('yes');
  dispose();
});

test('all cells share one browser listener until the adapter is disposed', () => {
  const events = new EventTarget();
  vi.stubGlobal('window', events);
  vi.stubGlobal('localStorage', { getItem: () => null });
  const add = vi.spyOn(events, 'addEventListener');
  const remove = vi.spyOn(events, 'removeEventListener');
  const [createStoredCell, dispose] = createLocalStorage();
  createStoredCell('read', 'no').subscribe(vi.fn());
  createStoredCell('name', '').subscribe(vi.fn());
  expect(add).toHaveBeenCalledTimes(1);
  dispose();
  expect(remove).toHaveBeenCalledWith('storage', add.mock.calls[0]?.[1]);
});

test('a local write notifies other readers of the same key', () => {
  const [createStoredCell, dispose] = openPage();
  const first = createStoredCell('favorite', 'no');
  const second = createStoredCell('favorite', 'no');
  const read = vi.fn();
  const [, unsubscribe] = second.subscribe(read);

  first.set('yes');
  first.set('yes');
  expect(read).toHaveBeenLastCalledWith('yes');
  unsubscribe();
  first.set('no');
  expect(read).toHaveBeenCalledTimes(1);
  expect(second.getUnsafe()).toBe('no');
  dispose();
});

test('changes in other tabs notify the affected key and clearing storage notifies every key', () => {
  const [createStoredCell, dispose] = openPage();
  const first = createStoredCell('read', 'no');
  const readFirst = vi.fn();
  first.subscribe(readFirst);
  const readSecond = vi.fn();
  createStoredCell('starred', 'no').subscribe(readSecond);

  localStorage.setItem('read', 'yes');
  expect(first.getUnsafe()).toBe('yes');
  storageEvent('read');
  expect(readFirst).toHaveBeenLastCalledWith('yes');
  expect(readSecond).not.toHaveBeenCalled();

  localStorage.removeItem('read');
  storageEvent(null);
  expect(readFirst).toHaveBeenLastCalledWith('no');
  expect(readSecond).toHaveBeenCalledTimes(1);
  dispose();
  storageEvent(null);
  expect(readFirst).toHaveBeenCalledTimes(2);
  expect(readSecond).toHaveBeenCalledTimes(1);
});

test('a failed write leaves subscribers alone', () => {
  const [createStoredCell, dispose] = openPage();
  const favorite = createStoredCell('read', 'no');
  const read = vi.fn();
  favorite.subscribe(read);
  vi.spyOn(localStorage, 'setItem').mockImplementation(() => {
    throw new Error('quota exceeded');
  });
  expect(() => favorite.set('yes')).toThrow('quota exceeded');
  expect(read).not.toHaveBeenCalled();
  expect(favorite.getUnsafe()).toBe('no');
  dispose();
});

test('a replacement subscription starts with the next write', () => {
  const [createStoredCell, dispose] = openPage();
  const cell = createStoredCell('read', 'no');
  let calls = 0;
  function read() {
    if (++calls === 1) {
      unsubscribe();
      cell.subscribe(read);
    }
  }
  const [, unsubscribe] = cell.subscribe(read);
  cell.set('yes');
  expect(calls).toBe(1);
  cell.set('no');
  expect(calls).toBe(2);
  dispose();
});

test('two subscriptions to the same key can share a callback independently', () => {
  const [createStoredCell, dispose] = openPage();
  const cell = createStoredCell('read', 'no');
  const read = vi.fn();
  const [, unsubscribe] = cell.subscribe(read);
  cell.subscribe(read);
  cell.set('yes');
  expect(read).toHaveBeenCalledTimes(2);
  unsubscribe();
  cell.set('no');
  expect(read).toHaveBeenCalledTimes(3);
  dispose();
});

test('clear skips removed readers and defers new readers across keys', () => {
  const [createStoredCell, dispose] = openPage();
  const first = createStoredCell('read', 'no');
  const second = createStoredCell('starred', 'no');
  const read = vi.fn();
  first.subscribe(() => {
    unsubscribe();
    second.subscribe(read);
  });
  const [, unsubscribe] = second.subscribe(read);
  storageEvent(null);
  expect(read).not.toHaveBeenCalled();
  storageEvent('starred');
  expect(read).toHaveBeenCalledOnce();
  dispose();
});

test('a missing key uses its initial string without writing to storage', () => {
  const [createStoredCell, dispose] = openPage();
  const cell = createStoredCell('note', 'draft');
  const read = vi.fn();
  cell.subscribe(read);
  expect(cell.getUnsafe()).toBe('draft');
  cell.set('draft');
  expect(localStorage.getItem('note')).toBeNull();
  expect(read).not.toHaveBeenCalled();
  dispose();
});

test('an empty string remains a stored value until the key is removed', () => {
  const [createStoredCell, dispose] = openPage();
  const note = createStoredCell('note', 'draft');
  const read = vi.fn();
  note.subscribe(read);
  createStoredCell('note', 'draft').set('');
  expect(localStorage.getItem('note')).toBe('');
  expect(read).toHaveBeenLastCalledWith('');
  localStorage.removeItem('note');
  storageEvent('note');
  expect(read).toHaveBeenLastCalledWith('draft');
  dispose();
});
