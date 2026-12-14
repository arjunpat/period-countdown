/**
 * A school's data as the API serves it, and the daily schedules built from it
 * for one user.
 */

/** One event of a day: it starts at `f` ("H:MM", local time) and lasts until the next one. */
export interface PresetEvent {
	f: string;
	n: string;
}

/** A kind of day, such as "Schedule A"; a day without school has no events. */
export interface Preset {
	n: string;
	s: PresetEvent[];
}

/** `GET /school/:id` */
export interface School {
	/** The periods users can rename or give a meeting link. */
	periods: string[];
	nonPeriods?: string[];
	presets: Record<string, Preset>;
}

/** What a calendar entry sets a day to: a preset (`t`) and a name to show (`n`). */
export interface CalendarContent {
	t?: string;
	n?: string;
}

/** A date ("M/D/YYYY") or an inclusive range of dates. */
export type CalendarEntry = ({ date: string } | { from: string; to: string }) & {
	content: CalendarContent;
};

/** `GET /schedule/:id`: which preset applies on each day. */
export interface Schedule {
	/** The presets repeat in this order, starting on `start` ("M/D/YYYY"). */
	defaults: { start: string; pattern: string[] };
	/** Overrides of the pattern; a later entry wins over an earlier one. */
	calendar: CalendarEntry[];
}

/** Whether a name a user gave a period means they have no class then. */
export function isFreePeriod(name: unknown): boolean {
	if (typeof name !== 'string') return false;
	const normalized = name.trim().toLowerCase();
	return ['free', 'none', 'nothin'].some((word) => normalized.includes(word));
}

/**
 * Which of a user's periods are free, from the names they gave them, or
 * undefined if none of their named periods is a class: then their days are
 * left as they are.
 */
export function freePeriods(periodNames: Record<string, unknown>): Set<string> | undefined {
	const named = Object.entries(periodNames);
	if (!named.some(([, name]) => !isFreePeriod(name))) return undefined;
	return new Set(named.filter(([, name]) => isFreePeriod(name)).map(([period]) => period));
}

/**
 * The school's presets for one user. For someone who named their classes,
 * each day starts with their first class and ends when their last one does:
 * free periods and other events before and after are dropped.
 */
export function buildPresets(
	school: School,
	free: Set<string> | undefined,
): Record<string, Preset> {
	const periods = new Set(school.periods);
	const isClass = (event: PresetEvent) => periods.has(event.n) && !free?.has(event.n);

	const presets: Record<string, Preset> = {};
	for (const [id, preset] of Object.entries(school.presets)) {
		const events = preset.s.map((event) => ({ ...event }));
		if (free) trimDay(events, isClass);
		presets[id] = { n: preset.n, s: events };
	}
	return presets;
}

/** Drops the events before the first class and after the last one, in place. */
function trimDay(events: PresetEvent[], isClass: (event: PresetEvent) => boolean): void {
	while (events[0] && !isClass(events[0])) events.shift();

	// The last event marks the end of the day. Events between it and the last
	// class go, and the day ends where the first of them started.
	let firstDropped: PresetEvent | undefined;
	while (events.length > 1) {
		const index = events.length - 2;
		const event = events[index];
		if (event && isClass(event)) break;
		firstDropped = event;
		events.splice(index, 1);
	}
	const end = events.at(-1);
	if (firstDropped && end && events.length > 1) end.f = firstDropped.f;
}
