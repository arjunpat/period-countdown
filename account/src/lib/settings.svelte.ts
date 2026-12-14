/** The settings form: the user's changes, and saving them. */

import { api, type Account, type Preferences } from './api.ts';
import { failure } from './failure.svelte.ts';

/** How saving ended. */
export type SaveResult = 'saved' | 'invalid-links' | 'failed';

/** The settings being edited, which start as the account's. */
export class Settings {
	school = $state('');
	/** The theme's number. */
	theme = $state(0);
	/** The user's names for periods, as typed. */
	names: Record<string, string> = $state({});
	/** Meeting links by period, as typed; there are none that are empty. */
	links: Record<string, string> = $state({});
	/** The periods of the school whose class list was last shown. */
	periods = $state.raw<readonly string[]>([]);

	/** The class list last asked for. */
	#periods?: Promise<readonly string[]>;

	constructor(account: Account) {
		this.school = account.school;
		this.theme = account.theme.theme;
		this.names = { ...account.period_names };
		for (const [period, room] of Object.entries(account.rooms)) {
			if (room.type === 'url' && typeof room.url === 'string') this.links[period] = room.url;
		}
	}

	/** Loads the class list of the school chosen now. */
	loadPeriods(): Promise<readonly string[]> {
		const request = api.periods(this.school);
		this.#periods = request;
		request.then(
			(periods) => {
				if (this.#periods === request) this.periods = periods;
			},
			() => {
				failure.report();
			},
		);
		return request;
	}

	/** Sets a period's meeting link; an empty one removes it. */
	setLink(period: string, url: string): void {
		if (url) this.links[period] = url;
		else
			this.links = Object.fromEntries(Object.entries(this.links).filter(([key]) => key !== period));
	}

	/**
	 * Saves the settings: once the class list has loaded, since the names
	 * saved are those of the periods on it.
	 */
	async save(): Promise<SaveResult> {
		try {
			const periods = await (this.#periods ?? this.loadPeriods());
			if (invalidLinks(this.links, periods).length > 0) return 'invalid-links';
			const result = await api.savePreferences(preferences(this, periods));
			return result.success ? 'saved' : 'failed';
		} catch {
			return 'failed';
		}
	}
}

/**
 * What saving sends: the names of the periods on the class list (trimmed,
 * the empty left out), and every meeting link.
 */
export function preferences(
	settings: Pick<Settings, 'school' | 'theme' | 'names' | 'links'>,
	periods: readonly string[],
): Preferences {
	const names: Record<string, string> = {};
	for (const period of periods) {
		const name = settings.names[period];
		if (name) names[period] = name.trim();
	}
	const rooms: Preferences['rooms'] = {};
	for (const [period, url] of Object.entries(settings.links)) rooms[period] = { type: 'url', url };

	return { period_names: names, theme: settings.theme, school: settings.school, rooms };
}

const webAddress =
	/https?:\/\/(www\.)?[-a-zA-Z0-9@:%._+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b([-a-zA-Z0-9()@:%_+.~#?&//=]*)/;

/** Whether a meeting link looks like a web address. No link is fine too. */
export function isValidLink(url: string): boolean {
	return url === '' || webAddress.test(url);
}

/** The periods on the class list whose meeting links aren't valid. */
export function invalidLinks(links: Record<string, string>, periods: readonly string[]): string[] {
	return periods.filter((period) => !isValidLink(links[period] ?? ''));
}

/** Whether a name marks a period as free, which the countdown site leaves out of the user's day. */
export function isFreePeriod(name: string): boolean {
	const lower = name.trim().toLowerCase();
	return ['free', 'none', 'nothin'].some((word) => lower.includes(word));
}
