<script lang="ts">
	import { IconAlertCircle, IconCheck, IconInfoCircle, IconX } from '@tabler/icons-svelte';

	type ToastTone = 'info' | 'warning' | 'success' | 'error';

	interface Props {
		open?: boolean;
		title?: string;
		message?: string;
		tone?: ToastTone;
		timestamp?: Date | string | null;
		duration?: number;
		onClose?: () => void;
	}

	let {
		open = $bindable(true),
		title = 'Información',
		message = '',
		tone = 'info',
		timestamp = null,
		duration = 0,
		onClose = () => {}
	}: Props = $props();

	const toneClasses: Record<ToastTone, string> = {
		info: 'border-sky-500/25 bg-sky-500/10 text-sky-300',
		warning: 'border-amber-500/25 bg-amber-500/10 text-amber-300',
		success: 'border-emerald-500/25 bg-emerald-500/10 text-emerald-300',
		error: 'border-rose-500/25 bg-rose-500/10 text-rose-300'
	};

	const toastClass = $derived(
		`fixed right-2 bottom-8 z-50 flex w-88 max-w-[92vw] items-start gap-2.5 rounded-lg border border-brand-border bg-brand-bg-primary p-3 font-sans shadow-2xl backdrop-blur-md transition-all ${toneClasses[tone]}`
	);

	const iconToneClasses: Record<ToastTone, string> = {
		info: 'text-sky-400',
		warning: 'text-amber-400',
		success: 'text-emerald-400',
		error: 'text-rose-400'
	};

	function formatTimestamp(value: Date | string | null): string {
		if (!value) return '';
		const date = value instanceof Date ? value : new Date(value);
		if (Number.isNaN(date.getTime())) return '';
		return date.toLocaleTimeString('es-PE', { hour12: false });
	}

	function handleClose() {
		open = false;
		onClose();
	}

	$effect(() => {
		if (!open || !duration || duration <= 0) return;
		const timer = setTimeout(() => {
			open = false;
			onClose();
		}, duration);

		return () => clearTimeout(timer);
	});
</script>

{#if open}
	<div class={toastClass} role="status" aria-live="polite">
		<div class="mt-0.5 shrink-0">
			{#if tone === 'error'}
				<IconAlertCircle class={`size-4.5 ${iconToneClasses.error}`} />
			{:else if tone === 'warning'}
				<IconAlertCircle class={`size-4.5 ${iconToneClasses.warning}`} />
			{:else if tone === 'success'}
				<IconCheck class={`size-4.5 ${iconToneClasses.success}`} />
			{:else}
				<IconInfoCircle class={`size-4.5 ${iconToneClasses.info}`} />
			{/if}
		</div>

		<div class="min-w-0 flex-1 space-y-1">
			<div class="flex items-center justify-between gap-1">
				<span class="text-[11px] font-bold tracking-wider text-brand-text-primary uppercase">
					{title}
				</span>
				{#if timestamp}
					<span class="font-mono text-[10px] text-brand-text-secondary">
						{formatTimestamp(timestamp)}
					</span>
				{/if}
			</div>
			<p class="text-xs leading-snug text-brand-text-primary">{message}</p>
		</div>

		<button
			type="button"
			onclick={handleClose}
			class="cursor-pointer rounded p-1 text-brand-text-secondary transition-colors hover:bg-brand-bg-hover hover:text-brand-text-primary"
			aria-label="Cerrar notificación"
		>
			<IconX class="size-3.5" />
		</button>
	</div>
{/if}
