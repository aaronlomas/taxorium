<script lang="ts">
	import { tick, onMount } from 'svelte';
	import { readFile } from '@tauri-apps/plugin-fs';
	import { emit } from '@tauri-apps/api/event';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Toast from '$lib/components/core/primitives/feedback/Toast.svelte';
	import InvoiceTemplate from './InvoiceTemplate.svelte';
	import type { PrintableInvoiceData } from './invoiceTypes';
	import type { PrintWindowPayload } from '../vouchers/services/pdfGenerator';
	import { voucherClient } from '$lib/features/vouchers';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		/** Datos listos para renderizar el comprobante. */
		printable: PrintableInvoiceData;
		/** Payload de registro. Omitido si el comprobante ya está registrado (viewOnly). */
		registration?: PrintWindowPayload['registration'];
		/** Formato de papel que define el @page al imprimir. */
		paperFormat?: 'a4' | 'ticket80mm';
		/**
		 * Si true, el comprobante ya está registrado; solo se muestra el botón
		 * "Imprimir / Guardar PDF" sin la opción de confirmar.
		 */
		viewOnly?: boolean;
	}

	let {
		isOpen = $bindable(false),
		onClose,
		printable,
		registration,
		paperFormat = 'a4',
		viewOnly = false
	}: Props = $props();

	// Estado interno de la confirmación
	let confirmState = $state<'idle' | 'registrando' | 'exito' | 'error'>('idle');
	let confirmError = $state<string | null>(null);
	let successToastOpen = $state(false);

	// Hash del CPE actualizado tras la confirmación y firma
	let customHashCpe = $state<string | undefined>(undefined);
	let data = $derived<PrintableInvoiceData>({
		...printable,
		hash_cpe: customHashCpe ?? printable.hash_cpe,
		qr_code_data: customHashCpe ? undefined : printable.qr_code_data
	});

	// Reiniciar estado al abrir
	$effect(() => {
		if (isOpen) {
			confirmState = 'idle';
			confirmError = null;
			successToastOpen = false;
			customHashCpe = undefined;
		}
	});

	/**
	 * Mueve el contenedor del modal directamente como hijo del body para que
	 * las reglas @media print de ocultamiento del shell funcionen limpiamente.
	 */
	function portal(node: HTMLElement) {
		document.body.appendChild(node);
		return {
			destroy() {
				if (node.parentNode) {
					node.parentNode.removeChild(node);
				}
			}
		};
	}

	/** Inyecta un style con el @page adecuado al imprimir. */
	function injectPageStyle() {
		removePageStyle();
		const style = document.createElement('style');
		style.id = 'voucher-page-rule';
		style.textContent =
			paperFormat === 'ticket80mm'
				? `@page { size: 80mm auto; margin: 0; }`
				: `@page { size: A4 portrait; margin: 10mm; }`;
		document.head.appendChild(style);
	}

	function removePageStyle() {
		document.getElementById('voucher-page-rule')?.remove();
	}

	onMount(() => {
		const cleanupPrint = () => removePageStyle();
		window.addEventListener('afterprint', cleanupPrint);
		return () => {
			window.removeEventListener('afterprint', cleanupPrint);
			removePageStyle();
		};
	});

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && confirmState !== 'registrando') {
			handleClose();
		}
	}

	/** Registra el comprobante en la BD y abre el diálogo de impresión nativo. */
	async function confirmarYGenerar() {
		if (!registration || confirmState === 'registrando') return;
		confirmState = 'registrando';
		confirmError = null;

		try {
			// Leer bytes del certificado (el path viene en el payload de registro)
			let p12_bytes: number[];
			try {
				const bytes = await readFile(registration.certificado_path);
				p12_bytes = Array.from(bytes);
			} catch {
				throw new Error(
					'No se pudo leer el certificado digital (.p12). Verifica la ruta en configuración.'
				);
			}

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
			successToastOpen = true;

			// Actualizar hash_cpe con el digest real (post-firma)
			if (creado?.hash_cpe) {
				customHashCpe = creado.hash_cpe;
				await tick();
			}

			// Notificar a la ventana principal para limpiar los stores
			await emit('taxorium:voucher-confirmed', { numero: registration.numero_comprobante });

			// Imprimir usando el diálogo nativo del sistema
			injectPageStyle();
			window.print();
		} catch (e) {
			confirmState = 'error';
			confirmError = e instanceof Error ? e.message : String(e);
		}
	}

	function handleImprimir() {
		injectPageStyle();
		window.print();
	}

	function handleClose() {
		removePageStyle();
		onClose();
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isOpen}
	<!--
		Overlay de pantalla completa con portal al body.
		Al imprimir, las reglas @media print ocultan los demás elementos de body.
	-->
	<div
		use:portal
		class="voucher-preview-overlay fixed inset-0 z-9999 flex flex-col bg-brand-bg-secondary"
		role="dialog"
		aria-modal="true"
		aria-label="Vista previa del comprobante"
	>
		<!-- ── Toolbar ───────────────────────────────────────────────────── -->
		<div
			class="voucher-preview-toolbar flex shrink-0 items-center justify-between gap-3 border-b border-brand-border px-4 py-2.5"
		>
			<span class="text-sm font-semibold tracking-wide text-brand-text-primary">
				Vista Previa
			</span>

			<div class="flex items-center gap-2">
				{#if viewOnly}
					<Button variant="outline" size="sm" onclick={handleClose}>Cerrar</Button>
					<Button variant="primary" size="sm" onclick={handleImprimir}>
						Imprimir / Guardar PDF
					</Button>
				{:else if confirmState === 'exito'}
					<Button variant="outline" size="sm" onclick={handleClose}>Cerrar</Button>
				{:else}
					<Button
						variant="outline"
						size="sm"
						onclick={handleClose}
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
							Registrando…
						{:else}
							Confirmar
						{/if}
					</Button>
				{/if}
			</div>
		</div>

		<!-- ── Banner de error ───────────────────────────────────────────── -->
		{#if confirmState === 'error' && confirmError}
			<div
				class="voucher-preview-toolbar mx-4 mt-3 rounded-md border border-[rgba(239,68,68,0.4)] bg-[rgba(239,68,68,0.12)] px-3 py-2 text-xs text-[#fca5a5]"
			>
				⚠ {confirmError}
			</div>
		{/if}

		<!-- ── Área de previsualización (scrolleable) ────────────────────── -->
		<div class="voucher-preview-area min-h-0 flex-1 overflow-y-auto px-4 py-6">
			<div
				class="{data.formato === 'TICKET'
					? 'mx-auto w-full max-w-xs'
					: 'mx-auto w-full max-w-4xl'} shadow-2xl"
			>
				<InvoiceTemplate {data} />
			</div>
		</div>
	</div>
{/if}

{#if successToastOpen}
	<Toast
		title="Comprobante"
		message="Registrado correctamente"
		tone="success"
		duration={4000}
		onClose={() => {
			successToastOpen = false;
		}}
	/>
{/if}

<style>
	/*
	 * Al imprimir: ocultar TODO en body excepto el modal portalado.
	 */
	@media print {
		:global(body > *:not(.voucher-preview-overlay)) {
			display: none !important;
		}

		:global(html),
		:global(body) {
			background: white !important;
			color: black !important;
			overflow: visible !important;
			height: auto !important;
			margin: 0 !important;
			padding: 0 !important;
		}

		:global(.voucher-preview-overlay) {
			position: static !important;
			background: white !important;
			z-index: auto !important;
			display: block !important;
			width: 100% !important;
			height: auto !important;
			margin: 0 !important;
			padding: 0 !important;
		}

		:global(.voucher-preview-toolbar) {
			display: none !important;
		}

		:global(.voucher-preview-area) {
			overflow: visible !important;
			height: auto !important;
			max-height: none !important;
			padding: 0 !important;
			margin: 0 !important;
		}
	}
</style>
