<!-- The tab for choosing a school. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { catalog } from '../../catalog.svelte.ts';
	import type { Settings } from '../../settings.svelte.ts';

	let { settings }: { settings: Settings } = $props();

	const requestUrl =
		'https://docs.google.com/forms/d/e/1FAIpQLSfx5M5IXoaqotrffX4yU1YEBwVl8X7xyPqMpsdBCULY7na4aw/viewform';
	/** How to add a school's schedule to the repository. */
	const guideUrl = 'https://github.com/arjunpat/period-countdown/blob/main/timing-data/README.md';

	onMount(() => {
		catalog.loadSchools();
	});
</script>

<div class="tab">
	<span>Your school is how we determine which schedule to use.</span>
	<br /><br />
	<select bind:value={settings.school}>
		{#each catalog.schools as school (school.id)}
			<option value={school.id}>{school.n}</option>
		{/each}
	</select>
	<br /><br />
	<div class="question">Is your school not listed as an option?</div>
	<div class="answers">
		<div>
			1. <a href={requestUrl} target="_blank">Request your school</a>
			<span class="or">OR</span>
		</div>
		<br />
		<div>
			2. <a href={guideUrl} target="_blank">Add your school yourself</a> (requires basic coding experience)
		</div>
	</div>
	<div class="space"></div>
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
		margin: 0;
		width: 250px;
		height: 30px;
		font-size: 16px;
		outline: 0;
	}

	.question {
		font-weight: bold;
	}

	.answers {
		margin-left: 10px;
		margin-top: 6px;
	}

	.or {
		font-style: italic;
	}

	.space {
		height: 250px;
	}

	@media only screen and (max-width: 500px) {
		.tab {
			padding: 10px;
			padding-top: 20px;
		}
	}
</style>
