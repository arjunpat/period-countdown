/** The signed-in user, and signing in as the site opens. */

import { api, type Account } from './api.ts';
import { failure } from './failure.svelte.ts';
import { signInUrl } from './google.ts';
import { Settings } from './settings.svelte.ts';

class Session {
	/** The account, once it is shown. */
	account = $state.raw<Account>();
	/** The settings being edited, which start as the account's. */
	settings = $state.raw<Settings>();

	/**
	 * Signs the device in with the token Google sent the user back with, if it
	 * did; then shows the account, or sends a user who isn't signed in to
	 * Google to sign in.
	 */
	async start(googleToken: string | undefined): Promise<void> {
		try {
			if (googleToken) {
				await api.init();
				const login = await api.login(googleToken);
				if (!login.success) {
					failure.report('sign-in');
					return;
				}
			}

			const result = await api.account();
			if (result.success) {
				const account = result.data;
				// A moment later, as the title's underline draws in.
				setTimeout(() => {
					this.account = account;
					this.settings = new Settings(account);
				}, 1500);
			} else if (result.error === 'server_error') {
				failure.report();
			} else {
				// Not signed in: 404 is a device no one has signed in on, and
				// bad_token_and_body a browser that has no device yet.
				// In place of this page, so that going back doesn't land here, to be sent on again.
				location.replace(signInUrl);
			}
		} catch {
			failure.report();
		}
	}
}

export const session = new Session();
