// The cringier, the better.
const encouragements = [
	'Did you turn in your homework?',
	'Go give your teacher a hug!',
	'Grab your things!',
	'Whew!',
	'Finally!!',
	'Prepare to blast',
	'Gone so soon?',
	"It'll be hard to say goodbye",
	'Your partner will miss you',
	'Farewell',
	'Bye Felicia',
	'Give a care, push in your chair!',
	'Too cool for class?',
	"Promise you'll come back?",
];

/**
 * Notifies the user when five minutes are left of an event, if they allowed
 * notifications.
 *
 * It fires when the time left goes from over five minutes to at most five,
 * rather than at exactly 5:00: browsers update background tabs as rarely as
 * once a minute, and that would usually miss the moment.
 */
export class FiveMinuteWarning {
	#end = 0;
	#secondsLeft = 0;

	/** Called on every update of the countdown. */
	update(end: number, secondsLeft: number, name: string): void {
		const crossed = end === this.#end && this.#secondsLeft > 300 && secondsLeft <= 300;
		this.#end = end;
		this.#secondsLeft = secondsLeft;
		// Past a minute late, as after the device slept, the message would be wrong.
		if (crossed && secondsLeft > 240) notify(name);
	}
}

function notify(name: string): void {
	if (!('Notification' in window) || Notification.permission !== 'granted') return;
	const body =
		Math.random() < 0.4
			? encouragements[Math.floor(Math.random() * encouragements.length)]
			: undefined;
	try {
		new Notification(`5 min left of '${name}'`, { icon: '/img/1024.png', body });
	} catch {
		// Chrome on Android shows notifications only from service workers.
	}
}
