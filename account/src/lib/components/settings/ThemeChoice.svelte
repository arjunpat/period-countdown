<!-- The tab for choosing a theme. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { catalog } from '../../catalog.svelte.ts';
	import type { Settings } from '../../settings.svelte.ts';
	import ThemePreview from './ThemePreview.svelte';

	let { settings }: { settings: Settings } = $props();

	onMount(() => {
		catalog.loadThemes();
	});
</script>

<div class="tab">
	<br />
	<ThemePreview theme={catalog.themes[settings.theme]} />
	<br />
	<select bind:value={settings.theme}>
		{#each catalog.themes as theme, index (index)}
			<option value={index}>{theme.n}</option>
		{/each}
	</select>
	<br /><br />
	<a
		href="https://docs.google.com/forms/d/e/1FAIpQLSd4Uf1aRuWsvvFAn4gQKQwP3P4JpiGoDFrEMwzjhti9X55wDQ/viewform?usp=sf_link"
		target="_blank"
	>
		Request a theme
	</a>
</div>

<style>
	.tab {
		padding: 20px;
	}

	select {
		display: block;
		background: #eaeaea;
		color: #000;
		border: none;
		border-radius: 0;
		padding: 2px 15px 2px 10px;
		cursor: pointer;
		width: 250px;
		height: 30px;
		font-size: 20px;
		outline: 0;
		margin: auto;
	}

	a {
		float: right;
	}

	@media only screen and (max-width: 500px) {
		.tab {
			padding: 10px;
			padding-top: 20px;
		}
	}
</style>
