import { afterEach, describe, expect, test, vi } from 'vitest';
import { storage } from './storage';

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('with localStorage', () => {
	function useMemory() {
		const items = new Map<string, string>();
		vi.stubGlobal('localStorage', {
			getItem: (key: string) => items.get(key) ?? null,
			setItem: (key: string, value: string) => void items.set(key, value),
			removeItem: (key: string) => void items.delete(key),
			clear: () => items.clear(),
		});
		return items;
	}

	test('keeps values under the keys earlier versions used', () => {
		const items = useMemory();
		storage.writeJson('prefs', { school: 'mvhs' });
		storage.set('extensionInstalled');
		storage.set('askedAboutNotifications');
		expect(Object.fromEntries(items)).toEqual({
			prefs: '{"school":"mvhs"}',
			extension: 'true',
			notifications: 'true',
		});
		expect(storage.readJson('prefs')).toEqual({ school: 'mvhs' });
		expect(storage.has('extensionInstalled')).toBe(true);
	});

	test('reads what is missing or damaged as nothing', () => {
		const items = useMemory();
		items.set('prefs', '{"school":');
		expect(storage.readJson('prefs')).toBeUndefined();
		expect(storage.readJson('schoolData')).toBeUndefined();
		expect(storage.has('askedAboutNotifications')).toBe(false);
	});

	test('removes and clears', () => {
		const items = useMemory();
		storage.set('extensionInstalled');
		storage.set('askedAboutNotifications');
		storage.remove('extensionInstalled');
		expect([...items.keys()]).toEqual(['notifications']);
		storage.clear();
		expect(items.size).toBe(0);
	});
});

test('works without localStorage', () => {
	const unavailable = () => {
		throw new DOMException('The operation is insecure.', 'SecurityError');
	};
	vi.stubGlobal('localStorage', {
		getItem: unavailable,
		setItem: unavailable,
		removeItem: unavailable,
		clear: unavailable,
	});
	expect(() => {
		storage.writeJson('prefs', {});
		storage.set('extensionInstalled');
		storage.remove('prefs');
		storage.clear();
	}).not.toThrow();
	expect(storage.readJson('prefs')).toBeUndefined();
	expect(storage.has('extensionInstalled')).toBe(false);
});
