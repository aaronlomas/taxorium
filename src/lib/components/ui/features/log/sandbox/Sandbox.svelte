<script lang="ts">
	import { IconAlertTriangle, IconPlayerPlay } from '@tabler/icons-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { loadAuditLogs, type LogEntry } from '$lib/features/taxoLog';
	import {
		parseSandboxCleanup,
		runSandboxCommand,
		type SandboxCleanupParse,
		type SandboxResult
	} from './commands';
	import { LineInput } from '$lib/components/core/primitives';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';

	type CleanupRequest = Extract<SandboxCleanupParse, { ok: true }>;

	let command = $state('help');
	let result = $state<SandboxResult | null>(null);
	let loading = $state(false);
	let pendingCleanup = $state<CleanupRequest | null>(null);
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

	function preguntaConfirmacion(cleanup: CleanupRequest): string {
		if (cleanup.target === 'log') {
			return cleanup.keep === 'all'
				? '¿Seguro que deseas borrar TODOS los logs de este equipo? Esta acción no se puede deshacer.'
				: '¿Seguro que deseas borrar los logs anteriores al mes actual? Esta acción no se puede deshacer.';
		}
		return cleanup.keep === 'all'
			? '¿Seguro que deseas borrar TODO el historial del chat? Esta acción no se puede deshacer.'
			: '¿Seguro que deseas borrar los mensajes del chat anteriores al mes actual? Esta acción no se puede deshacer.';
	}

	async function ejecutarLimpieza(cleanup: CleanupRequest) {
		if (cleanup.target === 'log') {
			const res = await invoke<{
				archivos_eliminados: number;
				archivos_actualizados: number;
				lineas_eliminadas: number;
				mes_conservado: string;
			}>(cleanup.keep === 'all' ? 'limpiar_todos_logs' : 'limpiar_logs_mes_actual');
			result = {
				ok: true,
				entries: [],
				label: '',
				message:
					cleanup.keep === 'all'
						? `Logs eliminados: ${res.lineas_eliminadas} línea(s) y ${res.archivos_eliminados} archivo(s) eliminados${res.archivos_actualizados > 0 ? ` (${res.archivos_actualizados} archivo(s) activo(s) vaciado(s))` : ''}.`
						: `Logs limpiados. Se conservó ${res.mes_conservado}: ${res.lineas_eliminadas} línea(s) eliminadas, ${res.archivos_eliminados} archivo(s) eliminados y ${res.archivos_actualizados} actualizado(s).`
			};
			return;
		}

		const res = await invoke<{
			mensajes_eliminados: number;
			mes_conservado: string | null;
		}>(cleanup.keep === 'all' ? 'limpiar_todos_mensajes_chat' : 'limpiar_mensajes_chat_mes_actual');
		result = {
			ok: true,
			entries: [],
			label: '',
			message:
				cleanup.keep === 'all'
					? `Historial de chat eliminado: ${res.mensajes_eliminados} mensaje(s) eliminados.`
					: `Historial de chat limpiado. Se conservó ${res.mes_conservado ?? ''}: ${res.mensajes_eliminados} mensaje(s) eliminados.`
		};
	}

	async function run() {
		if (loading) return;
		const cleanup = parseSandboxCleanup(command);
		if (cleanup) {
			if (!cleanup.ok) {
				result = { ok: false, error: cleanup.error, entries: [] };
				pendingCleanup = null;
				return;
			}
			if (!cleanup.yes) {
				pendingCleanup = cleanup;
				return;
			}
			pendingCleanup = null;
			loading = true;
			try {
				await ejecutarLimpieza(cleanup);
			} catch (e) {
				result = { ok: false, error: e instanceof Error ? e.message : String(e), entries: [] };
			} finally {
				loading = false;
			}
			return;
		}

		pendingCleanup = null;
		loading = true;
		try {
			const entries = await loadAuditLogs();
			result = runSandboxCommand(command, entries);
		} catch (e) {
			result = { ok: false, error: e instanceof Error ? e.message : String(e), entries: [] };
		} finally {
			loading = false;
		}
	}

	async function confirmarLimpieza() {
		const cleanup = pendingCleanup;
		pendingCleanup = null;
		if (!cleanup) return;
		loading = true;
		try {
			await ejecutarLimpieza(cleanup);
		} catch (e) {
			result = { ok: false, error: e instanceof Error ? e.message : String(e), entries: [] };
		} finally {
			loading = false;
		}
	}

	function cancelarLimpieza() {
		pendingCleanup = null;
	}

	$effect(() => {
		void command;
		pendingCleanup = null;
	});

	$effect(() => {
		if (result && outputEl) {
			outputEl.scrollTop = outputEl.scrollHeight;
		}
	});
</script>

<div
	class="flex h-[60vh] w-208 max-w-[80vw] flex-col bg-brand-bg-primary font-mono text-xs text-brand-text-primary"
>
	<div class="flex items-center gap-2 p-2">
		<span class="text-brand-text-secondary">&gt;</span>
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

	{#if pendingCleanup}
		<div
			class="flex flex-wrap items-center justify-between gap-2 border-b border-brand-border bg-brand-bg-secondary px-3 py-2 font-sans text-xs text-brand-text-primary"
		>
			<span class="flex items-center gap-2">
				<IconAlertTriangle size={14} class="shrink-0 text-brand-text-warning" />
				{preguntaConfirmacion(pendingCleanup)}
			</span>
			<div class="flex items-center gap-2">
				<Button
					type="button"
					variant="outline"
					size="xs"
					onclick={cancelarLimpieza}
					disabled={loading}
				>
					Cancelar
				</Button>
				<Button
					type="button"
					variant="danger"
					size="xs"
					onclick={() => void confirmarLimpieza()}
					disabled={loading}
				>
					Sí, borrar
				</Button>
			</div>
		</div>
	{/if}

	<div bind:this={outputEl} class="min-h-0 flex-1 overflow-auto">
		{#if !result}
			<p class="p-3 text-neutral-600">Ejecuta un comando para ver eventos.</p>
		{:else if !result.ok}
			<pre class="p-3 whitespace-pre-wrap text-brand-text-warning">{result.error}</pre>
		{:else}
			{#if result.label}
				<div class="border-b border-brand-border px-3 py-1.5 text-[11px] text-brand-text-secondary">
					{result.label}
				</div>
			{/if}
			{#if result.message}
				<p class="p-3 whitespace-pre-wrap text-brand-text-primary">{result.message}</p>
			{:else if result.entries.length === 0}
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
