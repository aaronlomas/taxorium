<script lang="ts">
	import { IconPlayerPlay } from '@tabler/icons-svelte';
	import { loadAuditLogs, type LogEntry } from '$lib/features/taxoLog';
	import { runSandboxCommand, type SandboxResult } from './commands';
	import { LineInput } from '$lib/components/core/primitives';

	let command = $state('log -h 20');
	let result = $state<SandboxResult | null>(null);
	let loading = $state(false);
	let outputEl: HTMLDivElement | undefined = $state();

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

	function fmtDate(d: Date) {
		return d.toLocaleDateString('es-PE');
	}

	async function run() {
		if (loading) return;
		loading = true;
		try {
			const entries = await loadAuditLogs();
			result = runSandboxCommand(command, entries);
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (result && outputEl) {
			outputEl.scrollTop = outputEl.scrollHeight;
		}
	});
</script>

<div
	class="flex h-[60vh] w-208 max-w-[80vw] flex-col bg-brand-bg-primary font-mono text-xs text-brand-text-primary"
>
	<div class="flex items-center gap-2 border-b border-brand-border px-3 py-2">
		<span class="pt-1 text-brand-text-secondary">&gt;</span>
		<LineInput bind:value={command} onenter={run} />
		<button
			type="button"
			onclick={() => void run()}
			disabled={loading}
			class="flex cursor-pointer items-center gap-1 rounded border border-brand-border px-2 py-1 text-[11px] text-brand-text-secondary hover:bg-brand-bg-secondary hover:text-brand-text-primary disabled:opacity-50"
		>
			<IconPlayerPlay size={12} />
		</button>
	</div>

	<div bind:this={outputEl} class="min-h-0 flex-1 overflow-auto">
		{#if !result}
			<p class="p-3 text-neutral-600">Ejecuta un comando para ver eventos.</p>
		{:else if !result.ok}
			<pre class="p-3 whitespace-pre-wrap text-brand-text-warning">{result.error}</pre>
		{:else}
			<div class="border-b border-brand-border px-3 py-1.5 text-[11px] text-brand-text-secondary">
				{result.label}
			</div>
			{#if result.entries.length === 0}
				<p class="p-3 text-neutral-600">Sin eventos para este filtro.</p>
			{:else}
				{#each result.entries as entry (entry.id)}
					<div
						class="flex flex-wrap gap-x-2 border-b border-brand-border px-3 py-1.5 text-brand-text-secondary"
					>
						<span>[{fmtDate(entry.timestamp)} {fmt(entry.timestamp)}]</span>
						<span class={levelClass[entry.level]}>[{levelLabel[entry.level]}]</span>
						<span>[{layerLabel[entry.layer]}]</span>
						<span>[{entry.source}]</span>
						<span class="wrap-break flex-1 whitespace-pre-wrap {levelClass[entry.level]}">
							{entry.message}
						</span>
					</div>
				{/each}
			{/if}
		{/if}
	</div>
</div>
