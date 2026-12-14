import { beforeEach, describe, expect, test, vi } from 'vitest';
import { api, type Account } from './api.ts';
import {
	invalidLinks,
	isFreePeriod,
	isValidLink,
	preferences,
	Settings,
} from './settings.svelte.ts';

vi.mock('./api.ts', () => ({
	api: { periods: vi.fn(), savePreferences: vi.fn() },
}));

const periods = ['Period 1', 'Period 2', 'Period 3'];

const account: Account = {
	email: 'student@example.com',
	first_name: 'Sam',
	last_name: 'Student',
	profile_pic: 'https://example.com/picture.png',
	school: 'mvhs',
	theme: { theme: 2, n: 'Theme', b: '#fff', c: '#f00', t: '#000' },
	period_names: { 'Period 1': 'Math', 'Period 2': 'Free' },
	rooms: {
		'Period 1': { type: 'url', url: 'https://meet.example.com/abc' },
		'Period 2': { type: 'phone' },
	},
};

describe('isFreePeriod', () => {
	test.each(['Free', ' free period ', 'NONE', 'nothing', 'Nothin'])('%j is free', (name) => {
		expect(isFreePeriod(name)).toBe(true);
	});

	test.each(['Math', '', 'Period 1'])('%j is not', (name) => {
		expect(isFreePeriod(name)).toBe(false);
	});
});

describe('isValidLink', () => {
	test.each([
		'',
		'https://meet.google.com/abc-defg-hij',
		'http://zoom.us/j/123456?pwd=abc',
		'https://www.example.co.uk/a/b#c',
	])('%j is', (url) => {
		expect(isValidLink(url)).toBe(true);
	});

	test.each(['meet.google.com/abc', 'zoom', 'https://localhost', 'ftp://example.com'])(
		'%j is not',
		(url) => {
			expect(isValidLink(url)).toBe(false);
		},
	);
});

test('invalidLinks looks only at the periods listed', () => {
	const links = { 'Period 1': 'zoom', 'Period 2': 'https://example.com', 'Period 9': 'nope' };
	expect(invalidLinks(links, periods)).toEqual(['Period 1']);
});

describe('preferences', () => {
	test('names of the periods listed, trimmed, without the empty', () => {
		const settings = {
			school: 'paly',
			theme: 3,
			names: { 'Period 3': ' Chemistry ', 'Period 1': 'Math', 'Period 2': '', 'Period 9': 'Gone' },
			links: { 'Period 1': 'https://example.com', 'Period 9': 'https://example.org' },
		};
		expect(preferences(settings, periods)).toEqual({
			period_names: { 'Period 1': 'Math', 'Period 3': 'Chemistry' },
			theme: 3,
			school: 'paly',
			rooms: {
				'Period 1': { type: 'url', url: 'https://example.com' },
				'Period 9': { type: 'url', url: 'https://example.org' },
			},
		});
	});

	test('in the order of the class list', () => {
		const names = { 'Period 3': 'C', 'Period 1': 'A', 'Period 2': 'B' };
		const sent = preferences({ school: 'mvhs', theme: 0, names, links: {} }, periods);
		expect(Object.keys(sent.period_names)).toEqual(periods);
	});

	test('a name of only spaces is sent empty, as it always was', () => {
		const sent = preferences(
			{ school: 'mvhs', theme: 0, names: { 'Period 1': '   ' }, links: {} },
			periods,
		);
		expect(sent.period_names).toEqual({ 'Period 1': '' });
	});
});

describe('Settings', () => {
	beforeEach(() => {
		vi.mocked(api.periods).mockReset();
		vi.mocked(api.savePreferences)
			.mockReset()
			.mockResolvedValue({ success: true, data: undefined });
	});

	test("start as the account's, with only its meeting links", () => {
		const settings = new Settings(account);
		expect(settings.school).toBe('mvhs');
		expect(settings.theme).toBe(2);
		expect(settings.names).toEqual({ 'Period 1': 'Math', 'Period 2': 'Free' });
		expect(settings.links).toEqual({ 'Period 1': 'https://meet.example.com/abc' });
	});

	test('an emptied link is removed', () => {
		const settings = new Settings(account);
		settings.setLink('Period 1', '');
		settings.setLink('Period 3', 'https://example.com');
		expect(settings.links).toEqual({ 'Period 3': 'https://example.com' });
	});

	test('saving waits for the class list, so names are kept', async () => {
		let list!: (periods: string[]) => void;
		vi.mocked(api.periods).mockReturnValue(new Promise((resolve) => (list = resolve)));
		const settings = new Settings(account);
		void settings.loadPeriods();

		const saving = settings.save();
		await Promise.resolve();
		expect(api.savePreferences).not.toHaveBeenCalled();

		list(periods);
		await expect(saving).resolves.toBe('saved');
		expect(api.savePreferences).toHaveBeenCalledWith(
			expect.objectContaining({ period_names: { 'Period 1': 'Math', 'Period 2': 'Free' } }),
		);
	});

	test('loads the class list to save, if it never was', async () => {
		vi.mocked(api.periods).mockResolvedValue(periods);
		await expect(new Settings(account).save()).resolves.toBe('saved');
		expect(api.periods).toHaveBeenCalledWith('mvhs');
	});

	test('an invalid link stops saving', async () => {
		vi.mocked(api.periods).mockResolvedValue(periods);
		const settings = new Settings(account);
		settings.setLink('Period 2', 'zoom');
		await expect(settings.save()).resolves.toBe('invalid-links');
		expect(api.savePreferences).not.toHaveBeenCalled();
	});

	test('a refusal or a lost connection fails', async () => {
		vi.mocked(api.periods).mockResolvedValue(periods);
		const settings = new Settings(account);
		vi.mocked(api.savePreferences).mockResolvedValueOnce({ success: false, error: 'server_error' });
		await expect(settings.save()).resolves.toBe('failed');
		vi.mocked(api.savePreferences).mockRejectedValueOnce(new TypeError('Failed to fetch'));
		await expect(settings.save()).resolves.toBe('failed');
	});

	test('the class list shown is the last one asked for', async () => {
		let first!: (periods: string[]) => void;
		vi.mocked(api.periods)
			.mockReturnValueOnce(new Promise((resolve) => (first = resolve)))
			.mockResolvedValueOnce(['A', 'B']);
		const settings = new Settings(account);
		void settings.loadPeriods();
		settings.school = 'paly';
		await settings.loadPeriods();
		first(periods);
		await Promise.resolve();
		expect(settings.periods).toEqual(['A', 'B']);
	});
});
