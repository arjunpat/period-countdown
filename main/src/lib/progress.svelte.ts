/** How long the bar takes to glide to its next whole percent (ms). */
export const glideMs = 2000;

/**
 * How full the progress bar is. It glides from one whole percent to the next,
 * rather than creeping every second; it fills smoothly only through the first
 * and last percent of an event, where every bit is visible.
 */
export class Progress {
	/** The fraction filled, from 0 to 1, or the one being glided to. */
	value = $state(0);
	/** Whether the bar glides to `value`, rather than jumping to it. */
	gliding = $state(false);

	/** The fraction filled when the bar last came to rest. */
	#settled = 0;
	/** The fraction of the last glide, even if the bar has jumped since. */
	#glideTarget = 0;

	update(percentCompleted: number): void {
		if (this.gliding) return;

		const starting = percentCompleted < 1 && this.#settled <= 0.1;
		const ending = percentCompleted > 99 && this.#settled >= 0.99;
		if (starting || ending) {
			this.#settled = percentCompleted / 100;
			this.value = this.#settled;
			return;
		}

		const target = Math.floor(percentCompleted) / 100;
		if (target === this.#glideTarget) return;
		this.#glideTarget = target;
		this.value = target;
		this.gliding = true;
		setTimeout(() => {
			this.#settled = target;
			this.gliding = false;
		}, glideMs);
	}
}
