import type { Account, Room, Theme } from './api';
import { storage } from './storage';

export interface GoogleAccount {
	first_name: string | null;
	last_name: string | null;
	profile_pic: string | null;
	email: string;
}

/** What the page shows before it hears from the account, or for a device that isn't signed in. */
const defaults = {
	theme: {
		theme: 0,
		n: 'Yellow gradient',
		b: 'linear-gradient(90deg, #fccb0b, #fc590b)',
		c: 'rgba(70, 0, 70, 0.18)',
		t: '#000',
	} satisfies Theme,
	school: 'mvhs',
};

/** As stored under `prefs`: the settings of the signed-in account, as the page last heard them. */
interface Stored {
	theme?: Theme;
	periodNames?: Record<string, unknown>;
	googleAccount?: GoogleAccount;
	school?: string;
	rooms?: Record<string, Room>;
}

/** The user's settings. They come from their account, and are kept on the device between visits. */
class Preferences {
	theme = $state.raw(defaults.theme);
	/** The names the user gave their periods. */
	periodNames = $state.raw<Record<string, unknown>>({});
	googleAccount = $state.raw<GoogleAccount>();
	school = $state(defaults.school);
	/** Meeting links, by period. */
	rooms = $state.raw<Record<string, Room>>({});

	constructor() {
		const stored = (storage.readJson('prefs') ?? {}) as Stored;
		this.theme = stored.theme ?? defaults.theme;
		this.periodNames = stored.periodNames ?? {};
		this.googleAccount = stored.googleAccount;
		this.school = stored.school ?? defaults.school;
		this.rooms = stored.rooms ?? {};
	}

	/** The name the user gave a period, or else its own. */
	periodName(period: string): string {
		const name = this.periodNames[period];
		return typeof name === 'string' && name !== '' ? name : period;
	}

	/** Takes the settings of the account the device is signed in to, and keeps them. */
	setAccount(account: Account): void {
		this.googleAccount = {
			first_name: account.first_name,
			last_name: account.last_name,
			profile_pic: account.profile_pic,
			email: account.email,
		};
		this.periodNames = account.period_names;
		this.theme = account.theme;
		this.school = account.school;
		this.rooms = account.rooms;
		storage.writeJson('prefs', {
			theme: this.theme,
			periodNames: this.periodNames,
			googleAccount: this.googleAccount,
			school: this.school,
			rooms: this.rooms,
		} satisfies Stored);
	}
}

export const prefs = new Preferences();
