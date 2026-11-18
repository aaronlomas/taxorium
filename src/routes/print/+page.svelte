<script lang="ts">
	import { onMount, tick } from 'svelte';
	import InvoiceTemplate from '$lib/components/ui/features/print/components/InvoiceTemplate.svelte';
	import type { PrintableInvoiceData } from '$lib/components/ui/features/print/invoice/invoiceTypes';
	import type { PrintWindowPayload } from '$lib/components/ui/features/vouchers/services/pdfGenerator';
	import { voucherClient } from '$lib/features/vouchers';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { readFile } from '@tauri-apps/plugin-fs';
	import { emit } from '@tauri-apps/api/event';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import {
		generarPdfTicket,
		generarPdfA4,
		guardarPdf,
		imprimirDirecto
	} from '$lib/components/ui/features/vouchers/services/pdfTicketGenerator';
	import { openPath } from '@tauri-apps/plugin-opener';

	let data = $state<PrintableInvoiceData | null>(null);
	let registration = $state<PrintWindowPayload['registration'] | null>(null);
	let paperFormat = $state<'a4' | 'ticket80mm'>('a4');
	let viewOnly = $state(false);
	let error = $state<string | null>(null);
	let isPrinting = $state(false);

	// Estado del proceso de confirmación
	let confirmState = $state<'idle' | 'registrando' | 'exito' | 'error'>('idle');
	let confirmError = $state<string | null>(null);

	onMount(() => {
		const params = new URLSearchParams(window.location.search);
		const raw = params.get('d');
		if (!raw) {
			error = 'No se recibieron datos del comprobante.';
			return;
		}
		try {
			const payload = JSON.parse(decodeURIComponent(raw)) as PrintWindowPayload;
			data = payload.printable;
			registration = payload.registration ?? null;
			paperFormat = payload.paperFormat ?? 'a4';
			viewOnly = payload.viewOnly ?? false;

			// Inyectar @page inicial según formato
			injectPageStyle();
		} catch {
			error = 'No se pudieron leer los datos del comprobante.';
		}
	});

	function injectPageStyle() {
		document.getElementById('print-page-rule')?.remove();
		const style = document.createElement('style');
		style.id = 'print-page-rule';

		if (paperFormat === 'ticket80mm') {
			const ticketEl = document.querySelector('.print-container') as HTMLElement | null;
			let heightMm = 200;
			if (ticketEl && ticketEl.scrollHeight > 0) {
				// 1px = 25.4mm / 96dpi ≈ 0.264583mm
				heightMm = Math.ceil(ticketEl.scrollHeight * 0.264583) + 10;
			}
			style.textContent = `@page { size: 80mm ${heightMm}mm; margin: 0; }`;
		} else {
			style.textContent = `@page { size: A4 portrait; margin: 10mm; }`;
		}
		document.head.appendChild(style);
	}

	async function handleGuardarPdf() {
		const el = document.querySelector('.print-container') as HTMLElement | null;
		if (!el) {
			error = 'No se encontró el contenido del comprobante para generar el PDF.';
			return;
		}

		isPrinting = true;
		error = null;
		try {
			const result =
				paperFormat === 'ticket80mm' ? await generarPdfTicket(el) : await generarPdfA4(el);

			const nombre = data?.serie_correlativo ?? 'comprobante';
			const saved = await guardarPdf(result, nombre);
			if (saved) {
				try {
					await openPath(saved);
				} catch {
					// Fallback silencioso si no abre visor
				}
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			isPrinting = false;
		}
	}

	async function handleBotonImprimir() {
		const el = document.querySelector('.print-container') as HTMLElement | null;
		if (!el) {
			error = 'No se encontró el contenido del comprobante.';
			return;
		}

		isPrinting = true;
		error = null;
		try {
			const raw = localStorage.getItem('taxorium_print_config');
			const printConfig = raw ? JSON.parse(raw) : null;
			const impresora =
				paperFormat === 'ticket80mm' ? printConfig?.impresora_ticket : printConfig?.impresora_a4;

			if (impresora) {
				await imprimirDirecto(el, impresora, paperFormat);
			} else {
				injectPageStyle();
				window.print();
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			isPrinting = false;
		}
	}

	/** Registra el comprobante en la BD e imprime o guarda el comprobante. */
	async function confirmarYGenerar() {
		if (!registration || confirmState === 'registrando') return;
		confirmState = 'registrando';
		confirmError = null;

		try {
			// Leer los bytes del certificado desde la ruta (el path viene en el payload).
			let p12_bytes: number[];
			try {
				const bytes = await readFile(registration.certificado_path);
				p12_bytes = Array.from(bytes);
			} catch {
				throw new Error(
					'No se pudo leer el certificado digital (.p12). Verifica la ruta en configuracion.'
				);
			}

			// Registrar en la base de datos
			const creado = await voucherClient.createVoucher({
				fecha_de_emision: registration.fecha_de_emision,
				cliente: registration.cliente,
				numero_comprobante: registration.numero_comprobante,
				serie: registration.serie,
				correlativo: registration.correlativo,
				establecimiento: registration.establecimiento,
				tipo_comprobante: registration.tipo_comprobante,
				moneda: registration.moneda,
				tipo_cambio: registration.tipo_cambio,
				estado_pago: registration.estado_pago,
				pago_inicial: registration.pago_inicial,
				metodo_pago: registration.metodo_pago,
				forma_pago: registration.forma_pago,
				fecha_vencimiento: registration.fecha_vencimiento,
				emisor_ruc: registration.emisor_ruc,
				emisor_razon_social: registration.emisor_razon_social,
				emisor_ubigeo: registration.emisor_ubigeo,
				emisor_direccion: registration.emisor_direccion,
				receptor_tipo_doc: registration.receptor_tipo_doc,
				receptor_num_doc: registration.receptor_num_doc,
				tipo_operacion: registration.tipo_operacion,
				p12_bytes,
				p12_password: registration.p12_password,
				tasa_icbper: registration.tasa_icbper,
				items: registration.items,
				cuotas: registration.cuotas
			});

			confirmState = 'exito';

			if (data && creado?.hash_cpe) {
				data = { ...data, hash_cpe: creado.hash_cpe, qr_code_data: undefined };
				await tick();
			}

			// Notificar a la ventana principal para que limpie los stores.
			await emit('taxorium:voucher-confirmed', { numero: registration.numero_comprobante });

			// Imprimir directamente si hay impresora configurada, o guardar PDF
			await tick();
			const el = document.querySelector('.print-container') as HTMLElement | null;
			if (el) {
				try {
					const raw = localStorage.getItem('taxorium_print_config');
					const printConfig = raw ? JSON.parse(raw) : null;
					const impresora =
						paperFormat === 'ticket80mm'
							? printConfig?.impresora_ticket
							: printConfig?.impresora_a4;

					if (impresora) {
						await imprimirDirecto(el, impresora, paperFormat);
					} else {
						await handleBotonImprimir();
					}
				} catch (printErr) {
					console.error('Error al imprimir comprobante:', printErr);
				}
			}
		} catch (e) {
			confirmState = 'error';
			confirmError = e instanceof Error ? e.message : String(e);
		}
	}

	async function cerrar() {
		await getCurrentWindow().close();
	}
</script>

<svelte:head>
	<title>Vista previa — {data?.serie_correlativo ?? 'Comprobante'}</title>
</svelte:head>

<div class="flex h-full w-full flex-col bg-brand-bg-secondary text-brand-text-primary">
	<!-- Barra de herramientas con diseño del sistema -->
	<div
		class="print-toolbar flex shrink-0 items-center justify-between gap-3 border-b border-brand-border bg-brand-bg-primary px-4 py-2.5"
	>
		<span class="text-sm font-semibold tracking-wide text-brand-text-primary"> Vista Previa </span>

		<div class="flex items-center gap-2">
			{#if viewOnly}
				<Button variant="outline" size="sm" onclick={cerrar}>Cerrar</Button>
				<Button
					variant="outline"
					size="sm"
					onclick={handleGuardarPdf}
					disabled={!data || isPrinting}
				>
					{#if isPrinting}
						<span
							class="mr-1.5 inline-block size-3.5 animate-spin rounded-full border-2 border-brand-border border-t-brand-text-primary"
						></span>
						Generando...
					{:else}
						Guardar PDF
					{/if}
				</Button>
				<Button
					variant="primary"
					size="sm"
					onclick={handleBotonImprimir}
					disabled={!data || isPrinting}
				>
					Imprimir
				</Button>
			{:else if confirmState === 'exito'}
				<Button variant="outline" size="sm" onclick={cerrar}>Cerrar</Button>
			{:else}
				<Button
					variant="outline"
					size="sm"
					onclick={cerrar}
					disabled={confirmState === 'registrando'}
				>
					Cancelar
				</Button>
				<Button
					variant="primary"
					size="sm"
					onclick={confirmarYGenerar}
					disabled={!registration || confirmState === 'registrando'}
				>
					{#if confirmState === 'registrando'}
						<span
							class="mr-1.5 inline-block size-3.5 animate-spin rounded-full border-2 border-white/30 border-t-white"
						></span>
						Registrando...
					{:else}
						Confirmar
					{/if}
				</Button>
			{/if}
		</div>
	</div>

	<!-- Mensajes de error -->
	{#if confirmState === 'error' && confirmError}
		<div
			class="mx-4 mt-3 rounded-md border border-[rgba(239,68,68,0.4)] bg-[rgba(239,68,68,0.12)] px-3 py-2 text-xs text-[#fca5a5]"
		>
			{confirmError}
		</div>
	{/if}
	{#if error}
		<div
			class="mx-4 mt-3 rounded-md border border-[rgba(239,68,68,0.4)] bg-[rgba(239,68,68,0.12)] px-3 py-2 text-xs text-[#fca5a5]"
		>
			{error}
		</div>
	{/if}

	<!-- Área de previsualización -->
	<div class="print-area min-h-0 flex-1 overflow-y-auto px-4 py-6">
		{#if data}
			<div
				class="{data.formato === 'TICKET'
					? 'mx-auto w-full max-w-xs'
					: 'mx-auto w-full max-w-4xl'} shadow-2xl"
			>
				<InvoiceTemplate {data} />
			</div>
		{:else if !error}
			<div class="flex items-center justify-center py-20 text-sm text-brand-text-secondary">
				Cargando comprobante...
			</div>
		{/if}
	</div>
</div>

<style>
	@media print {
		:global(body) {
			background: white !important;
			color: black !important;
		}

		.print-toolbar {
			display: none !important;
		}

		.print-area {
			overflow: visible !important;
			height: auto !important;
			max-height: none !important;
			padding: 0 !important;
			margin: 0 !important;
		}
	}
</style>
