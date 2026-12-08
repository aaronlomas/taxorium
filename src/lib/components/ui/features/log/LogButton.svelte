<script lang="ts">
	import { IconWindowMaximize, IconWindowMinimize } from '@tabler/icons-svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';

	interface Props {
		isOpen: boolean;
	}

	let { isOpen = $bindable() }: Props = $props();
</script>

<Hint text={isOpen ? 'Minimizar log' : 'Ver log completo'} side="top" align="center">
	<button
		type="button"
		onclick={() => (isOpen = !isOpen)}
		aria-label={isOpen ? 'Minimizar log' : 'Ver log completo'}
		class="flex cursor-pointer items-center text-brand-text-secondary hover:text-brand-text-primary"
	>
		{#if isOpen}
			<IconWindowMinimize size={16} />
		{:else}
			<IconWindowMaximize size={16} />
		{/if}
	</button>
</Hint>
