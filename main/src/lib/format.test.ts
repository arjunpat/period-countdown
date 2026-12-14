import { expect, test } from 'vitest';
import { formatClockTime, formatTimeLeft } from './format';

test.each([
	[0, 5, 3, '5:03'],
	[0, 0, 0, '0:00'],
	[0, 45, 59, '45:59'],
	[2, 5, 3, '2:05:03'],
	[140, 0, 0, '140:00:00'],
])('%i hours, %i minutes and %i seconds left is "%s"', (hours, minutes, seconds, text) => {
	expect(formatTimeLeft({ hours, minutes, seconds })).toBe(text);
});

test.each([
	[0, 30, '12:30'],
	[8, 5, '8:05'],
	[12, 0, '12:00'],
	[13, 40, '1:40'],
	[23, 59, '11:59'],
])('%i:%i is shown as "%s"', (hours, minutes, text) => {
	expect(formatClockTime(new Date(2026, 0, 5, hours, minutes).getTime())).toBe(text);
});
