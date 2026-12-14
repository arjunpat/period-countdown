import { expect, test } from 'vitest';
import type { TimedEvent } from './timeline';
import { sameClasses, upcomingClasses, type ClassSettings } from './upcoming';

function at(day: number, hours: number, minutes = 0): number {
	return new Date(2026, 0, day, hours, minutes).getTime();
}

const events: TimedEvent[] = [
	{ start: at(5, 8), name: 'Period 1' },
	{ start: at(5, 9), name: 'Passing' },
	{ start: at(5, 9, 10), name: 'Period 2' },
	{ start: at(5, 10), name: 'Brunch' },
	{ start: at(5, 10, 10), name: 'Free' },
	{ start: at(5, 13), name: 'Period 3' },
	{ start: at(5, 14), name: 'Free' },
	{ start: at(6, 8), name: 'Period 1' },
	{ start: at(6, 9), name: 'Free' },
];

const unnamed: ClassSettings = { periodName: (period) => period, rooms: {} };

test("lists today's classes and breaks with their times", () => {
	expect(upcomingClasses(events, at(5, 8, 30), unnamed)).toEqual([
		{ start: at(5, 8), name: 'Period 1', url: undefined, time: '8:00 - 9:00' },
		{ start: at(5, 9, 10), name: 'Period 2', url: undefined, time: '9:10 - 10:00' },
		{ start: at(5, 10), name: 'Brunch', url: undefined, time: '10:00 - 10:10' },
		{ start: at(5, 13), name: 'Period 3', url: undefined, time: '1:00 - 2:00' },
	]);
});

test("is empty after today's last class", () => {
	expect(upcomingClasses(events.slice(6), at(5, 15), unnamed)).toEqual([]);
});

test('shows the names and meeting links the user gave', () => {
	const settings: ClassSettings = {
		periodName: (period) => (period === 'Period 1' ? 'A Really Long Class Name' : period),
		rooms: { 'Period 1': { url: 'https://meet.example.com/abc' }, 'Period 2': { url: '' } },
	};
	const [first, second] = upcomingClasses(events, at(5, 8, 30), settings);
	expect(first).toMatchObject({
		name: 'A Really Long Clas..',
		url: 'https://meet.example.com/abc',
	});
	expect(second).toMatchObject({ name: 'Period 2', url: undefined });
});

test('lists at most eight', () => {
	const day = Array.from({ length: 12 }, (_, i) => ({ start: at(5, 8, i * 5), name: `P${i}` }));
	expect(upcomingClasses(day, at(5, 8), unnamed)).toHaveLength(8);
});

test('compares tables row by row', () => {
	const table = upcomingClasses(events, at(5, 8, 30), unnamed);
	expect(sameClasses(table, upcomingClasses(events, at(5, 8, 31), unnamed))).toBe(true);
	expect(sameClasses(table, upcomingClasses(events.slice(2), at(5, 9, 30), unnamed))).toBe(false);
	expect(sameClasses(table, [])).toBe(false);
});
