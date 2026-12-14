/** The requests this page makes to api.periods.io. */

import { apiOrigin } from './env';
import type { Schedule, School } from './schedule';

export interface Theme {
	/** The theme's number, from the account site's list. */
	theme: number;
	n: string;
	/** CSS background of the page. */
	b: string;
	/** CSS color of the completed part of the progress bar. */
	c: string;
	/** CSS text color. */
	t: string;
}

/** A class's meeting link. */
export interface Room {
	url: string;
}

/** `GET /v4/account` for a signed-in device. */
export interface Account {
	email: string;
	first_name: string | null;
	last_name: string | null;
	profile_pic: string | null;
	theme: Theme;
	school: string;
	/** The names the user gave their periods; any JSON the account site stored. */
	period_names: Record<string, unknown>;
	rooms: Record<string, Room>;
}

type Result<T> = { success: true; data: T } | { success: false; error?: unknown };

/** Analytics for a page view: what the page showed and how fast it loaded. */
export interface PageView {
	pathname: string;
	version: string;
	school: string;
	period: string;
	user_period?: string;
	user_theme?: number;
	referrer: string;
	dns: number;
	dc: number;
	pc: number;
	rt: number;
	ttfb: number;
	tti: number;
}

export const api = {
	/** Creates a device and sets its cookie. */
	init: () => post('/v4/init', clientInformation()),
	account: () => get<Result<Account>>('/v4/account'),
	school: (id: string) => get<School>(`/school/${id}`),
	schedule: (id: string) => get<Schedule>(`/schedule/${id}`),

	/** The server's clock, estimated for the moment the response arrives (epoch ms). */
	async time(): Promise<number> {
		const sent = performance.now();
		const { data } = await get<{ data: number }>('/time');
		return data + (performance.now() - sent) / 2;
	},

	pageView: (view: PageView) => post<Result<unknown>>('/v4/thanks', view),

	/**
	 * Records when the page view ended. Sent as the page unloads, so it has no
	 * body (which the API ignores): that avoids a CORS preflight request, which
	 * might not finish in time.
	 */
	async leaving(): Promise<void> {
		await fetch(`${apiOrigin}/v4/thanks-again`, {
			method: 'POST',
			credentials: 'include',
			keepalive: true,
		});
	},
	notificationsOn: () => post('/v4/notif-on', {}),
	error: (details: Record<string, unknown>) => post('/v4/error', details),
};

async function get<T>(path: string): Promise<T> {
	const response = await fetch(apiOrigin + path, { credentials: 'include' });
	return (await response.json()) as T;
}

async function post<T = unknown>(path: string, body: unknown): Promise<T> {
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
