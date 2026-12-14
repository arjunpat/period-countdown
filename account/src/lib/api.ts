/** The requests this site makes to api.periods.io. */

import { apiOrigin } from './env.ts';

/** How the API answers requests under /v4: `{success: true, data}`, or an error code. */
export type Result<T = undefined> = { success: true; data: T } | { success: false; error: unknown };

/** A color theme for the countdown site. */
export interface Theme {
	/** Its name. */
	n: string;
	/** CSS background of the page. */
	b: string;
	/** CSS color of the completed part of the progress bar. */
	c: string;
	/** CSS text color. */
	t: string;
}

export interface School {
	id: string;
	/** Its name. */
	n: string;
}

/** Where a class meets online: a link, the only kind there is. */
export interface Room {
	type: string;
	url?: string;
}

/** `GET /v4/account` for a signed-in device. */
export interface Account {
	email: string;
	first_name: string | null;
	last_name: string | null;
	profile_pic: string | null;
	/** The chosen theme, and its number in the list of themes. */
	theme: Theme & { theme: number };
	/** Present only for admins. */
	admin?: true;
	school: string;
	/** The names the user gave their periods. */
	period_names: Record<string, string>;
	rooms: Record<string, Room>;
}

/** `POST /v4/update-preferences`. */
export interface Preferences {
	period_names: Record<string, string>;
	/** The theme's number. */
	theme: number;
	school: string;
	rooms: Record<string, { type: 'url'; url: string }>;
}

export const api = {
	/** Registers the device, if it has no cookie yet. */
	init: () => post<Result>('/v4/init', clientInformation()),
	/** Signs the device in with an access token from Google. */
	login: (googleToken: string) => post<Result>('/v4/login', { google_token: googleToken }),
	logout: () => post<Result>('/v4/logout', {}),
	account: () => get<Result<Account>>('/v4/account'),
	savePreferences: (preferences: Preferences) =>
		post<Result>('/v4/update-preferences', preferences),

	schools: () => get<School[]>('/schools'),
	themes: () => get<Theme[]>('/themes'),
	/** The names of a school's periods, in order. */
	periods: (school: string) => get<string[]>(`/periods/${encodeURIComponent(school)}`),
};

/** Requests `path` from the API and reads its JSON; throws if either fails. */
export async function get<T>(path: string): Promise<T> {
	const response = await fetch(apiOrigin + path, { credentials: 'include' });
	return (await response.json()) as T;
}

async function post<T>(path: string, body: unknown): Promise<T> {
	const response = await fetch(apiOrigin + path, {
		method: 'POST',
		credentials: 'include',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify(body),
	});
	return (await response.json()) as T;
}

/** What a new device is registered with. The browser checks are as old as the devices table. */
function clientInformation() {
	const w = window as unknown as Record<string, unknown> & {
		chrome?: { webstore?: unknown; runtime?: unknown };
		opr?: { addons?: unknown };
		safari?: { pushNotification?: unknown };
	};
	const userAgent = navigator.userAgent;
	const chrome = !!w.chrome && (!!w.chrome.webstore || !!w.chrome.runtime);
	const internetExplorer = 'documentMode' in document;
	const checks = {
		chrome,
		int_exp: internetExplorer,
		edge: !internetExplorer && !!w.StyleMedia,
		edge_chromium: chrome && userAgent.includes('Edg'),
		safari:
			/constructor/i.test(String(w.HTMLElement)) ||
			String(w.safari?.pushNotification) === '[object SafariRemoteNotification]',
		firefox: 'InstallTrigger' in w,
		opera: (!!w.opr && !!w.opr.addons) || !!w.opera || userAgent.includes(' OPR/'),
	};

	return {
		user_agent: userAgent,
		platform: navigator.platform,
		browser: Object.entries(checks)
			.filter(([, matches]) => matches)
			.map(([name]) => name),
	};
}
