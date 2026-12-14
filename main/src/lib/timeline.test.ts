// The tests run in America/Los_Angeles (see vite.config.ts), for its changes to daylight saving time.
import { describe, expect, test } from 'vitest';
import type { Preset, Schedule } from './schedule';
import { Timeline } from './timeline';

const presets: Record<string, Preset> = {
	weekend: { n: 'Weekend', s: [] },
	regular: {
		n: 'Regular',
		s: [
			{ f: '8:00', n: 'Period 1' },
			{ f: '9:00', n: 'Passing' },
			{ f: '9:10', n: 'Period 2' },
			{ f: '10:00', n: 'Free' },
		],
	},
	late: {
		n: 'Late Start',
		s: [
			{ f: '10:00', n: 'Period 1' },
			{ f: '11:00', n: 'Free' },
		],
	},
};

// Sunday, January 4, 2026 starts the week.
const schedule: Schedule = {
	defaults: {
		start: '1/4/2026',
		pattern: ['weekend', 'regular', 'regular', 'regular', 'regular', 'regular', 'weekend'],
	},
	calendar: [
		{ date: '1/14/2026', content: { t: 'late' } },
		{ from: '1/19/2026', to: '1/23/2026', content: { t: 'weekend', n: 'Winter Break' } },
		{ from: '2/2/2026', to: '2/4/2026', content: { t: 'late', n: 'Testing Week' } },
		{ date: '2/5/2026', content: { n: 'Spirit Day' } },
	],
};

/** Local time, as on a clock in the school. */
function at(month: number, day: number, hours: number, minutes = 0, seconds = 0, ms = 0): number {
	return new Date(2026, month - 1, day, hours, minutes, seconds, ms).getTime();
}

function remaining(now: number) {
	const { period, dayType, hours, minutes, seconds, percentCompleted } = new Timeline(
		presets,
		schedule,
		now,
	).remaining(now);
	return { period, dayType, left: [hours, minutes, seconds], percentCompleted };
}

describe('Timeline', () => {
	test('in a class', () => {
		expect(remaining(at(1, 5, 8, 30))).toEqual({
			period: 'Period 1',
			dayType: 'Regular',
			left: [0, 30, 0],
			percentCompleted: 50,
		});
	});

	test('between classes', () => {
		expect(remaining(at(1, 5, 9, 5))).toMatchObject({ period: 'Passing', left: [0, 5, 0] });
	});

	test('after school, until the next day', () => {
		expect(remaining(at(1, 6, 10, 30))).toMatchObject({ period: 'Free', left: [21, 30, 0] });
	});

	test('over a weekend', () => {
		expect(remaining(at(1, 10, 12))).toMatchObject({
			period: 'Free',
			dayType: 'Weekend',
			left: [44, 0, 0],
		});
	});

	test('on a day the calendar sets', () => {
		expect(remaining(at(1, 14, 10, 30))).toMatchObject({
			period: 'Period 1',
			dayType: 'Late Start',
			left: [0, 30, 0],
		});
	});

	test('over a named break', () => {
		expect(remaining(at(1, 20, 12))).toMatchObject({
			period: 'Free',
			dayType: 'Winter Break',
			left: [140, 0, 0],
		});
	});

	test('on each school day of a range of them', () => {
		for (const day of [2, 3, 4]) {
			expect(remaining(at(2, day, 10, 15))).toMatchObject({
				period: 'Period 1',
				dayType: 'Testing Week',
				left: [0, 45, 0],
			});
		}
	});

	test('on a day the calendar only names', () => {
		expect(remaining(at(2, 5, 8, 30))).toMatchObject({ period: 'Period 1', dayType: 'Spirit Day' });
	});

	test('before the pattern starts', () => {
		// Thursday, January 1: the pattern runs backward too.
		expect(remaining(at(1, 1, 8, 30))).toMatchObject({ period: 'Period 1', dayType: 'Regular' });
	});

	test('across the start of daylight saving time', () => {
		// From Friday 10:00 to Monday 8:00 is 70 hours on a clock, and an hour less in fact.
		expect(remaining(at(3, 7, 10))).toMatchObject({ period: 'Free', left: [45, 0, 0] });
		expect(remaining(at(3, 9, 8, 30))).toMatchObject({ period: 'Period 1', left: [0, 30, 0] });
	});

	test('across the end of daylight saving time', () => {
		expect(remaining(at(10, 31, 10))).toMatchObject({ period: 'Free', left: [47, 0, 0] });
		expect(remaining(at(11, 2, 8, 30))).toMatchObject({ period: 'Period 1', left: [0, 30, 0] });
	});

	test('an event ends on the millisecond it ends', () => {
		const timeline = new Timeline(presets, schedule, at(1, 5, 8, 59));
		expect(timeline.remaining(at(1, 5, 9))).toMatchObject({ period: 'Period 1', seconds: 0 });
		expect(timeline.remaining(at(1, 5, 9, 0, 0, 1))).toMatchObject({ period: 'Passing' });
	});

	test('moves on as time passes', () => {
		const timeline = new Timeline(presets, schedule, at(1, 5, 8));
		const periods: string[] = [];
		for (let now = at(1, 5, 8); now < at(1, 7, 12); now += 60e3) {
			const { period } = timeline.remaining(now);
			if (periods.at(-1) !== period) periods.push(period);
		}
		expect(periods).toEqual([
			...['Period 1', 'Passing', 'Period 2', 'Free'],
			...['Period 1', 'Passing', 'Period 2', 'Free'],
			...['Period 1', 'Passing', 'Period 2', 'Free'],
		]);
	});

	test('starts over after a jump in time', () => {
		const timeline = new Timeline(presets, schedule, at(1, 5, 8, 30));
		expect(timeline.remaining(at(1, 9, 9, 30))).toMatchObject({ period: 'Period 2' });
		expect(timeline.remaining(at(1, 5, 8, 30))).toMatchObject({ period: 'Period 1' });
	});

	test('lists the events from the one in progress', () => {
		const timeline = new Timeline(presets, schedule, at(1, 5, 9, 30));
		expect(timeline.upcoming().map((event) => event.name)).toEqual(['Period 2', 'Free']);
		expect(timeline.upcoming()[0]?.start).toBe(at(1, 5, 9, 10));
	});

	test('fails clearly on a pattern that names a missing day', () => {
		const broken: Schedule = { defaults: { start: '1/4/2026', pattern: ['summer'] }, calendar: [] };
		expect(() => new Timeline(presets, broken, at(1, 5, 8))).toThrow(
			'the pattern names a missing schedule: summer',
		);
	});

	test('fails clearly on a schedule without school', () => {
		const empty: Schedule = { defaults: { start: '1/4/2026', pattern: ['weekend'] }, calendar: [] };
		expect(() => new Timeline(presets, empty, at(1, 5, 8))).toThrow('no school events');
	});
});
