/** How the countdown shows the time left: "4:05", or "1:04:05" with hours. */
export function formatTimeLeft({
	hours,
	minutes,
	seconds,
}: {
	hours: number;
	minutes: number;
	seconds: number;
}): string {
	return hours === 0 ? `${minutes}:${pad(seconds)}` : `${hours}:${pad(minutes)}:${pad(seconds)}`;
}

/** A time of day on a 12-hour clock, without AM or PM: "8:30", "1:05". */
export function formatClockTime(epochMs: number): string {
	const date = new Date(epochMs);
	const hours = date.getHours() % 12 || 12;
	return `${hours}:${pad(date.getMinutes())}`;
}

function pad(n: number): string {
	return n < 10 ? `0${n}` : `${n}`;
}
