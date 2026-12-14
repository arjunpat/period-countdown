<!--
	The bottom-left corner: today's classes, the day and the event in progress,
	and the time left.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { countdown } from '../lib/app.svelte';
	import { homeOrigin, isExtension } from '../lib/env';
	import { openLink } from '../lib/links';
	import { prefs } from '../lib/prefs.svelte';
	import { pressable } from '../lib/pressable';
	import UpcomingClasses from './UpcomingClasses.svelte';

	let status: HTMLElement | undefined;
	let timeLeft: HTMLElement | undefined;
	let sizes = $state.raw<{ padding?: string; status?: string; timeLeft?: string }>({});

	const shown = $derived(countdown.shown);
	/** In the extension, the class in progress opens its meeting link. */
	const link = $derived(isExtension && shown ? prefs.rooms[shown.period]?.url : undefined);

	/** What the status line says; it changes as an event ends. */
	const statusText = $derived(shown && `${shown.dayType} ${shown.name}`);

	// The text is sized to fit the window when the countdown starts, when an
	// event ends or the period is renamed, and when the window is resized; not
	// as the time left counts down, which would make it jump.
	$effect(() => {
		if (countdown.starts > 0 && statusText) untrack(fit);
	});

	function fit(): void {
		sizes = measure(window.innerWidth);
	}

	function measure(width: number) {
		const statusLength = status?.innerText.length ?? 0;
		const timeLeftLength = timeLeft?.innerText.length ?? 0;
		if (isExtension) {
			return {
				status: px(Math.min(50, width / statusLength / 0.6)),
				timeLeft: px(Math.min(120, width / (timeLeftLength - 2))),
			};
		}
		return {
			padding: px(Math.min(50, width / 22)),
			status: px(Math.min(55, width / 16)),
			timeLeft: px(
				width > 450
					? Math.min(170, width / (timeLeftLength - 3))
					: Math.min(120, width / (timeLeftLength - 2)),
			),
		};
	}

	function px(n: number): string {
		return `${n}px`;
	}
</script>

<svelte:window onresize={fit} />

<div class="corner" style:padding={sizes.padding}>
	{#if !isExtension && shown}
		<UpcomingClasses classes={countdown.upcoming} />
	{/if}
	<span class="status" bind:this={status} style:font-size={sizes.status}>
		<span class="day-type" {@attach isExtension && pressable(() => openLink(homeOrigin))}>
			{shown?.dayType}
		</span>
		&nbsp;&#x25B8;&nbsp;
		{#key shown?.name}<span
				class="period"
				class:link
				{@attach link ? pressable(() => openLink(link)) : undefined}
			>
				{shown?.name}
			</span>{/key}
	</span>
	<span class="time-left" bind:this={timeLeft} style:font-size={sizes.timeLeft}>
		{shown?.timeLeft}
	</span>
</div>

<style>
	.corner {
		bottom: 0;
		left: 0;
		position: fixed;
		padding: 50px;
		user-select: none;
	}

	.status {
		font-size: 50px;
		padding-left: 15px;
		font-family: 'Product Sans';
	}

	.day-type {
		font-family: 'Product Sans';
	}

	.period {
		font-family: 'Product Sans';
		display: inline-block;
		animation: 0.6s new-period;
	}

	.link {
		border-bottom: 2px solid #fccb0b;
		cursor: pointer;
	}

	.time-left {
		font-size: 230px;
		display: block;
	}

	@keyframes new-period {
		from {
			opacity: 0;
			transform: translate3d(0, 100%, 0);
		}
		to {
			opacity: 1;
			transform: translate3d(0, 0, 0);
		}
	}

	/* The extension's popup. */
	@media only screen and (width: 400px) and (height: 400px) {
		.time-left {
			font-size: 20vw;
		}

		.corner {
			padding: 12px;
		}

		.status {
			padding-left: 6px;
		}
	}
</style>
