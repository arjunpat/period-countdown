// ============================================================================
// COMPREHENSIVE TYPE DEFINITIONS FOR PERIOD COUNTDOWN APP
// ============================================================================
// This file contains all TypeScript interfaces and types used across the app,
// organized by functional domain to provide a single source of truth.

// === TIMING & SCHEDULE TYPES ===

// Raw schedule event (before processing)
export interface RawScheduleEvent {
	f: string; // finish time as string (e.g., "12:30")
	n: string; // period name
}

// Processed schedule event (after time conversion)  
export interface ScheduleEvent {
	f: number; // finish time in epoch ms
	n: string; // period name
}

export interface TimeResult {
	percentCompleted: number;
	days: number;
	hours: number;
	minutes: number;
	seconds: number;
	period: string;
	dayType: string;
	periodLength: number;
}

export interface TimeData extends TimeResult {
	periodName: string; // Resolved period name from preferences
	showVisuals: boolean;
}

export interface CalendarDay {
	s: ScheduleEvent[];
	n: string;
	t?: string;
	prepared?: boolean;
}

export interface Calendar {
	[dateString: string]: CalendarDay;
}

export interface Presets {
	[key: string]: {
		s: ScheduleEvent[];
		n: string;
	};
}

export interface Defaults {
	start: number;
	pattern: string[];
}

export interface CalendarInput {
	date?: string;
	from?: string;
	to?: string;
	content: CalendarDay;
}

export interface Preset {
	s: RawScheduleEvent[] | ScheduleEvent[]; // Can be either raw strings or processed numbers
	n: string;
}

export interface ScheduleData {
	calendar: any[];
	defaults: {
		start: string;
		pattern: string[];
	};
}

// === API & SERVICE TYPES ===

export interface ApiSchoolData {
	school: any;
	schedule: any;
}

export interface BuilderSchoolData {
	presets: { [key: string]: Preset };
	periods: string[];
}

// === STATE MANAGEMENT TYPES ===

export interface TimingState {
	schoolId: string | null;
	schoolData: { [key: string]: any };
	loopStarted: boolean;
	newSchool: boolean;
	timeoutId?: number;
	currentTime: TimeResult | null;
	initialized: boolean;
}

// === UI & PREFERENCES TYPES ===

export interface Theme {
	n: string; // Theme name
	b: string; // Background gradient
	c: string; // Progress bar color
	t: string; // Text color
}

export interface GoogleAccount {
	first_name: string;
	last_name: string;
	profile_pic: string;
	email: string;
}

export interface Preferences {
	theme: Theme;
	screenWidth: number;
	screenHeight: number;
	googleAccount?: GoogleAccount;
	periodNames?: Record<string, string>;
	school?: string;
	rooms?: Record<string, { type: string; url: string }>;
}