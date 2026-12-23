<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import { taxoLog, type LogEntry } from '$lib/features/taxoLog';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import Sandbox from './sandbox/Sandbox.svelte';
	import { ChatPanel } from '$lib/components/ui/features/chat';

	interface Props {
		isOpen: boolean;
	}

	let { isOpen = $bindable() }: Props = $props();
	let listaLog: HTMLDivElement | undefined = $state();
	let view = $state<'eventos' | 'sandbox' | 'chat'>('eventos');
	let esVendedor = $derived(Boolean($sellerAuth));

	const levelClass: Record<LogEntry['level'], string> = {
		error: 'text-brand-text-error',
		warn: 'text-brand-text-warning',
		info: 'text-brand-text-info'
	};

	const levelLabel: Record<LogEntry['level'], string> = {
		error: 'ERR',
		warn: 'WARN',
		info: 'INFO'
	};

	const layerLabel: Record<LogEntry['layer'], string> = {
		rust_core: 'core',
		svelte_ui: 'ui',
		tauri_ipc: 'ipc'
	};

	function fmt(d: Date) {
		return d.toLocaleTimeString('es-PE', { hour12: false });
	}

	$effect(() => {
		const total = $taxoLog.length;
		if (total >= 0 && isOpen && view === 'eventos' && listaLog) {
			listaLog.scrollTop = listaLog.scrollHeight;
		}
	});

	$effect(() => {
		if (esVendedor && view === 'sandbox') {
			view = 'eventos';
		}
	});
</script>

<Modal bind:isOpen onClose={() => (isOpen = false)}>
	{#snippet btn()}
		<div class="flex items-center gap-1">
			<button
				type="button"
				onclick={() => (view = 'eventos')}
				class="cursor-pointer rounded px-2 py-0.5 text-xs {view === 'eventos'
					? 'bg-brand-bg-primary text-brand-text-sky'
					: 'text-brand-text-secondary hover:text-brand-text-primary'}"
			>
				Eventos
			</button>
			{#if !esVendedor}
				<button
					type="button"
					onclick={() => (view = 'sandbox')}
					class="cursor-pointer rounded px-2 py-0.5 text-xs {view === 'sandbox'
						? 'bg-brand-bg-primary text-brand-text-sky'
						: 'text-brand-text-secondary hover:text-brand-text-primary'}"
				>
					SandBox
				</button>
			{/if}
			<button
				type="button"
				onclick={() => (view = 'chat')}
				class="cursor-pointer rounded px-2 py-0.5 text-xs {view === 'chat'
					? 'bg-brand-bg-primary text-brand-text-sky'
					: 'text-brand-text-secondary hover:text-brand-text-primary'}"
			>
				Chat
			</button>
		</div>
	{/snippet}

	{#if view === 'eventos'}
		<div
			bind:this={listaLog}
			class="h-[60vh] w-208 max-w-[80vw] overflow-auto bg-brand-bg-primary text-xs text-brand-text-primary"
		>
			{#if $taxoLog.length === 0}
				<p class="p-2 text-neutral-600">Sin eventos</p>
			{:else}
				{#each $taxoLog as entry (entry.id)}
					<div
						class="flex flex-wrap gap-x-1 border-b border-brand-border px-2 py-1.5 text-brand-text-secondary"
					>
						<span>[{fmt(entry.timestamp)}]</span>
						<span class={levelClass[entry.level]}>[{levelLabel[entry.level]}]</span>
						<span>[{layerLabel[entry.layer]}]</span>
						<span>[{entry.source}]</span>
						<span class="wrap-break flex-1 whitespace-pre-wrap {levelClass[entry.level]}">
							{entry.message}
						</span>
					</div>
				{/each}
			{/if}
		</div>
	{:else if view === 'sandbox' && !esVendedor}
		<Sandbox />
	{:else}
		<ChatPanel />
	{/if}
</Modal>
