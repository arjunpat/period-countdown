<script lang="ts">
	import { onMount } from 'svelte';
	import Notice from '#lib/components/Notice.svelte';
	import { api } from '#lib/api.ts';
	import { failure } from '#lib/failure.svelte.ts';
	import { signInUrl } from '#lib/google.ts';

	onMount(() => {
		// After a moment, so the user sees what is happening. Once asked for, the
		// logout goes ahead even if the user leaves the page.
		setTimeout(() => {
			api.logout().then(
				() => {
					location.href = signInUrl;
				},
				() => {
					failure.report();
				},
			);
		}, 2000);
	});
</script>

<svelte:head>
	<title>logout - periods.io</title>
</svelte:head>

<Notice heading="You are being logged out.">Please wait...</Notice>
