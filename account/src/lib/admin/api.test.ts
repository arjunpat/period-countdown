import { afterEach, expect, test, vi } from 'vitest';
import { percent, round, today, withCommas } from './api.ts';

afterEach(() => {
	vi.useRealTimers();
});

test('round', () => {
	expect(round(1.23456)).toBe(1.235);
	expect(round(1.5, 0)).toBe(2);
	expect(round(null)).toBe(0);
});

test('withCommas', () => {
	expect(withCommas(0)).toBe('0');
	expect(withCommas(999)).toBe('999');
	expect(withCommas(1234)).toBe('1,234');
	expect(withCommas(1234567)).toBe('1,234,567');
});

test('percent', () => {
	expect(percent(1, 3)).toBe('33.333%');
	expect(percent(2, 2)).toBe('100%');
});

test('today is from local midnight to now, as a date-time field shows them', () => {
	vi.useFakeTimers({ now: new Date('2026-12-15T09:15:42-08:00') });
	expect(today()).toEqual({ start: '2026-12-15T00:00', now: '2026-12-15T09:15' });
	// Still the 15th here, though the 16th in UTC.
	vi.setSystemTime(new Date('2026-12-15T20:00:00-08:00'));
	expect(today()).toEqual({ start: '2026-12-15T00:00', now: '2026-12-15T20:00' });
});
