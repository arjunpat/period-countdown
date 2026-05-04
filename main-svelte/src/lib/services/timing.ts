import { get, post } from '../../../../common.js';
import type { ApiSchoolData } from '../types';

export class TimingRequestManager {
	static async getTime(): Promise<number | false> {
		try {
			const response = await get('/time');
			const data = response.json;
			return data.data + data.loadTime;
		} catch (error) {
			console.error('Time sync failed:', error);
			return false;
		}
	}

	static async getSchoolMeta(school: string): Promise<any> {
		try {
			const response = await get(`/school/${school}`);
			return response.json;
		} catch (error) {
			console.error('Failed to get school meta:', error);
			throw error;
		}
	}

	static async getSchoolSchedule(school: string): Promise<any> {
		try {
			const response = await get(`/schedule/${school}`);
			return response.json;
		} catch (error) {
			console.error('Failed to get school schedule:', error);
			throw error;
		}
	}

	static async sendError(data: any): Promise<void> {
		console.error(data);
		try {
			await post('/v4/error', data);
		} catch (error) {
			console.error('Failed to send error:', error);
		}
	}
}