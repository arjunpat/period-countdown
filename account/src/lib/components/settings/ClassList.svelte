<!-- The periods of the user's school, with a field for each, in two columns. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { Settings } from '../../settings.svelte.ts';

	let { settings, field }: { settings: Settings; field: Snippet<[period: string]> } = $props();

	// Loaded as the tab opens, and again when the school changes.
	$effect(() => {
		void settings.loadPeriods();
	});

	const columns = $derived.by(() => {
		const half = Math.ceil(settings.periods.length / 2);
		return [settings.periods.slice(0, half), settings.periods.slice(half)];
	});
</script>

<div class="columns">
	{#each columns as column, index (index)}
		<div class="column">
			{#each column as period (period)}
				{@render field(period)}
			{/each}
		</div>
	{/each}
</div>

<style>
	.columns {
		display: flex;
		margin: 0 auto;
	}

	.column {
		padding: 0 24px;
		flex: 1;
	}

	@media only screen and (max-width: 500px) {
		.columns {
			display: block;
		}

		.column {
			padding: 0 10px;
		}
	}
</style>
