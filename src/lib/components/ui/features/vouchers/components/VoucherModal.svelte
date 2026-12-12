<script lang="ts">
	import { get } from 'svelte/store';
	import { onMount, onDestroy } from 'svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { VoucherPreviewModal } from '$lib/components/core/primitives';
	import {
		IconFileText,
		IconFileCode,
		IconDownload,
		IconAlertTriangle,
		IconReceipt,
		IconFile,
		IconEye
	} from '@tabler/icons-svelte';
	import { salesStore } from '$lib/features/sales';
	import { icbperStore } from '$lib/features/settings';
	import { customersStore } from '$lib/features/customers';
	import { tenantStore } from '$lib/features/tenant';
	import {
		cargarEmpresaRemota,
		empresaActual,
		empresaStore,
		formatearDireccionFiscal,
		mapearTenant
	} from '$lib/features/company';
	import { voucherConfigStore, toIsoFecha, toIsoFechaHora } from '../state/voucherContext';
	import { validateField, type ValidationName } from '$lib/components/core/validation';
	import {
		buildVoucherData,
		type VoucherData,
		type VoucherFormat
	} from '../services/voucherGenerator';
	import { mapToPrintableData } from '../services/pdfGenerator';
	import type { PaperFormat } from '../services/pdfTemplateConfig';
	import { voucherClient } from '$lib/features/vouchers';
	import { listen, type UnlistenFn } from '@tauri-apps/api/event';
	import type { PrintableInvoiceData } from '$lib/components/ui/features/print/invoice/invoiceTypes';
	import type { PrintWindowPayload } from '../services/pdfGenerator';

	let { isOpen = $bindable(false), onClose }: { isOpen: boolean; onClose: () => void } = $props();

	// ── Estado del modal de previsualización inline ──────────────────────────
	let previewOpen = $state(false);
	let previewPrintable = $state<PrintableInvoiceData | null>(null);
	let previewRegistration = $state<PrintWindowPayload['registration'] | undefined>(undefined);
	let previewPaperFormat = $state<PaperFormat>('a4');

	function cerrarPreview() {
		previewOpen = false;
		previewPrintable = null;
		previewRegistration = undefined;
	}

	const formatos: { value: VoucherFormat; label: string; descripcion: string }[] = [
		{
			value: 'pdf',
			label: 'PDF',
			descripcion: 'Listo para impresión o entrega al cliente'
		},
		{
			value: 'xml',
			label: 'XML SUNAT',
			descripcion: 'UBL 2.1'
		},
		{ value: 'ambos', label: 'Ambos', descripcion: 'Generar PDF y XML juntos' }
	];

	let formatoSeleccionado = $state<VoucherFormat>('pdf');
	let papelSeleccionado = $state<PaperFormat>('a4');
	let estado = $state<'idle' | 'preparando' | 'error'>('idle');
	let mensaje = $state('');
	let voucherData = $state<VoucherData | null>(null);
	const sinItems = $derived($salesStore.length === 0);
	const sinTipoCambio = $derived(
		$voucherConfigStore.moneda !== 'PEN' && !(Number($voucherConfigStore.tipoCambio) > 0)
	);

	/** Códigos SUNAT de documento → regla de validación de `validation.ts`. */
	const DOCUMENT_VALIDATION: Record<string, ValidationName> = {
		'6': 'ruc',
		'1': 'dni'
	};

	const sinRucEnFactura = $derived(
		voucherData?.tipoComprobante === '01' &&
			(!voucherData.cliente ||
				voucherData.cliente.tipoDocumento !== '6' ||
				!voucherData.cliente.numeroDocumento?.trim() ||
				!validateField('ruc', voucherData.cliente.numeroDocumento).valid)
	);

	/** Valida el documento del receptor para boletas u otros comprobantes. */
	const documentoReceptorInvalido = $derived.by(() => {
		if (voucherData?.tipoComprobante === '01') return '';

		const cliente = voucherData?.cliente;
		if (!cliente) return '';

		const rule = DOCUMENT_VALIDATION[cliente.tipoDocumento];
		const numero = cliente.numeroDocumento ?? '';
		if (!rule) return '';
		if (!numero.trim()) return 'El cliente seleccionado no tiene un documento válido.';

		const result = validateField(rule, numero);
		return result.valid ? '' : result.message;
	});

	const sinDocumentoInvalido = $derived(documentoReceptorInvalido !== '');

	// Escuchar el evento que emite la ventana de preview cuando el usuario confirma.
	// Los stores se limpian SOLO si el usuario realmente pulsó "Confirmar y Generar".
	let unlistenConfirmed: UnlistenFn | null = null;
	onMount(async () => {
		unlistenConfirmed = await listen('taxorium:voucher-confirmed', () => {
			salesStore.clear();
			voucherConfigStore.reset();
		});
	});
	onDestroy(() => {
		unlistenConfirmed?.();
	});

	$effect(() => {
		if (isOpen && !voucherData) {
			estado = 'idle';
			mensaje = '';
			const config = get(voucherConfigStore);
			const cliente =
				get(customersStore).find((c) => String(c.id) === String(config.clienteId)) ?? null;
			// En una caja el tenant es nulo: se usa la copia de la empresa que se
			// carga desde el servidor (y queda cacheada para operar sin internet).
			const empresa = $empresaStore ?? mapearTenant($tenantStore.tenant);
			const items = get(salesStore);
			const serie = config.serie || (config.tipoComprobante === '03' ? 'B001' : 'F001');

			const tasaIcbper = get(icbperStore);
			let activo = true;
			voucherClient
				.getNextCorrelativo(serie)
				.then((n) => {
					if (!activo) return;
					voucherData = buildVoucherData(config, empresa, items, cliente, n, tasaIcbper);
				})
				.catch(() => {
					if (!activo) return;
					voucherData = buildVoucherData(config, empresa, items, cliente, undefined, tasaIcbper);
				});

			return () => {
				activo = false;
			};
		} else if (!isOpen) {
			voucherData = null;
		}
	});

	/**
	 * Valida el certificado, construye el payload de registro y abre la ventana
	 * de previsualización SIN guardar nada en la base de datos todavía.
	 *
	 * El registro real ocurre solo si el usuario pulsa "Confirmar y Generar"
	 * dentro de la ventana de previsualización.
	 */
	async function abrirPreview() {
		if (!voucherData || estado === 'preparando') return;

		// Defensa adicional: el botón ya se deshabilita, pero evitamos ejecutar
		// la generación si el estado cambió por otra vía.
		if (sinItems) {
			estado = 'error';
			mensaje = 'Agrega al menos un producto antes de generar el comprobante.';
			return;
		}
		if (sinRucEnFactura) {
			estado = 'error';
			mensaje = 'Para emitir una factura debes seleccionar un cliente con RUC válido.';
			return;
		}
		if (documentoReceptorInvalido) {
			estado = 'error';
			mensaje = documentoReceptorInvalido;
			return;
		}
		if (sinTipoCambio) {
			estado = 'error';
			mensaje = 'Debes indicar el tipo de cambio para comprobantes en moneda extranjera.';
			return;
		}

		estado = 'preparando';
		mensaje = '';

		try {
			const config = get(voucherConfigStore);
			// En una caja la empresa llega del servidor y se cachea localmente.
			// Se refresca antes de cada venta para reflejar cambios de RUC o
			// razón social; si el servidor no responde se usa la copia local.
			const empresa = (await cargarEmpresaRemota()) ?? empresaActual();
			if (!empresa?.ruc) {
				throw new Error(
					'No se pudieron obtener los datos de la empresa emisora. Verifica la conexión con el servidor principal e inténtalo de nuevo.'
				);
			}

			// El certificado .p12 no se lee aquí: el backend firma con el que
			// tenga configurado el equipo servidor. Así la caja puede vender
			// aunque el archivo solo exista en el servidor.
			// Las fechas viajan y se guardan en ISO 8601; el PDF las formatea.
			const fechaEmisionIso = toIsoFecha(config.fechaEmision || voucherData.fechaEmision);
			const fechaVencimientoIso =
				toIsoFecha(config.fechaVencimiento || voucherData.fechaVencimiento) || fechaEmisionIso;
			const registration = {
				fecha_de_emision:
					toIsoFechaHora(fechaEmisionIso, voucherData.horaEmision) || voucherData.fechaEmision,
				cliente: voucherData.cliente?.nombre ?? 'Clientes Varios',
				numero_comprobante: voucherData.numeroCompleto,
				serie: voucherData.serie,
				correlativo: voucherData.correlativo,
				establecimiento: voucherData.establecimiento,
				tipo_comprobante: voucherData.tipoComprobante,
				moneda: voucherData.moneda,
				tipo_cambio: voucherData.tipoCambio,
				estado_pago: voucherData.estadoPago,
				pago_inicial:
					voucherData.montoPagado > 0
						? Math.min(voucherData.montoPagado, voucherData.total)
						: undefined,
				metodo_pago: voucherData.metodoPago || 'Efectivo',
				forma_pago: voucherData.condicionPago || 'Contado',
				fecha_vencimiento: fechaVencimientoIso,
				emisor_ruc: empresa.ruc,
				emisor_razon_social: empresa.razon_social,
				emisor_ubigeo: empresa.ubigeo || '',
				emisor_direccion: formatearDireccionFiscal(empresa),
				receptor_tipo_doc: voucherData.cliente?.tipoDocumento || '0',
				receptor_num_doc: voucherData.cliente?.numeroDocumento || '0',
				tipo_operacion: config.tipoOperacion || '0101',
				tasa_icbper: get(icbperStore),
				// El precio ya incluye IGV; el backend desglosa base + IGV por afectación.
				items: voucherData.items.map((item) => ({
					unidad: item.unidad,
					cantidad: item.cantidad,
					precio_unitario: item.precioUnitario,
					total: item.total,
					afectacion: item.afectacion,
					tiene_icbper: item.tieneIcbper,
					descripcion: item.descripcion
				})),
				cuotas:
					config.tipoPago === 'Credito' && config.cuotasCredito && config.cuotasCredito.length > 0
						? config.cuotasCredito
						: []
			};

			// Precalcular el hash para mostrar el QR en la vista previa (antes de confirmar).
			// Si falla, se abre igualmente sin QR; el QR aparecerá al confirmar.
			let hashCpe: string | undefined;
			try {
				hashCpe = await voucherClient.previewVoucherHash(registration);
			} catch {
				// No bloquear el flujo si el hash previo falla
			}

			// Construir los datos de impresión con el hash pre-calculado
			previewPrintable = mapToPrintableData(voucherData, papelSeleccionado, hashCpe);
			previewRegistration = registration;
			previewPaperFormat = papelSeleccionado;
			previewOpen = true;
			onClose(); // Cerrar el modal de selección de formato
		} catch (e) {
			estado = 'error';
			mensaje = e instanceof Error ? e.message : String(e);
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Tipo de formato">
	<div class="grid w-140 max-w-full gap-4 p-4 text-brand-text-secondary">
		<!-- Elección de formato -->
		<div>
			<div class="grid grid-cols-3 gap-2">
				{#each formatos as formato (formato.value)}
					<button
						type="button"
						class="flex cursor-pointer flex-col items-start gap-1 rounded-sm border p-3 text-left transition-colors {formatoSeleccionado ===
						formato.value
							? 'border-brand-border-sky bg-brand-bg-hover text-brand-text-primary'
							: 'border-brand-border hover:border-brand-border-sky hover:bg-brand-bg-hover'}"
						onclick={() => (formatoSeleccionado = formato.value)}
					>
						<span class="flex items-center gap-2">
							{#if formato.value === 'pdf'}
								<IconFileText size={18} class="text-blue-400" />
							{:else if formato.value === 'xml'}
								<IconFileCode size={18} class="text-blue-400" />
							{:else}
								<IconDownload size={18} class="text-blue-400" />
							{/if}
							<span class="font-medium">{formato.label}</span>
						</span>
						<span class="text-xs">{formato.descripcion}</span>
					</button>
				{/each}
			</div>
		</div>

		<!-- Tamaño de papel (solo cuando se elige PDF) -->
		{#if formatoSeleccionado === 'pdf' || formatoSeleccionado === 'ambos'}
			<div>
				<span class="mb-2 block text-sm font-medium">Tamaño de papel</span>
				<div class="grid grid-cols-2 gap-2">
					<button
						type="button"
						class="flex cursor-pointer items-center gap-2 rounded-sm border p-2.5 text-left text-sm transition-colors {papelSeleccionado ===
						'a4'
							? 'border-brand-border-sky bg-brand-bg-hover text-brand-text-primary'
							: 'border-brand-border hover:border-brand-border-sky hover:bg-brand-bg-hover'}"
						onclick={() => (papelSeleccionado = 'a4')}
					>
						<IconFile size={16} class="text-blue-400" />
						<span>
							<span class="block font-medium">A4</span>
							<span class="text-xs opacity-70">Factura/boleta oficial</span>
						</span>
					</button>
					<button
						type="button"
						class="flex cursor-pointer items-center gap-2 rounded-sm border p-2.5 text-left text-sm transition-colors {papelSeleccionado ===
						'ticket80mm'
							? 'border-brand-border-sky bg-brand-bg-hover text-brand-text-primary'
							: 'border-brand-border hover:border-brand-border-sky hover:bg-brand-bg-hover'}"
						onclick={() => (papelSeleccionado = 'ticket80mm')}
					>
						<IconReceipt size={16} class="text-blue-400" />
						<span>
							<span class="block font-medium">Ticket 80mm</span>
							<span class="text-xs opacity-70">Impresora térmica</span>
						</span>
					</button>
				</div>
			</div>
		{/if}

		<!-- Advertencias -->
		{#if sinItems}
			<div class="flex items-center gap-2 text-sm text-brand-text-warning">
				<IconAlertTriangle size={16} />
				<span>No hay productos en la venta. Agrega al menos un ítem antes de continuar.</span>
			</div>
		{/if}

		{#if sinRucEnFactura}
			<div class="flex items-center gap-2 text-sm text-brand-text-error">
				<IconAlertTriangle size={16} class="shrink-0" />
				<span
					>Para emitir una Factura Electrónica es obligatorio seleccionar un cliente con RUC válido.</span
				>
			</div>
		{/if}

		{#if documentoReceptorInvalido}
			<div class="flex items-center gap-2 text-sm text-brand-text-error">
				<IconAlertTriangle size={16} class="shrink-0" />
				<span>{documentoReceptorInvalido}</span>
			</div>
		{/if}

		{#if sinTipoCambio}
			<div class="flex items-center gap-2 text-sm text-brand-text-error">
				<IconAlertTriangle size={16} class="shrink-0" />
				<span>Para comprobantes en moneda extranjera debes indicar el tipo de cambio.</span>
			</div>
		{/if}

		{#if estado === 'error'}
			<div class="flex items-center gap-2 text-sm text-brand-text-error">
				<IconAlertTriangle size={16} />
				<span>{mensaje}</span>
			</div>
		{/if}

		<!-- Acciones -->
		<div class="flex items-center justify-end gap-2 pt-3">
			<Button variant="outline" onclick={onClose}>
				{#snippet children()}
					Cancelar
				{/snippet}
			</Button>
			<Button
				variant="primary"
				onclick={abrirPreview}
				disabled={estado === 'preparando' ||
					sinItems ||
					sinRucEnFactura ||
					sinDocumentoInvalido ||
					sinTipoCambio}
			>
				{#snippet children()}
					<IconEye size={16} />
					{estado === 'preparando' ? 'Preparando...' : 'Ver previsualización'}
				{/snippet}
			</Button>
		</div>
	</div>
</Modal>

{#if previewOpen && previewPrintable}
	<VoucherPreviewModal
		bind:isOpen={previewOpen}
		onClose={cerrarPreview}
		printable={previewPrintable}
		registration={previewRegistration}
		paperFormat={previewPaperFormat}
	/>
{/if}
