<script lang="ts">
	import type { Snippet } from 'svelte';
	import { fly } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import { IconX } from '@tabler/icons-svelte';

	interface Props {
		isOpen?: boolean;
		title?: string;
		tone?: 'info' | 'warning' | 'success' | 'danger';
		children?: Snippet;
		onClose?: () => void;
	}

	let {
		isOpen = $bindable(true),
		title = 'Información',
		tone = 'info',
		children,
		onClose = () => {}
	}: Props = $props();

	const toneClasses: Record<NonNullable<Props['tone']>, string> = {
		info: 'border-sky-500/30 bg-sky-500/10 text-sky-300',
		warning: 'border-amber-500/30 bg-amber-500/10 text-amber-300',
		success: 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300',
		danger: 'border-rose-500/30 bg-rose-500/10 text-rose-300'
	};

	function handleClose() {
		isOpen = false;
		onClose();
	}
</script>

{#if isOpen}
	<div
		transition:fly={{ y: 20, duration: 250, easing: cubicOut }}
		class="pointer-events-none fixed right-4 bottom-8 z-10 max-w-md"
	>
		<div
			class="pointer-events-auto rounded border px-3 py-2 shadow-2xl backdrop-blur-sm {toneClasses[
				tone
			]}"
			role="status"
			aria-live="polite"
		>
			<div class="flex items-start gap-3">
				<div class="min-w-0 flex-1">
					<p
						class="text-[11px] font-semibold tracking-[0.08em] text-brand-text-primary uppercase italic"
					>
						{title}
					</p>
					<div class="mt-1 text-sm leading-relaxed text-brand-text-primary/90">
						{@render children?.()}
					</div>
				</div>
				<button
					type="button"
					onclick={handleClose}
					class="mt-0.5 cursor-pointer rounded-full bg-red-500 p-1 text-white opacity-80 transition hover:bg-red-400"
					aria-label="Cerrar notificación"
				>
					<IconX size={14} />
				</button>
			</div>
		</div>
	</div>
{/if}
