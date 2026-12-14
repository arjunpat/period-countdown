<!-- A dialog in the middle of the page, over a dimmed background. -->
<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import { pressable } from '../lib/pressable';

	interface Props {
		title: string;
		open: boolean;
		onclose: () => void;
		children: Snippet;
	}

	let { title, open, onclose, children }: Props = $props();

	/** It slides in from above, and fades out. */
	let phase = $state<'closed' | 'opening' | 'open' | 'closing'>('closed');

	$effect(() => {
		if (open) {
			phase = 'opening';
			const timer = setTimeout(() => (phase = 'open'), 20);
			return () => clearTimeout(timer);
		}
		if (untrack(() => phase) === 'closed') return;
		phase = 'closing';
		const timer = setTimeout(() => (phase = 'closed'), 400);
		return () => clearTimeout(timer);
	});
</script>

<div
	class="modal"
	role="dialog"
	aria-label={title}
	class:shown={phase !== 'closed'}
	class:in-place={phase === 'open' || phase === 'closing'}
	class:fading={phase === 'closing'}
>
	<div class="title"><span>{title}</span></div>
	<div class="body">{@render children()}</div>
	<div class="footer">
		<!-- A link in looks, a button in function: `pressable` gives it the role. -->
		<!-- svelte-ignore a11y_missing_attribute -->
		<a {@attach pressable(onclose)}>Close</a>
	</div>
</div>

<style>
	.modal {
		position: fixed;
		left: 50%;
		top: 50%;
		z-index: 50;
		width: 350px;
		max-width: 100%;
		margin: -200px 0 0 -175px;
		border-radius: 22px;
		overflow: hidden;
		background: #f7f7f7;
		box-shadow: 0 0 300vh 300vh rgba(0, 0, 0, 0.6);
		transform: translateY(-500px);
		transition:
			opacity 0.4s ease,
			transform 0.2s ease;
		display: none;
	}

	.shown {
		display: block;
	}

	.in-place {
		transform: translateY(0);
	}

	.fading {
		opacity: 0;
	}

	.title {
		padding: 20px 20px 8px 20px;
	}

	.title > span {
		font-weight: bold;
		font-size: 32px;
		font-family: 'Product Sans', 'Roboto', sans-serif;
	}

	.body {
		padding: 8px 20px 16px 20px;
	}

	.footer {
		background: #d2d2d2;
		padding: 16px 28px 24px 28px;
	}

	@media (max-width: 375px) {
		.modal {
			width: 300px;
			margin: -200px 0 0 -150px;
		}
	}
</style>
