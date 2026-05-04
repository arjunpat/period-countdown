import { writable, derived, get } from 'svelte/store';
import { TimingEngine } from '../TimingEngine';
import { ScheduleBuilder } from '../ScheduleBuilder';
import { TimingRequestManager } from '../services/timing';
import { preferences } from './preferences';
import type { TimingState } from '../types';

const initialState: TimingState = {
	schoolId: null,
	schoolData: {},
	loopStarted: false,
	newSchool: false,
	currentTime: null,
	initialized: false
};

const timingEngine = new TimingEngine();
const scheduleBuilder = new ScheduleBuilder();

// Internal store for timing state
const timingState = writable<TimingState>(initialState);

// Public derived store for time data
export const timing = derived(
	[timingState, preferences],
	([$timingState, $preferences]) => {
		if (!$timingState.currentTime) {
			return {
				percentCompleted: 0,
				days: 0,
				hours: 0,
				minutes: 0,
				seconds: 0,
				period: '',
				periodName: '',
				dayType: '',
				periodLength: 0,
				showVisuals: true
			};
		}

		const time = $timingState.currentTime;
		const periodName = $preferences.periodNames?.[time.period] || time.period;

		return {
			...time,
			periodName,
			showVisuals: true
		};
	}
);

preferences.subscribe(prefs => {
	timerPrepareMethod(prefs.school, prefs.schedule, prefs.periodNames);
})

// Actions for timing management
export async function setSchoolId(id: string) {
	timingState.update(state => {
		if (state.schoolId !== id) {
			return {
				...state,
				schoolId: id,
				newSchool: true
			};
		}
		return state;
	});
}

export function init(schoolId: string) {
	timingState.update(state => ({
		...state,
		schoolId,
		initialized: true
	}));
}

export async function loadSchool(id: string) {
	// Check if already loaded
	const currentState = get(timingState);
	if (currentState.schoolData[id]) {
		return; // Already loaded
	}

	try {
		const [school, schedule] = await Promise.all([
			TimingRequestManager.getSchoolMeta(id),
			TimingRequestManager.getSchoolSchedule(id)
		]);

		timingState.update(state => ({
			...state,
			schoolData: {
				...state.schoolData,
				[id]: { school, schedule }
			}
		}));
	} catch (error) {
		console.error(`Failed to load school data for ${id}:`, error);
		throw error;
	}
}

export function startLoop() {
	timingState.update(state => {
		if (state.loopStarted) {
			return state;
		}

		// Start the loop
		loop(true);

		return {
			...state,
			loopStarted: true
		};
	});
}

export function stopLoop() {
	timingState.update(state => {
		if (state.timeoutId !== undefined) {
			window.clearTimeout(state.timeoutId);
			return {
				...state,
				loopStarted: false,
				timeoutId: undefined
			};
		}
		return state;
	});
}

export async function initTimer() {
	const state = timingState;
	let currentState: TimingState;
	const unsubscribe = state.subscribe(s => currentState = s);
	
	if (!currentState!.schoolId) {
		unsubscribe();
		throw new Error('School ID not set');
	}

	await loadSchool(currentState!.schoolId);
	
	// Prepare timer with school data
	const schoolData = currentState!.schoolData[currentState!.schoolId];
	if (schoolData) {
		timerPrepareMethod(schoolData.school, schoolData.schedule);
	}

	stopLoop();
	timingState.update(state => ({ ...state, newSchool: false }));
	startLoop();

	unsubscribe();
}


function isFreePeriod(name: string): boolean {
	if (typeof name !== 'string')
	  return false;
	
	name = name.trim().toLowerCase();
	return ['free', 'none', 'nothin'].some(a => name.includes(a));
}
  



function timerPrepareMethod(school: any, schedule: any, periodNames: Record<string, string>) {
	const freePeriods: Record<string, boolean> = {};

	for (const key in periodNames) {
		freePeriods[key] = isFreePeriod(periodNames[key]);
	}

	scheduleBuilder.setFreePeriods(freePeriods);
	scheduleBuilder.init(school, schedule);
	
	const { presets, calendar, defaults } = scheduleBuilder.buildAll();
	timingEngine.init(presets, calendar, defaults);
}


function loop(firstRun: boolean = false) {
	const time = timingEngine.getRemainingTime();

	timingState.update(state => ({
		...state,
		currentTime: time
	}));

	if (firstRun) {
		// Schedule next loop in 250ms for first run
		const timeoutId = window.setTimeout(() => loop(false), 250);
		timingState.update(state => ({ ...state, timeoutId }));
	} else {
		// Schedule next loop in 1000ms for subsequent runs
		const timeoutId = window.setTimeout(() => loop(false), 1000);
		timingState.update(state => ({ ...state, timeoutId }));
	}
}

export function getSchoolData(schoolId: string) {
	let data: any = null;
	const unsubscribe = timingState.subscribe(state => {
		data = state.schoolData[schoolId];
	});
	unsubscribe();
	return data;
}

export function getSchoolId(): string | null {
	let id: string | null = null;
	const unsubscribe = timingState.subscribe(state => {
		id = state.schoolId;
	});
	unsubscribe();
	return id;
}

export function isNewSchool(): boolean {
	let isNew = false;
	const unsubscribe = timingState.subscribe(state => {
		isNew = state.newSchool;
	});
	unsubscribe();
	return isNew;
}

export function hasLoopStarted(): boolean {
	let started = false;
	const unsubscribe = timingState.subscribe(state => {
		started = state.loopStarted;
	});
	unsubscribe();
	return started;
}

export function getUpcomingEvents() {
	return timingEngine.getUpcomingEvents();
}

export function getCurrentTime() {
	return timingEngine.getCurrentTime();
}
