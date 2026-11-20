<script lang="ts">
	import { taxorNotify } from '$lib/core/notify';
	import ToastEntry from './ToastEntry.svelte';

	const toasts = $derived($taxorNotify);
</script>

<!-- Contenedor de toasts — esquina inferior derecha, apilados verticalmente -->
<div
	class="pointer-events-none fixed right-3 bottom-3 z-120 flex flex-col-reverse gap-2"
	aria-live="polite"
	role="status"
>
	{#each toasts as toast (toast.id)}
		<ToastEntry {toast} />
	{/each}
</div>
