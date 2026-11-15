<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { save } from '@tauri-apps/plugin-dialog';
	import { IconDownload, IconFileZip, IconShieldCheck } from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { taxoLog } from '$lib/features/taxoLog';

	let exporting = $state(false);
	let savedPath = $state<string | null>(null);
	let error = $state<string | null>(null);

	async function exportDiagnostics() {
		if (exporting) return;
		exporting = true;
		error = null;
		savedPath = null;

		try {
			const target = await save({
				title: 'Guardar diagnóstico',
				defaultPath: 'diagnostico-taxorium.zip',
				filters: [{ name: 'ZIP', extensions: ['zip'] }]
			});

			if (!target) return;

			const saved = await invoke<string>('export_diagnostics', { targetPath: target });
			savedPath = saved;
			taxoLog.info(`Diagnóstico exportado en: ${saved}`, 'soporte', {
				layer: 'svelte_ui',
				event: 'diagnostics_exported'
			});
		} catch (e) {
			const message = e instanceof Error ? e.message : String(e);
			error = message;
			taxoLog.error(`Error al exportar el diagnóstico: ${message}`, 'soporte', {
				layer: 'svelte_ui',
				event: 'diagnostics_export_failed',
				error: e
			});
		} finally {
			exporting = false;
		}
	}
</script>

<div class="flex flex-col gap-2 bg-brand-bg-secondary p-2 text-sm text-brand-text-primary">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div>
			<h1 class="font-bold text-brand-text-secondary">- SOPORTE Y DIAGNÓSTICO</h1>
			<p class="text-xs text-brand-text-secondary">
				Empaqueta los últimos logs en un ZIP anonimizado para enviarlo a soporte.
			</p>
		</div>
		<Button
			type="button"
			variant="outline"
			size="sm"
			onclick={exportDiagnostics}
			disabled={exporting}
		>
			{#if exporting}
				<span
					class="inline-block size-3.5 animate-spin rounded-full border-2 border-brand-border border-t-brand-text-primary"
				></span>
			{:else}
				<IconDownload size={14} />
			{/if}
			Exportar Diagnóstico
		</Button>
	</div>

	<div
		class="flex items-center gap-3 rounded-md border border-brand-border bg-brand-bg-primary p-3"
	>
		<div class="rounded-md bg-brand-bg-secondary p-2 text-brand-text-sky">
			<IconFileZip size={20} />
		</div>
		<div class="flex min-w-0 flex-1 flex-col">
			<span class="text-xs font-semibold">Incluye logs rotados y manifiesto del equipo</span>
			<span class="text-xs text-brand-text-secondary">
				Máximo 5 archivos de 10 MB. Se ocultan credenciales, tokens, correos y documentos.
			</span>
		</div>
		<IconShieldCheck size={18} class="shrink-0 text-emerald-400" />
	</div>

	{#if savedPath}
		<div
			class="rounded border border-emerald-500/30 bg-emerald-950/30 px-3 py-2 text-xs text-emerald-300"
		>
			Diagnóstico guardado en: <span class="font-mono">{savedPath}</span>
		</div>
	{/if}

	{#if error}
		<div class="rounded border border-red-500/30 bg-red-950/30 px-3 py-2 text-xs text-red-300">
			{error}
		</div>
	{/if}
</div>
