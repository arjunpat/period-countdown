<!--
	The page's background: the theme's colors, with the part of the event that
	is over shaded from the left.

	It is drawn on a canvas, which shades the pixel the edge falls within in
	part, so that the edge moves smoothly even across a narrow window. A
	transformed element would round it to whole pixels, and blur it when narrow.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import type { Progress } from '../lib/progress.svelte';
	import { glideMs } from '../lib/progress.svelte';

	interface Props {
		progress: Progress;
		/** CSS background of the page. */
		background: string;
		/** CSS color of the part that is over. */
		completed: string;
		onclick?: () => void;
	}

	let { progress, background, completed, onclick }: Props = $props();

	let canvas: HTMLCanvasElement;
	let width = $state(0);
	let height = $state(0);
	let pixelRatio = $state(1);

	/** The fraction drawn last, which a glide starts from. */
	let drawn = 0;

	function draw(fraction: number): void {
		const context = canvas.getContext('2d');
		if (!context) return;
		context.clearRect(0, 0, width, height);
		context.fillStyle = completed;
		context.fillRect(0, 0, fraction * width, height);
		drawn = fraction;
	}

	// Give the canvas a pixel for each of the screen's, and draw it again, as
	// resizing clears it; draw it again too when the colors change.
	$effect(() => {
		canvas.width = width * pixelRatio;
		canvas.height = height * pixelRatio;
		canvas.getContext('2d')?.scale(pixelRatio, pixelRatio);
		draw(drawn);
	});

	// Jump to the fraction, or glide to it, easing in and out.
	$effect(() => {
		const to = progress.value;
		if (!progress.gliding) {
			untrack(() => draw(to));
			return;
		}
		const from = drawn;
		const start = performance.now();
		let frame = requestAnimationFrame(function step() {
			const t = Math.min(1, (performance.now() - start) / glideMs);
			draw(from + ((to - from) * (1 - Math.cos(Math.PI * t))) / 2);
			if (t < 1) frame = requestAnimationFrame(step);
		});
		return () => cancelAnimationFrame(frame);
	});
</script>

<svelte:window
	bind:innerWidth={width}
	bind:innerHeight={height}
	bind:devicePixelRatio={pixelRatio}
/>

<!-- In the extension, the day's name opens the site too, and it can be focused. -->
<canvas
	bind:this={canvas}
	style:width="{width}px"
	style:height="{height}px"
	style:background
	{onclick}
></canvas>

<style>
	canvas {
		position: absolute;
	}
</style>
