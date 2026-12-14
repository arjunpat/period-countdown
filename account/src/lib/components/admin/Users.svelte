<!-- Users, with what they chose in settings. -->
<script lang="ts">
	import type { User } from '../../admin/api.ts';
	import Text from './Text.svelte';

	let { title, users }: { title: string; users: User[] } = $props();
</script>

<div>
	<h1>{title}</h1>
	{#each users as user (user.email)}
		<div class="user">
			<div class="row">
				<!-- No referrer: Google's image server refuses requests from some pages, such as localhost. -->
				<img src={user.profile_pic} alt="" referrerpolicy="no-referrer" />
				<div class="details">
					<div>
						<span>
							{user.first_name}
							{user.last_name} — {user.email} — {new Date(user.time ?? 0).toLocaleString()}
						</span>
					</div>
					<br />
					<span>School: {user.school || 'null'}</span><br />
					<span>Theme: {user.theme || 'null'}</span><br />
					<Text text={user.period_names} />
				</div>
			</div>
		</div>
	{/each}
</div>

<style>
	h1 {
		font-weight: bold;
		font-size: 50px;
	}

	.user {
		border-top: 1px solid #ccc;
		padding: 10px;
		margin: 10px;
		padding-bottom: 5px;
	}

	.row {
		display: flex;
	}

	img {
		height: 90px;
	}

	.details {
		margin-left: 14px;
	}

	.details > :global(code) {
		font-family: monospace;
	}
</style>
