/**
 * What the page keeps in localStorage. The keys are older than this code and
 * stay the same so that devices keep their settings.
 *
 * Storage can be unavailable, as in the extension's popup when the browser
 * blocks third-party storage; the page then works without it.
 */

const keys = {
	prefs: 'prefs',
	extensionInstalled: 'extension',
	askedAboutNotifications: 'notifications',
	schoolData: 'schoolData',
} as const;

export const storage = {
	readJson(key: keyof typeof keys): unknown {
		const text = read(keys[key]);
		if (text === null) return undefined;
		try {
			return JSON.parse(text) as unknown;
		} catch {
			return undefined;
		}
	},

	writeJson(key: keyof typeof keys, value: unknown): void {
		write(keys[key], JSON.stringify(value));
	},

	has(key: keyof typeof keys): boolean {
		return !!read(keys[key]);
	},

	set(key: keyof typeof keys): void {
		write(keys[key], 'true');
	},

	remove(key: keyof typeof keys): void {
		try {
			localStorage.removeItem(keys[key]);
		} catch {
			// Unavailable: nothing to remove.
		}
	},

	clear(): void {
		try {
			localStorage.clear();
		} catch {
			// Unavailable: nothing to clear.
		}
	},
};

function read(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}

function write(key: string, value: string): void {
	try {
		localStorage.setItem(key, value);
	} catch {
		// Unavailable or full: the page works from memory.
	}
}
