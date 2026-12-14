/** The admin requests: reports on how periods.io is used. */

import { get, type Result } from '../api.ts';

/** A value of a column, and how many rows have it. */
export interface Popular<T> {
	value: T | null;
	count: number;
}

/** How a timing (in ms) was spread across page views. */
export interface Timing {
	max: number | null;
	min: number | null;
	avg: number | null;
	std: number | null;
}

/** A row of the users table. */
export interface User {
	email: string;
	time: number | null;
	first_name: string | null;
	last_name: string | null;
	profile_pic: string | null;
	school: string | null;
	theme: number | null;
	/** As stored: JSON text. */
	period_names: string | null;
	rooms: string | null;
}

export interface ErrorReport {
	db_id: number;
	time: number | null;
	device_id: string | null;
	error: string | null;
}

/** `GET /v4/admin/analytics`: what happened from one time to another. */
export interface Analytics {
	hits: {
		count: number;
		hits_from_users: number;
		version: Popular<string>[];
		ip: Popular<string>[];
		pathname: Popular<string>[];
		referrer: Popular<string>[];
		school: Popular<string>[];
		period: Popular<string>[];
		user_theme: Popular<number>[];
		user_period: Popular<string>[];
		/** Page load timings: DOM complete, page complete, response time, DNS, time to interactive, time to first byte. */
		dc: Timing;
		pc: Timing;
		rt: Timing;
		dns: Timing;
		tti: Timing;
		ttfb: Timing;
		unique_devices: number;
		unique_users: User[];
		top_devices: { count: number }[];
	};
	devices: {
		count: number;
		count_registered: number;
		platform: Popular<string>[];
		browser: Popular<string>[];
	};
	errors: ErrorReport[];
	events: { count: number; upt_pref: number; notif_on: number };
	users: { list: User[]; theme: Popular<number>[]; school: Popular<string>[] };
	totals: {
		devices: {
			count: number;
			registered: number;
			platform: Popular<string>[];
			browser: Popular<string>[];
		};
		users: { count: number; theme: Popular<number>[]; school: Popular<string>[] };
		hits: number;
		errors: number;
		events: number;
	};
	/** How long the report took to make, in ms. */
	analysis_time: number;
}

/** `GET /v4/admin/bucket/:table`: how many rows were added in each of equal stretches of time. */
export interface Buckets {
	analysis_time: number;
	/** The counts, by when each stretch starts (ms since the epoch, as text). */
	buckets: Record<string, number>;
	table: string;
}

/** The tables whose rows can be counted over time. */
export type Table = 'hits' | 'events' | 'users';

/** Times are in ms since the epoch. */
export const admin = {
	analytics: (from: number, to: number) =>
		timed(get<Result<Analytics>>(`/v4/admin/analytics?from=${from}&to=${to}`)),
	buckets: (table: Table, from: number, to: number, buckets: number) =>
		timed(
			get<Result<Buckets>>(`/v4/admin/bucket/${table}?from=${from}&to=${to}&buckets=${buckets}`),
		),
};

/** A response, and how long it took to arrive and be read, in ms. */
async function timed<T>(request: Promise<T>): Promise<{ response: T; time: number }> {
	const started = performance.now();
	const response = await request;
	return { response, time: performance.now() - started };
}

/** Rounds to a number of decimal places, three unless said. */
export function round(value: number | null, places = 3): number {
	const scale = 10 ** places;
	return Math.round((value ?? 0) * scale) / scale;
}

/** A whole number with commas between thousands: 12,345. */
export function withCommas(value: number): string {
	return value.toString().replace(/\B(?=(\d{3})+(?!\d))/g, ',');
}

/** What share `part` is of `whole`, as a percentage: 12.345%. */
export function percent(part: number, whole: number): string {
	return `${round((part / whole) * 100)}%`;
}

/** Today's start and now, in local time, as a date-time field shows them: 2026-12-15T09:15. */
export function today(): { start: string; now: string } {
	const now = new Date();
	const local = new Date(now.getTime() - now.getTimezoneOffset() * 60_000).toISOString();
	return { start: `${local.slice(0, 10)}T00:00`, now: local.slice(0, 16) };
}

/** Why a request failed, to show. */
export function describe(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}
