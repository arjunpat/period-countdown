<script lang="ts">
	import '../app.css';
	import { afterNavigate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import type { Snippet } from 'svelte';
	import { countPageView } from '#lib/analytics.ts';
	import Failure from '#lib/components/Failure.svelte';
	import { entrance } from '#lib/entrance.ts';
	import { homeUrl } from '#lib/env.ts';
	import { failure } from '#lib/failure.svelte.ts';
	import { session } from '#lib/session.svelte.ts';

	let { children }: { children: Snippet } = $props();

	const admin = $derived(session.account?.admin === true);
	const picture = $derived(session.account?.profile_pic);

	/** Whether a link leads to the page shown, or one below it. */
	function current(href: string): boolean {
		const path = page.url.pathname;
		return path === href || path.startsWith(`${href}/`);
	}

	afterNavigate(() => {
		countPageView();
	});

	const pageEntrance = entrance({ opacity: 0, transform: 'scale(0.97)' }, { inner: true });
</script>

<nav>
	<div>
		{#if admin}
			<a href={resolve('/admin/analytics')} class:current={current('/admin/analytics')}>
				Analytics
			</a>
			<a href={resolve('/admin/chart')} class:current={current('/admin/chart')}>Chart</a>
			<a href={resolve('/settings')} class:current={current('/settings')}>Settings</a>
		{:else}
			<a href={homeUrl} rel="external">Back to periods.io</a>
		{/if}
		<a href={resolve('/logout')} class:current={current('/logout')}>Logout</a>
	</div>
	{#if picture}
		<!-- No referrer: Google's image server refuses requests from some pages, such as localhost. -->
		<a class="picture" href={resolve('/profile')}>
			<img src={picture} alt="Your profile" referrerpolicy="no-referrer" />
		</a>
	{/if}
</nav>

{#key page.url.pathname}
	<!-- No box of its own, so that the page beside the floating nav is laid out, and scaled, as itself. -->
	<div class="view" {@attach pageEntrance}>
		{#if failure.reason}
			<Failure reason={failure.reason} />
		{:else}
			{@render children()}
		{/if}
	</div>
{/key}

<style>
	nav {
		float: right;
		margin: 50px;
		padding: 10px 10px 10px 5px;
		display: flex;
		border-radius: 10px;
	}

	nav > div {
		display: flex;
		align-items: center;
	}

	nav > div > a {
		text-decoration: none;
		color: #333;
		display: inline-block;
		padding: 12px 16px;
		border-radius: 6px;
		border: none;
		font-size: 20px;
	}

	nav > div > a:hover,
	nav > div > a.current {
		text-decoration: underline;
		text-decoration-color: #f17400;
	}

	nav > div > a.current {
		font-weight: bold;
	}

	.view {
		display: contents;
	}

	.picture {
		display: flex;
		padding: 0;
		border: none;
	}

	img {
		height: 60px;
		width: 60px;
		border-radius: 50%;
		margin-left: 10px;
		cursor: pointer;
		transition: 0.2s ease all;
		border: 2px solid #f17600;
	}

	@media only screen and (max-width: 500px) {
		nav {
			margin: 10px;
		}

		.picture {
			display: none;
		}
	}
</style>
