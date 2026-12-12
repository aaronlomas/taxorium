<script lang="ts">
	import { LineInput } from '$lib/components/core/primitives';
	import { createTypewriterLog } from './utilities/typewriter.ts';
	import type { LogEntry } from '$lib/features/taxoLog';

	const animatedLog = createTypewriterLog(20);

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

	const logValue = $derived(
		$animatedLog.entry
			? `[${fmt($animatedLog.entry.timestamp)}] [${levelLabel[$animatedLog.entry.level]}] [${layerLabel[$animatedLog.entry.layer]}] [${$animatedLog.entry.source}] ${$animatedLog.text}`
			: 'Sin eventos'
	);

	const logTextClass = $derived(
		$animatedLog.entry ? levelClass[$animatedLog.entry.level] : 'text-brand-text-secondary'
	);
</script>

<div class="flex min-w-0 flex-1 items-center gap-1.5">
	<span class="flex h-[1.2em] shrink-0 items-center leading-none text-brand-text-secondary"
		>&gt;</span
	>
	<LineInput value={logValue} readonly noEdit textClass={logTextClass} />
</div>
