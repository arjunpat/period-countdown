import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { FiveMinuteWarning } from './warning';

let shown: string[];
let permission: NotificationPermission;
let throws: boolean;

beforeEach(() => {
	shown = [];
	permission = 'granted';
	throws = false;
	vi.stubGlobal('window', globalThis);
	vi.stubGlobal(
		'Notification',
		class {
			static get permission() {
				return permission;
			}
			readonly title: string;
			constructor(title: string) {
				if (throws) throw new TypeError('Illegal constructor');
				this.title = title;
				shown.push(title);
			}
		},
	);
});

afterEach(() => {
	vi.unstubAllGlobals();
});

const end = new Date(2026, 0, 5, 9).getTime();

test('notifies as five minutes are left', () => {
	const warning = new FiveMinuteWarning();
	for (let seconds = 310; seconds > 290; seconds--) warning.update(end, seconds, 'Math');
	expect(shown).toEqual(["5 min left of 'Math'"]);
});

test('notifies a tab the browser updates once a minute', () => {
	const warning = new FiveMinuteWarning();
	warning.update(end, 330, 'Math');
	warning.update(end, 270, 'Math');
	expect(shown).toHaveLength(1);
});

test('stays quiet when it is too late to be right', () => {
	const warning = new FiveMinuteWarning();
	warning.update(end, 400, 'Math');
	warning.update(end, 200, 'Math');
	expect(shown).toEqual([]);
});

test('stays quiet when the page opens with five minutes or less left', () => {
	const warning = new FiveMinuteWarning();
	warning.update(end, 299, 'Math');
	warning.update(end, 298, 'Math');
	expect(shown).toEqual([]);
});

test('stays quiet when the next event starts with five minutes or less', () => {
	const warning = new FiveMinuteWarning();
	warning.update(end, 400, 'Math');
	warning.update(end + 300e3, 290, 'Passing');
	expect(shown).toEqual([]);
});

test('stays quiet without permission', () => {
	permission = 'default';
	const warning = new FiveMinuteWarning();
	warning.update(end, 301, 'Math');
	warning.update(end, 300, 'Math');
	expect(shown).toEqual([]);
});

test('goes on where notifications cannot be constructed', () => {
	throws = true;
	const warning = new FiveMinuteWarning();
	warning.update(end, 301, 'Math');
	expect(() => warning.update(end, 300, 'Math')).not.toThrow();
});
