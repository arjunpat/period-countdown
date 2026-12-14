import type { CalendarContent, Preset, Schedule } from './schedule';

/** An event of a particular day: it starts at `start` (epoch ms) and lasts until the next one. */
export interface TimedEvent {
	start: number;
	name: string;
}

/** Where the present moment falls in a school's schedule. */
export interface Remaining {
	/** The event in progress, such as "Period 3" or "Passing". */
	period: string;
	/** The name of today's schedule, such as "Schedule A" or "Thanksgiving Break". */
	dayType: string;
	/** When the event in progress ends (epoch ms). */
	end: number;
	percentCompleted: number;
	/** The time left, split up; `hours` includes whole days. */
	hours: number;
	minutes: number;
	seconds: number;
}

interface Day {
	name: string;
	events: TimedEvent[];
}

const dayMs = 864e5;

/** How far a schedule may be searched for school days before it counts as having none. */
const maxDays = 3660;

/**
 * A school's events in order, from the one in progress onward, built a day at
 * a time from its presets, its repeating pattern and its calendar.
 */
export class Timeline {
	readonly #presets: Record<string, Preset>;
	readonly #pattern: string[];
	readonly #patternStart: Date;
	readonly #overrides = new Map<string, CalendarContent>();
	readonly #days = new Map<string, Day>();

	/** From the event in progress on; it always holds at least two, so the current one has an end. */
	#events: TimedEvent[] = [];
	/** The last day whose events are in `#events`. */
	#lastDay = new Date(0);

	constructor(presets: Record<string, Preset>, schedule: Schedule, now: number) {
		this.#presets = presets;
		this.#pattern = schedule.defaults.pattern;
		this.#patternStart = parseDate(schedule.defaults.start);

		for (const entry of schedule.calendar) {
			if ('date' in entry) {
				this.#overrides.set(dateKey(parseDate(entry.date)), entry.content);
				continue;
			}
			const to = parseDate(entry.to);
			for (let day = parseDate(entry.from), i = 0; day <= to && i < maxDays; i++) {
				this.#overrides.set(dateKey(day), entry.content);
				day = addDays(day, 1);
			}
		}

		this.#rebuild(now);
	}

	/** Where `now` falls: the event in progress and how much of it is left. */
	remaining(now: number): Remaining {
		if (this.#second.start < now) this.#events.shift();
		this.#ensureTwoEvents();

		let current = this.#first;
		let end = this.#second.start;
		const length = end - current.start;
		let percentCompleted = 100 * (1 - (end - now) / length);

		// After a long sleep or a change to the clock, start over from `now`.
		if (percentCompleted < 0 || percentCompleted > 100) {
			this.#rebuild(now);
			current = this.#first;
			end = this.#second.start;
			percentCompleted = 100 * (1 - (end - now) / (end - current.start));
		}

		const left = end - now;
		return {
			period: current.name,
			dayType: this.#day(startOfDay(new Date(now))).name,
			end,
			percentCompleted,
			hours: Math.floor(left / 36e5),
			minutes: Math.floor((left % 36e5) / 6e4),
			seconds: Math.floor((left % 6e4) / 1e3),
		};
	}

	/** The event in progress and the ones after it that are already built: the rest of today, at least. */
	upcoming(): readonly TimedEvent[] {
		return this.#events;
	}

	get #first(): TimedEvent {
		return this.#events[0] as TimedEvent;
	}

	get #second(): TimedEvent {
		return this.#events[1] as TimedEvent;
	}

	/** Builds the events from the one in progress at `now`. */
	#rebuild(now: number): void {
		let day = startOfDay(new Date(now));
		this.#lastDay = day;
		this.#events = [...this.#day(day).events];

		// Before today's first event, or on a day off, the event in progress
		// began on an earlier day.
		for (let i = 0; !this.#events[0] || this.#events[0].start > now; i++) {
			if (i === maxDays)
				throw new Error(`no school events in the ${maxDays} days before ${dateKey(day)}`);
			day = addDays(day, -1);
			this.#events = [...this.#day(day).events, ...this.#events];
		}

		while (this.#events.length > 1 && (this.#events[1]?.start ?? Infinity) < now) {
			this.#events.shift();
		}
		this.#ensureTwoEvents();
	}

	#ensureTwoEvents(): void {
		for (let i = 0; this.#events.length < 2; i++) {
			if (i === maxDays)
				throw new Error(`no school events in the ${maxDays} days after ${dateKey(this.#lastDay)}`);
			this.#lastDay = addDays(this.#lastDay, 1);
			this.#events.push(...this.#day(this.#lastDay).events);
		}
	}

	/** A day's name and events, from its calendar entry or else the pattern. */
	#day(date: Date): Day {
		const key = dateKey(date);
		const cached = this.#days.get(key);
		if (cached) return cached;

		const override = this.#overrides.get(key);
		const preset =
			(override?.t !== undefined && this.#presets[override.t]) || this.#patternPreset(date);
		const day: Day = {
			name: override?.n || preset.n,
			events: preset.s.map(({ f, n }) => ({ start: atTime(date, f), name: n })),
		};
		this.#days.set(key, day);
		return day;
	}

	#patternPreset(date: Date): Preset {
		const days = Math.round((date.getTime() - this.#patternStart.getTime()) / dayMs);
		const length = this.#pattern.length;
		const id = this.#pattern[((days % length) + length) % length];
		const preset = id === undefined ? undefined : this.#presets[id];
		if (!preset) throw new Error(`the pattern names a missing schedule: ${String(id)}`);
		return preset;
	}
}

/** Midnight, local time, on a date written "M/D/YYYY". */
function parseDate(text: string): Date {
	const [month = NaN, day = NaN, year = NaN] = text.split('/').map(Number);
	return new Date(year, month - 1, day);
}

function dateKey(date: Date): string {
	return `${date.getMonth() + 1}/${date.getDate()}/${date.getFullYear()}`;
}

function startOfDay(date: Date): Date {
	return new Date(date.getFullYear(), date.getMonth(), date.getDate());
}

function addDays(date: Date, days: number): Date {
	return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
}

/** The moment a day's "H:MM" time happens, local time. */
function atTime(date: Date, time: string): number {
	const [hours = NaN, minutes = NaN] = time.split(':').map(Number);
	return new Date(date.getFullYear(), date.getMonth(), date.getDate(), hours, minutes).getTime();
}
