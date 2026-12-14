import { api } from './api';

/** Logs an error and sends it to the API, which keeps error reports for debugging. */
export function report(error: unknown, location: string): void {
	console.error(error);
	const details =
		error instanceof Error
			? { name: error.name, message: error.message, stack: error.stack }
			: { error };
	api.error({ ...details, location }).catch(() => {
		// The API is unreachable; the console has it.
	});
}
