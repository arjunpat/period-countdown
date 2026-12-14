<script module lang="ts">
	import {
		CategoryScale,
		Chart,
		Filler,
		Legend,
		LinearScale,
		LineController,
		LineElement,
		PointElement,
		Tooltip,
	} from 'chart.js';

	Chart.register(
		CategoryScale,
		Filler,
		Legend,
		LinearScale,
		LineController,
		LineElement,
		PointElement,
		Tooltip,
	);
</script>

<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import { admin, describe, round, today, type Table } from '#lib/admin/api.ts';

	/** Each table's line, in the legend's order; the first is drawn in front. */
	const series: { table: Table; color: string }[] = [
		{ table: 'hits', color: '241, 116, 0' },
		{ table: 'events', color: '0, 195, 195' },
		{ table: 'users', color: '0, 0, 255' },
	];

	const { start, now } = today();
	let from = $state(start);
	let to = $state(now);
	let buckets = $state('10');
	let shown = $state<Record<Table, boolean>>({ hits: true, events: false, users: false });

	/** How long the last answer took to arrive, and the server to count, in ms. */
	let loadTime = $state<number>();
	let countTime = $state<number>();
	let problem = $state<string>();

	let chart: Chart<'line', number[], string> | undefined;
	/** Answers by what was asked, for as long as the page is open. */
	// eslint-disable-next-line svelte/prefer-svelte-reactivity -- A cache, not state: nothing shows it.
	const answers = new Map<string, ReturnType<typeof admin.buckets>>();

	const draw: Attachment<HTMLCanvasElement> = (canvas) => {
		chart = new Chart(canvas, {
			type: 'line',
			data: {
				labels: [],
				datasets: series.map(({ table, color }) => ({
					label: table,
					data: [],
					fill: true,
					backgroundColor: `rgba(${color}, 0.4)`,
					borderColor: `rgba(${color}, 1)`,
					tension: 0.4,
				})),
			},
			options: {
				aspectRatio: 1.6,
				// Every line in front of every area.
				plugins: { filler: { drawTime: 'beforeDatasetsDraw' } },
			},
		});
		return () => {
			chart?.destroy();
		};
	};

	async function go(): Promise<void> {
		if (!chart) return;
		const range = { from: new Date(from).getTime() + 60_000, to: new Date(to).getTime() };
		const count = parseInt(buckets);
		if (isNaN(range.from) || isNaN(range.to)) {
			alert('NaN time');
			return;
		}

		problem = undefined;
		for (const dataset of chart.data.datasets) dataset.data = [];
		// Hits last, so that the times shown are theirs.
		for (const { table } of series.toReversed().filter(({ table }) => shown[table])) {
			const key = `${table} ${range.from} ${range.to} ${count}`;
			let answer = answers.get(key);
			if (!answer) {
				answer = admin.buckets(table, range.from, range.to, count);
				answers.set(key, answer);
			}

			try {
				const { response, time } = await answer;
				loadTime = round(time);
				if (!response.success) throw new Error(describe(response.error));
				countTime = response.data.analysis_time;
				const points = Object.entries(response.data.buckets)
					.map(([start, value]) => ({ start: parseInt(start), value }))
					.sort((a, b) => a.start - b.start);
				chart.data.labels = points.map(({ start }) => new Date(start).toLocaleString());
				const dataset = chart.data.datasets.find(({ label }) => label === table);
				if (dataset) dataset.data = points.map(({ value }) => value);
				chart.update();
			} catch (error) {
				answers.delete(key);
				problem = describe(error);
				return;
			}
		}
	}
</script>

<svelte:head>
	<title>chart - periods.io</title>
</svelte:head>

<div class="page">
	<span class="title">Chart</span>
	<br /><br />
	<div>
		{#each series as { table } (table)}<input
				type="checkbox"
				id={table}
				bind:checked={shown[table]}
			/><label for={table}>{table}</label>{/each}
	</div>
	<br />
	<div class="range">
		<input type="text" bind:value={from} placeholder="From" />
		<input type="text" bind:value={to} placeholder="To" />
		<input type="text" class="buckets" bind:value={buckets} placeholder="Buckets" />
		<button onclick={go}>Go</button>
	</div>
	<br />
	<span>Bucketing time: {countTime ?? ''}ms</span><br />
	<span>Analysis time: {loadTime ?? ''}ms</span>
	{#if problem}
		<br /><span>Couldn't load the chart: {problem}</span>
	{/if}

	<div class="chart">
		<canvas {@attach draw}></canvas>
	</div>
</div>

<style>
	.page {
		padding: 20px;
	}

	.range {
		display: flex;
	}

	input[type='text'] {
		outline: none;
		border: 2px solid #f17600;
		padding: 6px 14px;
		border-radius: 6px;
		width: 300px;
		margin-left: 10px;
	}

	input.buckets {
		width: 100px;
	}

	input[type='checkbox'] {
		margin-right: 10px;
	}

	label {
		margin-right: 20px;
	}

	button {
		border: 2px solid #f17600;
		padding: 10px;
		margin-left: 10px;
		outline: none;
		border-radius: 6px;
	}

	.chart {
		width: 80%;
	}
</style>
