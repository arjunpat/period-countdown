import { clone } from './utils';
import { TimingRequestManager } from './services/timing';
import type {
	ScheduleEvent,
	TimeResult,
	Calendar,
	Presets,
	Defaults,
	CalendarInput
} from './types';

export class TimingEngine {
	private offset: number = 0;
	private presets: Presets = {};
	private calendar: Calendar = {};
	private defaults: Defaults = { start: 0, pattern: [] };
	private timeline: ScheduleEvent[] = [];
	private stats: { parsedUpTo?: string } = {};

	constructor() {
		this.calculateOffset();
	}

	init(presets: Presets, calendar: CalendarInput[], defaults: Defaults) {
		this.presets = presets;
		this.calendar = this.parseCalendar(calendar);
		this.defaults = defaults;
		this.defaults.start = new Date(this.defaults.start).getTime();
		this.timeline = [];
		this.stats = {};

		this.prepareSchedule();
	}

	getRemainingTime(): TimeResult {
		const now = this.getCurrentTime();

		if (this.timeline[1].f < now) {
			this.timeline.splice(0, 1);
		}
		
		this.ensureTwoItemsInSchedule();

		// calculations
		const periodLength = this.timeline[1].f - this.timeline[0].f;
		const dist = this.timeline[1].f - now;
		const percentCompleted = 100 * (1 - (dist / periodLength));

		if (percentCompleted < 0 || percentCompleted > 100) {
			this.prepareSchedule();
			return this.getRemainingTime();
		}

		const days = Math.floor(dist / 864e5);
		const hours = Math.floor((dist % 864e5) / 36e5) + (days * 24);
		const minutes = Math.floor((dist % 36e5) / 6e4);
		const seconds = Math.floor((dist % 6e4) / 1e3);

		return {
			percentCompleted,
			days,
			hours,
			minutes,
			seconds,
			period: this.timeline[0].n,
			dayType: this.calendar[this.getTodayDateString()].n,
			periodLength
		};
	}

	prepareSchedule() {
		this.timeline = [];

		let dateString = this.getTodayDateString();
		this.prepareDay(dateString);
		this.stats.parsedUpTo = dateString;

		this.timeline = [...this.calendar[dateString].s];

		while (this.timeline.length === 0 || this.timeline[0].f > this.getCurrentTime()) {
			dateString = this.getPreviousDayDateString(dateString);
			this.prepareDay(dateString);
			this.timeline = [...this.calendar[dateString].s, ...this.timeline];
		}

		const now = this.getCurrentTime();
		while (this.timeline.length > 1 && this.timeline[0].f < now && this.timeline[1].f < now) {
			this.timeline.splice(0, 1);
		}

		this.ensureTwoItemsInSchedule();
	}

	prepareDay(dateString: string) {
		if (this.calendar[dateString] && this.calendar[dateString].prepared) {
			return;
		}

		if (this.calendar[dateString]) {
			const { s, n } = this.getPresetSchedule(this.calendar[dateString].t!) || this.getPresetScheduleFromDateString(dateString);
			
			this.calendar[dateString].s = s;
			
			if (!this.calendar[dateString].n) {
				this.calendar[dateString].n = n;
			}
		} else {
			const { s, n } = this.getPresetScheduleFromDateString(dateString);
			this.calendar[dateString] = { s, n };
		}

		const { s } = this.calendar[dateString];

		for (let i = 0; i < s.length; i++) {
			s[i].f = Date.parse(`${dateString} ${s[i].f}:00`);
		}

		this.calendar[dateString].prepared = true;
	}

	calculateOffset(numOfRequests: number = 5) {
		const offsets: number[] = [];
		
		for (let i = 0; i < numOfRequests; i++) {
			setTimeout(async () => {
				const time = await TimingRequestManager.getTime();
				
				if (!time) return;

				offsets.push(time - Date.now());

				let temp = 0;
				for (let j = 0; j < offsets.length; j++) {
					temp += offsets[j];
				}

				if (typeof temp === 'number') {
					this.offset = temp / offsets.length;
				}
			}, 1500 * i);
		}

		setTimeout(() => this.calculateOffset(), 30 * 60 * 1000);
	}

	addAnotherDayToSchedule() {
		this.stats.parsedUpTo = this.getNextDayDateString(this.stats.parsedUpTo!);
		this.prepareDay(this.stats.parsedUpTo);
		this.timeline = [...this.timeline, ...this.calendar[this.stats.parsedUpTo].s];
	}

	parseCalendar(calendar: CalendarInput[]): Calendar {
		const parsed: Calendar = {};

		for (let i = 0; i < calendar.length; i++) {
			const c = calendar[i];

			if (c.date) {
				parsed[c.date] = c.content;
			} else if (c.from && c.to) {
				let date = c.from;
				const to = this.getNextDayDateString(c.to);

				do {
					parsed[date] = c.content;
					date = this.getNextDayDateString(date);
				} while (date !== to);
			}
		}

		return parsed;
	}

	ensureTwoItemsInSchedule() {
		while (this.timeline.length < 2) {
			this.addAnotherDayToSchedule();
		}
	}

	getPresetSchedule(type: string): { s: ScheduleEvent[]; n: string } | undefined {
		return clone(this.presets[type]);
	}

	getPresetScheduleFromDateString(dateString: string): { s: ScheduleEvent[]; n: string } {
		let d = new Date(dateString).getTime();
		d = (d - this.defaults.start) / 86400000;
		d = Math.round(d) % this.defaults.pattern.length;

		return this.getPresetSchedule(this.defaults.pattern[d])!;
	}

	getCurrentTime(): number {
		return Math.round(this.offset) + Date.now();
	}

	getDateStringFromDateObject(dateObject: Date): string {
		return (dateObject.getMonth() + 1) + '/' + dateObject.getDate() + '/' + dateObject.getFullYear();
	}

	getNextDayDateString(dateString: string): string {
		const d = new Date(dateString);
		d.setDate(d.getDate() + 1);
		return this.getDateStringFromDateObject(d);
	}

	getPreviousDayDateString(dateString: string): string {
		const d = new Date(dateString);
		d.setDate(d.getDate() - 1);
		return this.getDateStringFromDateObject(d);
	}

	getTodayDateString(): string {
		return this.getDateStringFromDateObject(new Date(this.getCurrentTime()));
	}

	getUpcomingEvents(): ScheduleEvent[] {
		return clone(this.timeline);
	}
}
