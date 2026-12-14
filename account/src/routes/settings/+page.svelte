<script lang="ts">
	import ClassNames from '#lib/components/settings/ClassNames.svelte';
	import MeetingLinks from '#lib/components/settings/MeetingLinks.svelte';
	import SaveButton from '#lib/components/settings/SaveButton.svelte';
	import SchoolChoice from '#lib/components/settings/SchoolChoice.svelte';
	import ThemeChoice from '#lib/components/settings/ThemeChoice.svelte';
	import { entrance } from '#lib/entrance.ts';
	import { session } from '#lib/session.svelte.ts';

	const tabs = {
		names: 'Class Names',
		links: 'Meeting Links',
		school: 'School',
		theme: 'Theme',
	};
	type Tab = keyof typeof tabs;

	let tab = $state<Tab>('names');

	const tabEntrance = entrance({ opacity: 0, transform: 'translateX(20px)' });
</script>

<svelte:head>
	<title>settings - periods.io</title>
</svelte:head>

<div class="page">
	<span class="title">Settings</span>
	{#if session.settings}
		{@const settings = session.settings}
		<div>
			<div class="settings">
				<div class="tabs" role="tablist">
					{#each Object.entries(tabs) as [name, label] (name)}
						<button
							type="button"
							role="tab"
							aria-selected={tab === name}
							onclick={() => {
								tab = name as Tab;
							}}
						>
							{label}
						</button>
					{/each}
				</div>

				<div class="tab">
					{#key tab}
						<div {@attach tabEntrance}>
							{#if tab === 'names'}
								<ClassNames {settings} />
							{:else if tab === 'links'}
								<MeetingLinks {settings} />
							{:else if tab === 'school'}
								<SchoolChoice {settings} />
							{:else}
								<ThemeChoice {settings} />
							{/if}
						</div>
					{/key}
				</div>
			</div>
			<br /><br />
			<SaveButton
				{settings}
				onInvalidLinks={() => {
					tab = 'links';
				}}
			/>
		</div>
	{:else}
		<div class="loading">
			<div class="loader"></div>
		</div>
	{/if}
	<p class="contact">
		Report bugs and ideas to <a href="mailto:help@periods.io">help@periods.io</a>
	</p>
</div>

<style>
	.page {
		padding: 20px;
	}

	.settings {
		margin: 0 auto;
		margin-top: 34px;
		padding: 12px 16px;
		border-radius: 10px;
		width: 70%;
		box-shadow: 1px 1px 7px 1px rgba(0, 0, 0, 0.17);
		max-width: 800px;
	}

	.tabs {
		display: flex;
		border-bottom: 3px solid #f17600;
	}

	.tabs > button {
		all: unset;
		/* As a flex container, a button keeps its label at the top, as a block does. */
		display: flex;
		font-family: 'Product Sans';
		font-size: 30px;
		font-weight: normal;
		padding: 6px 18px;
		color: grey;
		cursor: pointer;
		transition: all 250ms ease;
		user-select: none;
	}

	.tabs > button:first-child {
		padding-left: 0;
	}

	.tabs > button:hover {
		color: #444;
	}

	.tabs > button[aria-selected='true'] {
		color: #f17600;
		font-weight: bold;
	}

	.tabs > button:focus-visible {
		outline: revert;
	}

	.loading {
		display: flex;
		height: 50vh;
		width: 100%;
		justify-content: center;
		align-items: center;
	}

	.contact {
		text-align: right;
	}

	@media only screen and (max-width: 500px) {
		.page {
			padding: 0;
		}

		.tab {
			border: none;
			border-top: 2px solid #f17600;
			border-radius: 0;
		}

		.settings {
			width: 90%;
			margin-top: 20px;
			box-shadow: none;
		}

		.tabs {
			border-width: 2px;
		}

		.tabs > button {
			font-size: 20px;
		}
	}
</style>
