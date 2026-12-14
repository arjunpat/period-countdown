import { describe, expect, test } from 'vitest';
import { buildPresets, freePeriods, isFreePeriod, type School } from './schedule';

describe('isFreePeriod', () => {
	test.each(['Free', ' free period ', 'NONE', 'nothing', 'Nothin'])('%j is free', (name) => {
		expect(isFreePeriod(name)).toBe(true);
	});

	test.each(['Math', '', 'Period 1', 5, null, undefined])('%j is not', (name) => {
		expect(isFreePeriod(name)).toBe(false);
	});
});

describe('freePeriods', () => {
	test('none for someone who named no classes', () => {
		expect(freePeriods({})).toBeUndefined();
		expect(freePeriods({ 'Period 1': 'Free', 'Period 2': 'none' })).toBeUndefined();
	});

	test('the free ones, once a class is named', () => {
		expect(freePeriods({ 'Period 1': 'Free', 'Period 2': 'Math' })).toEqual(new Set(['Period 1']));
		expect(freePeriods({ 'Period 2': 'Math' })).toEqual(new Set());
	});
});

describe('buildPresets', () => {
	const school: School = {
		periods: ['Period 0', 'Period 1', 'Period 2', 'Period 3'],
		presets: {
			weekend: { n: 'Weekend', s: [] },
			regular: {
				n: 'Regular',
				s: [
					{ f: '7:00', n: 'Period 0' },
					{ f: '8:00', n: 'Period 1' },
					{ f: '9:00', n: 'Passing' },
					{ f: '9:10', n: 'Period 2' },
					{ f: '10:00', n: 'Lunch' },
					{ f: '10:30', n: 'Period 3' },
					{ f: '11:30', n: 'Free' },
				],
			},
		},
	};

	test('leaves the days as they are without free periods', () => {
		const presets = buildPresets(school, undefined);
		expect(presets).toEqual(school.presets);
		expect(presets.regular?.s[0]).not.toBe(school.presets.regular?.s[0]);
	});

	test('starts the day with the first class and ends it after the last', () => {
		const presets = buildPresets(school, new Set(['Period 0', 'Period 3']));
		expect(presets.regular?.s).toEqual([
			{ f: '8:00', n: 'Period 1' },
			{ f: '9:00', n: 'Passing' },
			{ f: '9:10', n: 'Period 2' },
			{ f: '10:00', n: 'Free' },
		]);
		expect(school.presets.regular?.s).toHaveLength(7);
	});

	test('keeps the events around free periods in the middle of the day', () => {
		const presets = buildPresets(school, new Set(['Period 2']));
		expect(presets.regular?.s.map((event) => event.n)).toEqual([
			'Period 0',
			'Period 1',
			'Passing',
			'Period 2',
			'Lunch',
			'Period 3',
			'Free',
		]);
	});

	test('empties a day without classes', () => {
		const free = new Set(['Period 0', 'Period 1', 'Period 2', 'Period 3']);
		expect(buildPresets(school, free).regular?.s).toEqual([]);
	});
});
