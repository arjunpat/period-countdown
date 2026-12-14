import { untrack } from 'svelte';
import { version } from '../../package.json';
import { analytics } from './analytics';
import { api } from './api';
import { syncClock } from './clock';
import { Countdown } from './countdown.svelte';
import { isExtension } from './env';
import { report } from './errors';
import { prefs } from './prefs.svelte';
import { hidePreloader } from './preloader';
import { freePeriods } from './schedule';
import { fetchSchoolData, sameSchoolData, savedSchoolData, type SchoolData } from './school';
import { storage } from './storage';

export const countdown = new Countdown();

/** The dialog and the message at the bottom of the page, when they are open. */
export const overlays = new (class {
	modal = $state<'notifications'>();
	toast = $state<'extension'>();
})();

/** Starts everything the page does, apart from drawing it. */
export function start(): void {
	syncClock();
	followSchool();
	void syncAccount();

	analytics.set('version', version);
	analytics.set('pathname', location.pathname);
	addEventListener('beforeunload', () => analytics.leaving());

	suggestExtension();
	suggestNotifications();
	removeServiceWorkers();
	greet();
}

/** The data the countdown runs on. */
let running: SchoolData | undefined;

/** Runs the countdown on the user's school, starting over when it or their free periods change. */
function followSchool(): void {
	let last = '';
	$effect.root(() => {
		$effect(() => {
			const school = prefs.school;
			const free = freePeriods(prefs.periodNames);
			const key = JSON.stringify([school, free && [...free].sort()]);
			if (key === last) return;
			last = key;
			untrack(() => load(school));
		});
	});
}

let loading = 0;

function load(id: string): void {
	const request = ++loading;
	if (running?.id === id) {
		run(running);
		return;
	}

	// Start at once with the data kept from the last visit, and check for changes.
	const saved = savedSchoolData(id);
	if (saved) run(saved, { instantly: true });
	void refresh(id, request, saved);
}

/** Fetches the school's data and runs on it if it changed; retries until it gets it, if there's nothing to show. */
async function refresh(id: string, request: number, shown: SchoolData | undefined): Promise<void> {
	for (let attempt = 0; ; attempt++) {
		try {
			const data = await fetchSchoolData(id);
			if (request === loading && !(shown && sameSchoolData(data, shown))) run(data);
			return;
		} catch (error) {
			if (request !== loading || shown) return;
			if (attempt === 0) report(error, 'school');
			// Wait for the network (as after waking a laptop), up to half a minute.
			await new Promise((resolve) => setTimeout(resolve, Math.min(30e3, 2e3 * 2 ** attempt)));
		}
	}
}

function run(data: SchoolData, { instantly = false } = {}): void {
	running = data;
	countdown.start(data);
	hidePreloader({ instantly });
}

/** Gets the settings of the account the device is signed in to, registering the device if it's new. */
async function syncAccount(): Promise<void> {
	try {
		if (!document.cookie.includes('periods_io')) {
			storage.clear();
			await api.init();
		}
		const result = await api.account();
		if (result.success) {
			prefs.setAccount(result.data);
			analytics.set('user_theme', prefs.theme.theme);
		} else if (storage.has('prefs')) {
			// Signed out elsewhere: forget the account's settings.
			storage.remove('prefs');
			location.reload();
			return;
		}
		analytics.set('school', prefs.school);
	} catch (error) {
		report(error, 'account');
	}
}

function suggestExtension(): void {
	if (isExtension) {
		storage.set('extensionInstalled');
		return;
	}
	const { chrome } = window as { chrome?: unknown };
	if (chrome && !storage.has('extensionInstalled')) {
		setTimeout(() => (overlays.toast = 'extension'), 3000);
	}
}

/** Asks once whether to turn on notifications, and now and then again if the user ignored it. */
function suggestNotifications(): void {
	if (
		isExtension ||
		!('Notification' in window) ||
		Notification.permission !== 'default' ||
		(storage.has('askedAboutNotifications') && Math.random() >= 0.05)
	) {
		return;
	}
	setTimeout(() => {
		overlays.modal = 'notifications';
		storage.set('askedAboutNotifications');
	}, 10e3);
}

/** Removes the service workers that earlier versions of the site installed. */
function removeServiceWorkers(): void {
	if (!('serviceWorker' in navigator)) return;
	navigator.serviceWorker
		.getRegistrations()
		.then((registrations) => Promise.all(registrations.map((r) => r.unregister())))
		.catch(() => {
			// None to remove, or not allowed here.
		});
}

function greet(): void {
	const welcomes = [
		'Welcome',
		'欢迎',
		'स्वागत हे',
		'Bienvenido',
		'خوش آمدی',
		'Bienvenue',
		'желанный',
		'Bem vinda',
		'Benvenuto',
		'Gratus mihi venis',
		'Welkom',
		'ברוך הבא',
		'ようこそ',
	];
	const welcome = welcomes[Math.floor(Math.random() * welcomes.length)];
	console.log(
		`%c${welcome}`,
		"background: #fccb0b; color: #000; font-size: 34px; padding: 6px 20px; font-family: 'sans-serif'; border-radius: 4px;",
	);
	console.log('https://github.com/arjunpat/period-countdown');
}
