/** What went wrong, when the site can't go on. The layout shows it in place of the page. */

export type Reason =
	/** Google's sign-in didn't work. */
	| 'sign-in'
	/** The API couldn't be reached, or failed. */
	| 'error';

class Failure {
	reason = $state.raw<Reason>();

	/** Stops the site, saying why. */
	report(reason: Reason = 'error'): void {
		this.reason ??= reason;
	}
}

export const failure = new Failure();
