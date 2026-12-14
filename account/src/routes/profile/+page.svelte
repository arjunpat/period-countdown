<script lang="ts">
	import { session } from '#lib/session.svelte.ts';

	const account = $derived(session.account);
</script>

<svelte:head>
	<title>profile - periods.io</title>
</svelte:head>

<div class="page">
	<span class="title">Profile</span>
	<div class="details">
		<h1>Hi {account?.first_name},</h1>
		<br />
		<p>We don't store much personal information about you, but here is what we have:</p>
		<p>first name: {account?.first_name}</p>
		<p>last name: {account?.last_name}</p>
		<p>email: {account?.email}</p>
	</div>
</div>

<style>
	.page {
		padding: 20px;
	}

	.details {
		padding: 40px;
	}

	h1 {
		font-weight: bold;
	}

	p {
		font-size: 20px;
	}
</style>
