<script lang="ts">
	import { taxorNotify, type GlobalToast } from '$lib/core/notify';
	import { IconAlertCircle, IconCheck, IconInfoCircle, IconX } from '@tabler/icons-svelte';

	interface Props {
		toast: GlobalToast;
	}

	let { toast }: Props = $props();

	const toneClasses: Record<string, string> = {
		info: 'border-sky-500/25 bg-sky-500/10 text-sky-300',
		warning: 'border-amber-500/25 bg-amber-500/10 text-amber-300',
		success: 'border-emerald-500/25 bg-emerald-500/10 text-emerald-300',
		error: 'border-rose-500/25 bg-rose-500/10 text-rose-300'
	};

	const iconToneClasses: Record<string, string> = {
		info: 'text-sky-400',
		warning: 'text-amber-400',
		success: 'text-emerald-400',
		error: 'text-rose-400'
	};

	let toneClass = $derived(toneClasses[toast.tone] ?? toneClasses.info);
	let iconClass = $derived(iconToneClasses[toast.tone] ?? iconToneClasses.info);

	// Auto-dismiss si tiene duracion definida
	$effect(() => {
		if (!toast.duration || toast.duration <= 0) return;
		const timer = setTimeout(() => taxorNotify.dismiss(toast.id), toast.duration);
		return () => clearTimeout(timer);
	});
</script>

<div
	class="pointer-events-auto flex w-80 max-w-[92vw] items-start gap-2.5 rounded-lg border border-brand-border bg-brand-bg-primary p-3 font-sans shadow-2xl backdrop-blur-md transition-all {toneClass}"
>
	<div class="mt-0.5 shrink-0">
		{#if toast.tone === 'error' || toast.tone === 'warning'}
			<IconAlertCircle class="size-4.5 {iconClass}" />
		{:else if toast.tone === 'success'}
			<IconCheck class="size-4.5 {iconClass}" />
		{:else}
			<IconInfoCircle class="size-4.5 {iconClass}" />
		{/if}
	</div>

	<div class="min-w-0 flex-1 space-y-0.5">
		<p class="text-[11px] font-bold tracking-wider text-brand-text-primary uppercase">
			{toast.title}
		</p>
		<p class="text-xs leading-snug text-brand-text-primary">{toast.message}</p>
	</div>

	<button
		type="button"
		onclick={() => taxorNotify.dismiss(toast.id)}
		class="cursor-pointer rounded p-1 text-brand-text-secondary transition-colors hover:bg-brand-bg-hover hover:text-brand-text-primary"
		aria-label="Cerrar notificacion"
	>
		<IconX class="size-3.5" />
	</button>
</div>

