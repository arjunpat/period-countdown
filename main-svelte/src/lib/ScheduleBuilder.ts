
import type {
	ScheduleEvent,
	BuilderSchoolData,
	ScheduleData
} from './types';

export class ScheduleBuilder {
	private school: string = '';
	private periods: string[] = [];
	private schedule: string = '';
	private initialized: boolean = false;
	private free: { [key: string]: boolean } = {};
	private new: boolean = false;

	constructor() {}

	init(school: BuilderSchoolData, schedule: ScheduleData) {
		this.school = JSON.stringify(school);
		this.periods = school.periods;
		this.schedule = JSON.stringify(schedule);
		this.initialized = true;
	}

	generatePresets() {
		if (!this.isInitialized()) {
			throw new Error('ScheduleBuilder has not been initialized');
		}

		const freePeriodsExist = (!this.free || Object.keys(this.free).length === 0) ? false : true;
		const presets = JSON.parse(this.school).presets;

		for (const key in presets) {
			if (!Object.prototype.hasOwnProperty.call(presets, key) || !freePeriodsExist) {
				continue;
			}

			const schedule = presets[key].s;

			// Remove free periods at the beginning of the day
			while (schedule.length > 0) {
				if (!this.isPeriod(schedule[0].n) || this.free[schedule[0].n]) {
					schedule.splice(0, 1);
				} else {
					break;
				}
			}

			// Remove periods at the end of the day
			let freeEvent: ScheduleEvent | undefined;
			while (schedule.length > 1) {
				const i = schedule.length - 2;
				if (this.isPeriod(schedule[i].n)) {
					if (this.free[schedule[i].n]) {
						freeEvent = schedule[i];
						schedule.splice(i, 1);
					} else {
						if (freeEvent) {
							schedule[schedule.length - 1].f = freeEvent.f;
						}
						break;
					}
				} else {
					freeEvent = schedule[i];
					schedule.splice(i, 1);
				}
			}
		}

		this.new = false;
		return presets;
	}

	buildAll() {
		return {
			presets: this.generatePresets(),
			...JSON.parse(this.schedule)
		};
	}

	setFreePeriods(obj: { [key: string]: boolean }) {
		const firstRun = !this.free || Object.keys(this.free).length === 0;

		if (firstRun) {
			this.free = {};
		}

		for (const key in obj) {
			if (Object.prototype.hasOwnProperty.call(obj, key) && typeof obj[key] === 'boolean' && this.free[key] !== obj[key]) {
				this.free[key] = obj[key];
				this.new = true;
			}
		}

		if (firstRun && !Object.keys(this.free).some(key => this.free[key] === true)) {
			this.new = false;
		}

		// Make sure not all periods are free
		if (!Object.keys(this.free).some(key => this.free[key] === false)) {
			this.free = {}; // Just treats it like a normal schedule
		}
	}

	isPeriod(name: string): boolean {
		return this.periods.some(a => a === name);
	}

	isNew(): boolean {
		return !!this.new && this.isInitialized();
	}

	isInitialized(): boolean {
		return !!this.initialized;
	}
}
