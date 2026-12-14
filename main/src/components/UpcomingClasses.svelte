<!-- The table of today's remaining classes, above the countdown. -->
<script lang="ts">
	import type { UpcomingClass } from '../lib/upcoming';

	let { classes }: { classes: UpcomingClass[] } = $props();
</script>

<div class="upcoming">
	<span class="heading">Upcoming Periods</span>
	<table>
		<tbody>
			{#each classes as { start, name, url, time } (start)}
				<tr>
					<!-- One text node before the link, as the browser lays it out a hair differently otherwise. -->
					<td>
						{#if url}{name} (<a href={url} target="_blank">Join</a>){:else}{name}{/if}
					</td>
					<td>{time}</td>
				</tr>
			{:else}
				<tr><td class="none" colspan="2">No more classes today</td></tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.upcoming {
		position: absolute;
		bottom: 95%;
		z-index: 10;
		width: 350px;
		padding: 20px;
		border-radius: 8px;
		background: #ffffffee;
		box-shadow: 1px 1px 7px 1px rgba(0, 0, 0, 0.17);
		white-space: nowrap;
	}

	.heading {
		display: block;
		text-align: center;
		color: black;
		font-weight: bold;
		font-size: 30px;
	}

	table {
		margin: 20px auto 0;
	}

	td {
		padding: 12px;
		font-size: 15px;
		color: #000;
	}

	.none {
		padding: 0;
		font-size: inherit;
		font-style: italic;
	}
</style>
