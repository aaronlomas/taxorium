<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { IconPrinter, IconRefresh } from '@tabler/icons-svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Switch from '$lib/components/core/primitives/actions/Switch.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { taxoLog } from '$lib/features/taxoLog';

	// ── Tipos ──────────────────────────────────────────────────────────────

	interface PrinterInfo {
		name: string;
		system_name: string;
		driver_name: string;
		uri: string;
		is_default: boolean;
		is_shared: boolean;
		state: string;
		location: string;
		description: string;
	}

	interface PrintConfig {
		impresora_ticket: string;
		impresora_a4: string;
		auto_print_ticket: boolean;
	}

	// ── Clave de persistencia ──────────────────────────────────────────────

	const STORAGE_KEY = 'taxorium_print_config';

	// ── Estado ─────────────────────────────────────────────────────────────

	let impresoras = $state<PrinterInfo[]>([]);
	let cargando = $state(false);
	let error = $state<string | null>(null);

	let config = $state<PrintConfig>({
		impresora_ticket: '',
		impresora_a4: '',
		auto_print_ticket: false
	});

	let opciones = $derived(
		impresoras.map((p) => ({
			value: p.system_name,
			label: `${p.name}${p.is_default ? ' (predeterminada)' : ''} - ${p.state}`
		}))
	);

	// ── Ciclo de vida ──────────────────────────────────────────────────────

	onMount(() => {
		cargarConfigLocal();
		cargarImpresoras();
	});

	// ── Persistencia automática ────────────────────────────────────────────

	$effect(() => {
		const serializado = JSON.stringify(config);
		try {
			localStorage.setItem(STORAGE_KEY, serializado);
		} catch {
			// localStorage lleno o no disponible — ignorar silenciosamente
		}
	});

	// ── Funciones ──────────────────────────────────────────────────────────

	function cargarConfigLocal() {
		try {
			const raw = localStorage.getItem(STORAGE_KEY);
			if (raw) {
				const parsed = JSON.parse(raw) as Partial<PrintConfig>;
				config = {
					impresora_ticket: parsed.impresora_ticket ?? '',
					impresora_a4: parsed.impresora_a4 ?? '',
					auto_print_ticket: parsed.auto_print_ticket ?? false
				};
			}
		} catch {
			// JSON invalido — usar valores por defecto
		}
	}

	async function cargarImpresoras() {
		cargando = true;
		error = null;
		try {
			const lista = await invoke<PrinterInfo[]>('listar_impresoras');
			impresoras = lista;

			if (lista.length === 0) {
				error = 'No se detectaron impresoras instaladas en el sistema.';
			}

			taxoLog.info(`${lista.length} impresora(s) detectada(s)`, 'impresion');
		} catch (e) {
			const msg = e instanceof Error ? e.message : String(e);
			error = `No se pudieron listar las impresoras: ${msg}`;
			taxoLog.error(msg, 'impresion');
		} finally {
			cargando = false;
		}
	}
</script>

<div class="flex flex-col gap-3">
	<!-- Encabezado con boton de recargar -->
	<div class="flex items-center justify-between">
		<div class="flex items-center gap-2">
			<IconPrinter size={18} class="text-brand-text-secondary" />
			<h2 class="text-sm font-semibold text-brand-text-primary">Impresoras</h2>
		</div>
		<Button
			variant="outline"
			size="sm"
			onclick={cargarImpresoras}
			disabled={cargando}
		>
			{#if cargando}
				<span
					class="inline-block size-3.5 animate-spin rounded-full border-2 border-brand-border border-t-brand-text-primary"
				></span>
			{:else}
				<IconRefresh size={14} />
			{/if}
			Detectar
		</Button>
	</div>

	<!-- Error -->
	{#if error}
		<div
			class="rounded border border-red-500/30 bg-red-950/30 px-3 py-2 text-xs text-red-300"
		>
			{error}
		</div>
	{/if}

	<!-- Selectores de impresora -->
	<div class="grid gap-3 sm:grid-cols-2">
		<Select
			id="printer-ticket"
			label="Impresora de Tickets (80mm)"
			bind:value={config.impresora_ticket}
			options={opciones}
			placeholder="Seleccionar impresora..."
			allowEmpty
			disabled={cargando || impresoras.length === 0}
		/>

		<Select
			id="printer-a4"
			label="Impresora de Documentos (A4)"
			bind:value={config.impresora_a4}
			options={opciones}
			placeholder="Seleccionar impresora..."
			allowEmpty
			disabled={cargando || impresoras.length === 0}
		/>
	</div>

	<!-- Toggle impresion automatica -->
	<Switch
		bind:checked={config.auto_print_ticket}
		label="Imprimir ticket automaticamente al emitir"
		description="Al confirmar un comprobante, el ticket se envia directo a la impresora sin dialogo."
		size="sm"
	/>

	<!-- Info de impresoras detectadas -->
	{#if impresoras.length > 0}
		<div class="mt-1 text-xs text-brand-text-secondary">
			{impresoras.length} impresora(s) detectada(s) en el sistema.
			{#if config.impresora_ticket}
				Tickets: <span class="font-mono">{config.impresora_ticket}</span>.
			{/if}
			{#if config.impresora_a4}
				A4: <span class="font-mono">{config.impresora_a4}</span>.
			{/if}
		</div>
	{/if}
</div>

