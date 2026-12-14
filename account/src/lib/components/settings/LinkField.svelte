<!-- A period's meeting link. -->
<script lang="ts">
	import { isValidLink, type Settings } from '../../settings.svelte.ts';

	let { settings, period }: { settings: Settings; period: string } = $props();

	const id = $props.id();
	const url = $derived(settings.links[period] ?? '');
</script>

<div class="material-input-group">
	<input
		{id}
		maxlength="500"
		autocomplete="off"
		class="material-input"
		class:has-value={url !== ''}
		bind:value={() => url, (value) => settings.setLink(period, value)}
	/>
	<label for={id}>{period} URL</label>
	{#if !isValidLink(url)}
		<div class="invalid">Invalid URL</div>
	{/if}
</div>

<style>
	.invalid {
		font-size: 10px;
		color: red;
		margin-top: 5px;
	}
</style>
