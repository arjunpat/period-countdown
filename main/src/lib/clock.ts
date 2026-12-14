import { api } from './api';

/** How far the device's clock is behind the server's (ms). */
let offset = 0;

/** The current time by the server's clock, which the countdown follows (epoch ms). */
export function now(): number {
	return Date.now() + offset;
}

/**
 * Keeps `now` on the server's clock, in case the device's is off: averages a
 * few measurements now, and measures again every half hour.
 */
export function syncClock(): void {
	const samples: number[] = [];
	for (let i = 0; i < 5; i++) {
		setTimeout(() => {
			api.time().then(
				(serverTime) => {
					samples.push(serverTime - Date.now());
					offset = Math.round(samples.reduce((sum, sample) => sum + sample, 0) / samples.length);
				},
				() => {
					// Unreachable: keep the current offset.
				},
			);
		}, 1500 * i);
	}
	setTimeout(syncClock, 30 * 60e3);
}
