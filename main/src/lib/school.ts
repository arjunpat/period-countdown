import { api } from './api';
import type { Schedule, School } from './schedule';
import { storage } from './storage';

/** A school's data, which the device keeps for its next visit. */
export interface SchoolData {
	id: string;
	school: School;
	schedule: Schedule;
}

/** The data the device kept from its last visit, if it is for this school. */
export function savedSchoolData(id: string): SchoolData | undefined {
	const saved = storage.readJson('schoolData');
	return isSchoolData(saved) && saved.id === id ? saved : undefined;
}

/** Fetches a school's data and keeps it for the next visit. */
export async function fetchSchoolData(id: string): Promise<SchoolData> {
	const [school, schedule] = await Promise.all([api.school(id), api.schedule(id)]);
	const data = { id, school, schedule };
	if (!isSchoolData(data)) throw new Error(`unexpected data for school ${id}`);
	storage.writeJson('schoolData', data);
	return data;
}

export function sameSchoolData(a: SchoolData, b: SchoolData): boolean {
	return JSON.stringify(a) === JSON.stringify(b);
}

function isSchoolData(value: unknown): value is SchoolData {
	const data = value as
		| {
				id?: unknown;
				school?: { presets?: unknown; periods?: unknown };
				schedule?: { defaults?: { pattern?: unknown }; calendar?: unknown };
		  }
		| undefined;
	return (
		typeof data?.id === 'string' &&
		typeof data.school?.presets === 'object' &&
		Array.isArray(data.school.periods) &&
		Array.isArray(data.schedule?.defaults?.pattern) &&
		Array.isArray(data.schedule.calendar)
	);
}
