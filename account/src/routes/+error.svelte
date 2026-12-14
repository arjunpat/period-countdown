<!-- A path that isn't a page, which sends the user to settings after a while. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Failure from '#lib/components/Failure.svelte';
	import Notice from '#lib/components/Notice.svelte';

	let seconds = $state(10);

	$effect(() => {
		if (page.status !== 404) return;
		const timer = setInterval(() => {
			seconds -= 1;
			if (seconds === 0) void goto(resolve('/settings'));
		}, 1000);
		return () => {
			clearInterval(timer);
		};
	});
</script>

{#if page.status === 404}
	<Notice heading="Bro. This is not a page." width="85%">
		Don't worry. We'll send you back to the settings page in {seconds}
		{seconds === 1 ? 'second' : 'seconds'}.
	</Notice>
{:else}
	<Failure reason="error" />
{/if}
