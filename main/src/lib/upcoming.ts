import type { Room } from './api';
import { formatClockTime } from './format';
import type { TimedEvent } from './timeline';

/** A row of the table of today's remaining classes. */
export interface UpcomingClass {
	start: number;
	name: string;
	/** The class's meeting link. */
	url: string | undefined;
	/** "8:30 - 9:20" */
	time: string;
}

/** What of the user's settings the table shows. */
export interface ClassSettings {
	periodName(period: string): string;
	rooms: Record<string, Room>;
}

/** Today's classes, from the one in progress: at most eight, without passing periods and free time. */
export function upcomingClasses(
	events: readonly TimedEvent[],
	now: number,
	settings: ClassSettings,
): UpcomingClass[] {
	const today = new Date(now).toDateString();
	const classes: UpcomingClass[] = [];
	for (let i = 0; i < events.length - 1 && classes.length < 8; i++) {
		const event = events[i] as TimedEvent;
		const next = events[i + 1] as TimedEvent;
		if (event.name === 'Passing' || event.name === 'Free') continue;
		if (new Date(event.start).toDateString() !== today) continue;

		const name = settings.periodName(event.name);
		classes.push({
			start: event.start,
			name: name.length > 18 ? `${name.slice(0, 18)}..` : name,
			url: settings.rooms[event.name]?.url || undefined,
			time: `${formatClockTime(event.start)} - ${formatClockTime(next.start)}`,
		});
	}
	return classes;
}

export function sameClasses(a: readonly UpcomingClass[], b: readonly UpcomingClass[]): boolean {
	return (
		a.length === b.length &&
		a.every((row, i) => {
			const other = b[i];
			return (
				row.start === other?.start &&
				row.name === other.name &&
				row.url === other.url &&
				row.time === other.time
			);
		})
	);
}
