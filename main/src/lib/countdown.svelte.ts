import { analytics } from './analytics';
import { now } from './clock';
import { isCrawler, isExtension } from './env';
import { report } from './errors';
import { formatTimeLeft } from './format';
import { prefs } from './prefs.svelte';
import { Progress } from './progress.svelte';
import { buildPresets, freePeriods } from './schedule';
import type { SchoolData } from './school';
import { Timeline } from './timeline';
import { sameClasses, upcomingClasses, type UpcomingClass } from './upcoming';
import { FiveMinuteWarning } from './warning';

/** What the countdown shows. */
export interface Shown {
	/** The event in progress, such as "Period 3". */
	period: string;
	/** Its name as the user sees it: the name they gave it, if any. */
	name: string;
	dayType: string;
	timeLeft: string;
}

/** Ticks once a second: the countdown, the progress bar, the tab's title and the table of classes. */
export class Countdown {
	/** Undefined until a school's schedule has loaded. */
	shown = $state.raw<Shown>();
	upcoming = $state.raw<UpcomingClass[]>([]);
	readonly progress = new Progress();
	/** Counts how often the countdown has started, with a new schedule or settings. */
	starts = $state(0);

	#timeline: Timeline | undefined;
	#timer: ReturnType<typeof setTimeout> | undefined;
	#title = '';
	#warning = new FiveMinuteWarning();
	#reportedError = false;

	/** Starts, or starts over, with a school's data and the user's current settings. */
	start({ school, schedule }: SchoolData): void {
		const presets = buildPresets(school, freePeriods(prefs.periodNames));
		this.#timeline = new Timeline(presets, schedule, now());
		this.#tick(true);
	}

	#tick(starting: boolean): void {
		clearTimeout(this.#timer);
		try {
			this.#update(starting);
		} catch (error) {
			// Keep ticking: it may work out at a later time. Report it once.
			if (!this.#reportedError) report(error, 'countdown');
			this.#reportedError = true;
		}
		// Tick just after the next second turns, when the time left changes;
		// on the turn itself, it changes right after.
		this.#timer = setTimeout(() => this.#tick(false), ((1000 - (now() % 1000)) % 1000) + 5);
	}

	#update(starting: boolean): void {
		if (!this.#timeline) return;
		const time = now();
		const remaining = this.#timeline.remaining(time);
		const name = prefs.periodName(remaining.period);
		const timeLeft = formatTimeLeft(remaining);

		if (!isExtension) {
			this.#setUpcoming(upcomingClasses(this.#timeline.upcoming(), time, prefs));
			const secondsLeft = remaining.hours * 3600 + remaining.minutes * 60 + remaining.seconds;
			this.#warning.update(remaining.end, secondsLeft, name);
			this.#setTitle(`${timeLeft} • ${name}`);
		}

		// A tab in the background keeps its last frame until the user returns.
		if (starting || isExtension || !document.hidden || document.hasFocus()) {
			this.shown = { period: remaining.period, name, dayType: remaining.dayType, timeLeft };
			this.progress.update(remaining.percentCompleted);
		}

		if (starting) {
			this.starts++;
			if (name !== remaining.period) analytics.set('user_period', name);
			analytics.set('period', remaining.period);
		}
	}

	#setUpcoming(upcoming: UpcomingClass[]): void {
		if (!sameClasses(upcoming, this.upcoming)) this.upcoming = upcoming;
	}

	#setTitle(title: string): void {
		if (isCrawler || title === this.#title) return;
		this.#title = title;
		document.title = title;
	}
}
