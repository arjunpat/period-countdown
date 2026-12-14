<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { onMount } from 'svelte';
	import {
		admin,
		describe,
		percent,
		round,
		today,
		withCommas,
		type Analytics,
	} from '#lib/admin/api.ts';
	import List from '#lib/components/admin/List.svelte';
	import Text from '#lib/components/admin/Text.svelte';
	import TimingStats from '#lib/components/admin/TimingStats.svelte';
	import Users from '#lib/components/admin/Users.svelte';
	import { session } from '#lib/session.svelte.ts';

	const tabs = {
		hits: 'Hits',
		devices: 'Devices',
		users: 'Users',
		events: 'Events',
		errors: 'Errors',
		timings: 'Timings',
		totals: 'Totals',
	};
	type Tab = keyof typeof tabs | 'unique_users';

	const { start, now } = today();
	let from = $state(start);
	let to = $state(now);
	let tab = $state<Tab>('hits');

	let loading = $state(false);
	let report = $state.raw<Analytics>();
	/** How long the report took to arrive, in ms. */
	let loadTime = $state(0);
	let problem = $state<string>();

	const theme = $derived(session.account?.theme);

	async function go(): Promise<void> {
		loading = true;
		problem = undefined;
		try {
			const { response, time } = await admin.analytics(
				new Date(from).getTime(),
				new Date(to).getTime(),
			);
			loadTime = round(time);
			if (response.success) {
				const data = response.data;
				data.errors.reverse();
				data.users.list.sort((a, b) => (b.time ?? 0) - (a.time ?? 0));
				report = data;
			} else {
				problem = describe(response.error);
			}
		} catch (error) {
			problem = describe(error);
		}
		loading = false;
	}

	onMount(() => {
		void go();
	});
</script>

<svelte:head>
	<title>analytics - periods.io</title>
</svelte:head>

<div class="page">
	<span class="title">Admin</span>
	<br /><br />
	<div class="range">
		<input type="text" bind:value={from} placeholder="From" />
		<input type="text" bind:value={to} placeholder="To" />
		<button onclick={go}>Go</button>
	</div>
	<br /><br />
	<div
		class="tabs"
		style:background={theme?.b ?? 'transparent'}
		style:color={theme?.t ?? '#000000'}
	>
		{#each Object.entries(tabs) as [name, label] (name)}
			<button
				onclick={() => {
					tab = name as Tab;
				}}
			>
				{label}
			</button>
		{/each}
	</div>
	{#if loading}
		<div>Loading</div>
	{:else if problem}
		<div>Couldn't load the report: {problem}</div>
	{:else if report}
		{@const { hits, devices, users, events, errors, totals } = report}
		<div class="report">
			<span>Analysis Time: {report.analysis_time}ms</span><br />
			<span>Load Time: {loadTime}ms</span><br /><br />

			{#if tab === 'hits'}
				<div class="tiles">
					<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
					<div class="link" onclick={() => goto(resolve('/admin/chart'))}>
						<h2>Hits</h2>
						<h1>{withCommas(hits.count)}</h1>
					</div>
					<div>
						<h2>Hits from users</h2>
						<h1>{withCommas(hits.hits_from_users)}</h1>
					</div>
					<div>
						<h2>Unique Devices</h2>
						<h1>{withCommas(hits.unique_devices)}</h1>
					</div>
					<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
					<div
						class="link"
						onclick={() => {
							tab = 'unique_users';
						}}
					>
						<h2>Unique Users</h2>
						<h1>{withCommas(hits.unique_users.length)}</h1>
					</div>
					<div>
						<h2>Max Hits By Device</h2>
						<h1>{withCommas(hits.top_devices[0]?.count ?? 0)}</h1>
					</div>
				</div>
				<br /><br />
				<div class="tiles">
					<List title="Versions" data={hits.version} total={hits.count} />
					<List title="Pathnames" data={hits.pathname} total={hits.count} />
					<List title="Schools" data={hits.school} total={hits.count} />
					<List title="Periods" data={hits.period} total={hits.count} />
					<List title="Period Names" data={hits.user_period} total={hits.count} />
					<List title="Themes" data={hits.user_theme} total={hits.count} />
					<List title="Referrers" data={hits.referrer} total={hits.count} />
					<List title="IP" data={hits.ip} total={hits.count} />
				</div>
			{:else if tab === 'devices'}
				<div class="tiles">
					<div>
						<h2>Created</h2>
						<h1>{withCommas(devices.count)}</h1>
					</div>
					<div>
						<h2>Registered</h2>
						<h1>{withCommas(devices.count_registered)}</h1>
					</div>
				</div>
				<br /><br />
				<div class="row">
					<List title="Platforms" data={devices.platform} total={devices.count} />
					<List title="Browsers" data={devices.browser} total={devices.count} />
				</div>
				<br /><br />
			{:else if tab === 'users'}
				<div class="tiles">
					<div>
						<h2>Created</h2>
						<h1>{withCommas(users.list.length)}</h1>
					</div>
				</div>
				<br /><br />
				<div class="row">
					<List title="Themes" data={users.theme} total={users.list.length} />
					<List title="Schools" data={users.school} total={users.list.length} />
				</div>
				<br /><br />
				<Users title="Users Added" users={users.list} />
			{:else if tab === 'events'}
				<div class="tiles">
					<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
					<div class="link" onclick={() => goto(resolve('/admin/chart'))}>
						<h2>Created</h2>
						<h1>{withCommas(events.count)}</h1>
					</div>
					<div>
						<h2>Update Preferences</h2>
						<h1>{withCommas(events.upt_pref)}</h1>
					</div>
					<div>
						<h2>Notifications On</h2>
						<h1>{withCommas(events.notif_on)}</h1>
					</div>
				</div>
			{:else if tab === 'errors'}
				<div class="tiles">
					<div>
						<h2>Created</h2>
						<h1>{withCommas(errors.length)}</h1>
					</div>
				</div>
				<div>
					{#each errors as error (error.db_id)}
						<div class="error">
							<div>
								<span>({error.db_id}) {new Date(error.time ?? 0).toLocaleString()}</span>
								<span class="device">{error.device_id}</span>
							</div>
							<br />
							<Text text={error.error} />
						</div>
					{/each}
				</div>
			{:else if tab === 'timings'}
				<div class="tiles">
					<TimingStats name="Dom Complete" timing={hits.dc} />
					<TimingStats name="DNS" timing={hits.dns} />
					<TimingStats name="Page Complete" timing={hits.pc} />
					<TimingStats name="Response Time" timing={hits.rt} />
					<TimingStats name="TTFB" timing={hits.ttfb} />
					<TimingStats name="TTI" timing={hits.tti} />
				</div>
			{:else if tab === 'totals'}
				<div class="tiles">
					<div>
						<h2>Hits</h2>
						<h1>{withCommas(totals.hits)}</h1>
					</div>
					<div>
						<h2>Total Devices</h2>
						<h1>{withCommas(totals.devices.count)}</h1>
					</div>
					<div>
						<h2>Users</h2>
						<h1>{withCommas(totals.users.count)}</h1>
					</div>
					<div>
						<h2>Events</h2>
						<h1>{withCommas(totals.events)}</h1>
					</div>
					<div>
						<h2>Errors</h2>
						<h1>{withCommas(totals.errors)}</h1>
					</div>
					<div>
						<h2 class="small">
							Reg Devices ({percent(totals.devices.registered, totals.devices.count)})
						</h2>
						<h1>{withCommas(totals.devices.registered)}</h1>
					</div>
				</div>
				<br /><br />
				<div class="row">
					<List title="Themes (u)" data={totals.users.theme} total={totals.users.count} />
					<List title="Schools (u)" data={totals.users.school} total={totals.users.count} />
					<List title="Platforms (d)" data={totals.devices.platform} total={totals.devices.count} />
					<List title="Browsers (d)" data={totals.devices.browser} total={totals.devices.count} />
				</div>
			{:else}
				<Users title="Unique Users" users={hits.unique_users} />
			{/if}
		</div>
	{/if}
</div>

<style>
	.page {
		padding: 20px;
	}

	.range {
		display: flex;
		justify-content: space-between;
	}

	input {
		outline: none;
		border: 2px solid #f17600;
		padding: 6px 14px;
		border-radius: 6px;
		width: 300px;
		margin-left: 10px;
	}

	.range button {
		border: 2px solid #f17600;
		padding: 10px;
		margin-left: 10px;
		outline: none;
		border-radius: 6px;
	}

	.tabs {
		border-radius: 5px;
		width: 60%;
		margin: 0 auto;
		display: flex;
		justify-content: space-around;
	}

	.tabs > button {
		all: unset;
		display: inline-block;
		cursor: pointer;
		padding: 10px;
	}

	.tabs > button:hover {
		text-decoration: underline;
	}

	.tabs > button:focus-visible {
		outline: revert;
	}

	.report {
		padding: 20px;
	}

	.row {
		display: flex;
	}

	.tiles {
		display: flex;
		flex-wrap: wrap;
	}

	/* The lists and timings in tiles are tiles too. */
	.tiles > :global(div) {
		width: 225px;
		border: 1px solid #ccc;
		padding: 10px;
		border-radius: 6px;
		margin: 10px;
		transition: all 200ms ease;
	}

	.tiles > :global(div:hover) {
		box-shadow: 2px 1px 6px 0 rgba(0, 0, 0, 0.15);
	}

	.link {
		cursor: pointer;
	}

	h1 {
		font-weight: bold;
		font-size: 50px;
	}

	h2.small {
		font-size: 20px;
	}

	.error {
		border: 1px solid #ccc;
		border-radius: 6px;
		padding: 10px;
		margin: 10px;
	}

	.device {
		float: right;
	}
</style>
