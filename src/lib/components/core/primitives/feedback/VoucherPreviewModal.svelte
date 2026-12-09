<script lang="ts">
	import { tick, onMount } from 'svelte';
	import { readFile } from '@tauri-apps/plugin-fs';
	import { emit } from '@tauri-apps/api/event';
	import { IconArrowBadgeDown, IconArrowBadgeUp, IconMinus, IconX } from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Toast from '$lib/components/core/primitives/feedback/Toast.svelte';
	import IconoTx from '$lib/components/core/primitives/icon/IconoTx.svelte';
	import InvoiceTemplate from '$lib/components/ui/features/print/components/InvoiceTemplate.svelte';
	import type { PrintableInvoiceData } from '$lib/components/ui/features/print/invoice/invoiceTypes';
	import type { PrintWindowPayload } from '$lib/components/ui/features/vouchers/services/pdfGenerator';
	import { voucherClient, type Voucher } from '$lib/features/vouchers';
	import { voucherToPrintable } from '$lib/components/ui/features/vouchers/services/voucherToPrintable';
	import {
		getTemplateKindForVoucher,
		readStoredLogoLayout
	} from '$lib/components/ui/features/print/invoice/logoLayout';
	import { readStoredTextHeaderLayout } from '$lib/components/ui/features/print/invoice/textHeaderLayout';
	import {
		generarPdfTicket,
		generarPdfA4,
		guardarPdf,
		imprimirDirecto
	} from '$lib/components/ui/features/vouchers/services/pdfTicketGenerator';
	import { openPath } from '@tauri-apps/plugin-opener';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		/** Datos listos para renderizar el comprobante. */
		printable?: PrintableInvoiceData | null;
		/** Comprobante existente (se cargara printable automaticamente si no se provee). */
		voucher?: Voucher | null;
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
		printable = null,
		voucher = null,
		registration,
		paperFormat = 'a4',
		viewOnly = false
	}: Props = $props();

	// Estado interno de la confirmación
	let confirmState = $state<'idle' | 'registrando' | 'exito' | 'error'>('idle');
	let confirmError = $state<string | null>(null);
	let successToastOpen = $state(false);

	// Carga asíncrona cuando se pasa un Voucher existente
	let loadedPrintable = $state<PrintableInvoiceData | null>(null);

	// Hash del CPE actualizado tras la confirmación y firma
	let customHashCpe = $state<string | undefined>(undefined);

	// Estado de la ventana simulada (maximizado + arrastre de la barra falsa)
	let expanded = $state(false);
	let position = $state({ x: 0, y: 0 });
	let isDragging = $state(false);
	let dragStart = { x: 0, y: 0 };

	// Estado de generacion/impresion de PDF
	let isPrinting = $state(false);
	let printError = $state<string | null>(null);

	// Formato de papel activo dentro del visor (permite alternar entre A4 y Ticket)
	let currentFormat = $state<'a4' | 'ticket80mm'>('a4');

	let activePrintable = $derived<PrintableInvoiceData | null>(loadedPrintable ?? printable);

	let data = $derived<PrintableInvoiceData | null>(
		activePrintable
			? {
					...activePrintable,
					formato: currentFormat === 'ticket80mm' ? 'TICKET' : 'A4',
					hash_cpe: customHashCpe ?? activePrintable.hash_cpe,
					qr_code_data: customHashCpe ? undefined : activePrintable.qr_code_data
				}
			: null
	);

	let isViewOnly = $derived(viewOnly || !registration);

	let frameSizeClass = $derived(
		expanded
			? 'h-[calc(100vh-2rem)] max-w-[calc(100vw-2rem)]'
			: currentFormat === 'ticket80mm'
				? 'max-h-[90vh] max-w-xl'
				: 'max-h-[90vh] max-w-5xl'
	);

	async function cambiarFormato(nuevoFormato: 'a4' | 'ticket80mm') {
		if (currentFormat === nuevoFormato) return;
		currentFormat = nuevoFormato;

		if (voucher) {
			try {
				loadedPrintable = await voucherToPrintable(voucher, nuevoFormato);
			} catch (err) {
				confirmError = err instanceof Error ? err.message : String(err);
			}
		} else if (activePrintable) {
			const activeTpl = getTemplateKindForVoucher(
				activePrintable.serie_correlativo ?? '',
				nuevoFormato
			);
			loadedPrintable = {
				...activePrintable,
				formato: nuevoFormato === 'ticket80mm' ? 'TICKET' : 'A4',
				empresa: {
					...activePrintable.empresa,
					logo_layout: readStoredLogoLayout(activeTpl),
					text_header_layout: readStoredTextHeaderLayout(activeTpl)
				}
			};
		}
	}

	// Reiniciar estado al abrir y resolver comprobante si es necesario
	$effect(() => {
		if (isOpen) {
			currentFormat = paperFormat;
			confirmState = 'idle';
			confirmError = null;
			printError = null;
			isPrinting = false;
			successToastOpen = false;
			customHashCpe = undefined;
			expanded = false;
			position = { x: 0, y: 0 };

			if (voucher && !printable) {
				voucherToPrintable(voucher, currentFormat)
					.then((res) => {
						loadedPrintable = res;
					})
					.catch((err) => {
						confirmError = err instanceof Error ? err.message : String(err);
					});
			} else {
				loadedPrintable = null;
			}
		}
	});

	/**
	 * Mueve el contenedor del modal directamente como hijo del body para que
	 * quede por encima del shell y las reglas @media print funcionen limpiamente.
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

		if (currentFormat === 'ticket80mm') {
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

	// ── Ventana simulada: arrastre y maximizado ─────────────────────────────

	function handleTitleBarPointerDown(event: PointerEvent) {
		if (event.button !== 0) return;
		// No iniciar el arrastre si el puntero está sobre un control interactivo.
		if ((event.target as HTMLElement).closest('button, a, input, select, textarea')) return;
		isDragging = true;
		dragStart = {
			x: event.clientX - position.x,
			y: event.clientY - position.y
		};
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
	}

	function handleTitleBarPointerMove(event: PointerEvent) {
		if (!isDragging) return;
		position = {
			x: Math.round(event.clientX - dragStart.x),
			y: Math.round(event.clientY - dragStart.y)
		};
	}

	function handleTitleBarPointerUp(event: PointerEvent) {
		if (!isDragging) return;
		isDragging = false;
		(event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
	}

	function toggleExpanded() {
		expanded = !expanded;
		position = { x: 0, y: 0 };
	}

	function handleBackdropClick(event: MouseEvent) {
		if (event.target === event.currentTarget && confirmState !== 'registrando') {
			handleClose();
		}
	}

	/**
	 * Registra el comprobante en la BD si aún no ha sido confirmado.
	 * Se reutiliza tanto al imprimir como al guardar como PDF.
	 */
	async function registrarComprobante(): Promise<boolean> {
		if (isViewOnly || confirmState === 'exito') return true;
		if (!registration || confirmState === 'registrando') return false;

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
					'No se pudo leer el certificado digital (.p12). Verifica la ruta en configuracion.'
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
			}

			// Notificar a la ventana principal para actualizar la lista y limpiar stores
			await emit('taxorium:voucher-confirmed', { numero: registration.numero_comprobante });
			await tick();
			return true;
		} catch (e) {
			confirmState = 'error';
			confirmError = e instanceof Error ? e.message : String(e);
			return false;
		}
	}

	/** Registra el comprobante en la BD y abre el diálogo de impresión nativo. */
	async function confirmarYGenerar() {
		const registrado = await registrarComprobante();
		if (!registrado) return;
		await handleBotonImprimir();
	}

	/**
	 * Registra el comprobante (si aún no lo está), genera un PDF con las
	 * dimensiones correctas y ofrece guardarlo.
	 * Para tickets usa 80mm de ancho; para A4 usa el formato estandar.
	 * Una vez guardado, también lo abre en el visor del sistema para verlo.
	 */
	async function handleGuardarPdf() {
		const registrado = await registrarComprobante();
		if (!registrado) return;

		const el = document.querySelector('.print-container') as HTMLElement | null;
		if (!el) {
			printError = 'No se encontro el contenido del comprobante para generar el PDF.';
			return;
		}

		isPrinting = true;
		printError = null;
		try {
			const result =
				currentFormat === 'ticket80mm' ? await generarPdfTicket(el) : await generarPdfA4(el);

			const nombre = data?.serie_correlativo ?? 'comprobante';
			const saved = await guardarPdf(result, nombre);
			if (saved) {
				try {
					await openPath(saved);
				} catch {
					// Si el visor no abre, el guardado igualmente fue exitoso
				}
			}
		} catch (e) {
			printError = e instanceof Error ? e.message : String(e);
		} finally {
			isPrinting = false;
		}
	}

	/**
	 * Botón "Imprimir":
	 * 1. Si hay impresora configurada en Ajustes, envía el ticket directamente a la ticketera.
	 * 2. Si no hay impresora configurada, abre el diálogo de impresión nativo del sistema.
	 */
	async function handleBotonImprimir() {
		const el = document.querySelector('.print-container') as HTMLElement | null;
		if (!el) {
			printError = 'No se encontro el contenido del comprobante.';
			return;
		}

		isPrinting = true;
		printError = null;
		try {
			// Leer config de impresoras desde localStorage
			const raw = localStorage.getItem('taxorium_print_config');
			const printConfig = raw ? JSON.parse(raw) : null;
			const impresora =
				currentFormat === 'ticket80mm' ? printConfig?.impresora_ticket : printConfig?.impresora_a4;

			if (impresora) {
				await imprimirDirecto(el, impresora, currentFormat);
				successToastOpen = true;
			} else {
				// Sin impresora configurada: abrir diálogo nativo del sistema
				injectPageStyle();
				window.print();
			}
		} catch (e) {
			printError = e instanceof Error ? e.message : String(e);
		} finally {
			isPrinting = false;
		}
	}

	function handleClose() {
		removePageStyle();
		onClose();
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isOpen}
	<!-- Modal centrado: cubre el shell completo (incluida la TitleBar real de la app). -->
	<div
		use:portal
		class="voucher-preview-overlay fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
		role="dialog"
		aria-modal="true"
		aria-label="Vista previa del comprobante"
		tabindex="-1"
		onclick={handleBackdropClick}
		onkeydown={(event) => {
			if (event.target !== event.currentTarget) return;
			if (event.key === 'Enter' || event.key === ' ') {
				event.preventDefault();
				handleClose();
			}
		}}
	>
		<div
			class="voucher-preview-frame flex w-full flex-col overflow-hidden rounded border border-brand-border bg-brand-bg-secondary shadow {frameSizeClass}"
			style="transform: translate3d({position.x}px, {position.y}px, 0);"
		>
			<!-- ── TitleBar simulada (no es una ventana real) ───────────────── -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="voucher-preview-chrome flex shrink-0 items-center justify-between gap-2 border-b border-brand-border bg-brand-bg-primary select-none {isDragging
					? 'cursor-grabbing'
					: 'cursor-grab'}"
				onpointerdown={handleTitleBarPointerDown}
				onpointermove={handleTitleBarPointerMove}
				onpointerup={handleTitleBarPointerUp}
			>
				<div class="flex h-full min-w-0 flex-1 items-center gap-2 px-2">
					<IconoTx size={14} class="pointer-events-none shrink-0" />
					<span class="truncate text-xs font-medium text-brand-text-primary">Vista Previa</span>
					{#if data}
						<span class="truncate text-xs text-brand-text-secondary">
							— {data.serie_correlativo}
						</span>
					{/if}
				</div>

				<!-- Controles de ventana simulados -->
				<div class="flex h-8 items-center overflow-hidden">
					<button
						type="button"
						class="flex h-full items-center justify-center px-2 text-brand-text-secondary hover:bg-brand-bg-secondary hover:text-brand-text-hover"
						aria-label={expanded ? 'Restaurar' : 'Maximizar'}
						tabindex="-1"
						onclick={toggleExpanded}
						onpointerdown={(e) => e.stopPropagation()}
					>
						{#if expanded}
							<IconArrowBadgeDown size={20} stroke={1.5} />
						{:else}
							<IconArrowBadgeUp size={20} stroke={1.5} />
						{/if}
					</button>
					<button
						type="button"
						class="group flex h-full items-center justify-center px-2 text-brand-text-secondary hover:bg-red-500 hover:text-brand-text-hover"
						aria-label="Cerrar"
						tabindex="-1"
						onclick={handleClose}
						onpointerdown={(e) => e.stopPropagation()}
					>
						<IconX size={16} stroke={1.5} />
					</button>
				</div>
			</div>

			<!-- ── Banner de error ───────────────────────────────────────────── -->
			{#if (confirmState === 'error' && confirmError) || (!data && confirmError) || printError}
				<div
					class="voucher-preview-chrome mx-4 mt-3 shrink-0 rounded-md border border-[rgba(239,68,68,0.4)] bg-[rgba(239,68,68,0.12)] px-3 py-2 text-xs text-[#fca5a5]"
				>
					{confirmError || printError}
				</div>
			{/if}

			<!-- ── Área de previsualización (scrolleable) ────────────────────── -->
			<Scroll orientation="vertical" class="min-h-0">
				<div class="voucher-preview-area flex-1 px-4 py-6">
					{#if data}
						<div
							class={data.formato === 'TICKET'
								? 'mx-auto w-full max-w-xs'
								: 'mx-auto w-full max-w-4xl'}
						>
							<InvoiceTemplate {data} />
						</div>
					{:else}
						<div class="flex items-center justify-center py-20 text-sm text-brand-text-secondary">
							Cargando comprobante...
						</div>
					{/if}
				</div>
			</Scroll>

			<!-- ── Footer con acciones de comprobante (oculto en impresión) ─── -->
			<div
				class="voucher-preview-chrome flex shrink-0 items-center justify-between gap-2 border-t border-brand-border bg-brand-bg-primary p-2"
			>
				<div class="flex items-center gap-2">
					<div
						class="flex items-center rounded border border-brand-border bg-brand-bg-secondary p-0.5 text-xs"
					>
						<button
							type="button"
							class="cursor-pointer rounded px-2.5 py-1 text-xs font-medium transition-colors {currentFormat ===
							'a4'
								? 'bg-brand-bg-hover font-semibold text-brand-text-primary shadow-xs'
								: 'text-brand-text-secondary hover:text-brand-text-primary'}"
							onclick={() => cambiarFormato('a4')}
						>
							A4
						</button>
						<button
							type="button"
							class="cursor-pointer rounded px-2.5 py-1 text-xs font-medium transition-colors {currentFormat ===
							'ticket80mm'
								? 'bg-brand-bg-hover font-semibold text-brand-text-primary shadow-xs'
								: 'text-brand-text-secondary hover:text-brand-text-primary'}"
							onclick={() => cambiarFormato('ticket80mm')}
						>
							Ticket (80mm)
						</button>
					</div>

					<Button
						variant="outline"
						size="sm"
						onclick={handleGuardarPdf}
						disabled={!data || isPrinting || confirmState === 'registrando'}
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
				</div>

				<div class="flex items-center gap-2">
					{#if isViewOnly}
						<Button variant="outline" size="sm" onclick={handleClose}>Cerrar</Button>
						<Button
							variant="primary"
							size="sm"
							onclick={handleBotonImprimir}
							disabled={!data || isPrinting}
						>
							Imprimir
						</Button>
					{:else if confirmState === 'exito'}
						<Button variant="outline" size="sm" onclick={handleClose}>Cerrar</Button>
						<Button
							variant="primary"
							size="sm"
							onclick={handleBotonImprimir}
							disabled={!data || isPrinting}
						>
							Imprimir
						</Button>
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
								Registrando...
							{:else}
								Imprimir
							{/if}
						</Button>
					{/if}
				</div>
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
	.voucher-preview-frame {
		will-change: transform;
		transition: box-shadow 150ms ease;
	}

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
			display: block !important;
			background: white !important;
			backdrop-filter: none !important;
			z-index: auto !important;
			width: auto !important;
			height: auto !important;
			margin: 0 !important;
			padding: 0 !important;
			overflow: visible !important;
		}

		:global(.voucher-preview-frame) {
			display: block !important;
			background: white !important;
			border: 0 !important;
			border-radius: 0 !important;
			box-shadow: none !important;
			width: 100% !important;
			max-width: none !important;
			height: auto !important;
			max-height: none !important;
			overflow: visible !important;
			transform: none !important;
		}

		:global(.voucher-preview-chrome) {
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
