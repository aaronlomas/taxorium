<script lang="ts">
	import { onMount } from 'svelte';
	import { IconCash, IconPlus, IconTrash } from '@tabler/icons-svelte';
	import {
		Badge,
		Button,
		Number as NumberInput,
		Scroll,
		Search,
		Select
	} from '$lib/components/core/primitives';
	import {
		getRecentProductIds,
		productsStore,
		rememberRecentProduct,
		type Product
	} from '$lib/features/products';
	import {
		catalogoStore,
		seriesOptionsPorTipo,
		tiposComprobanteOperacionOptions
	} from '$lib/features/catalogos';
	import { customersStore, esClienteVarios, type Customer } from '$lib/features/customers';
	import { salesStore } from '$lib/features/sales';
	import { icbperStore } from '$lib/features/settings';
	import { cashStore } from '$lib/features/cash';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { calculateSalesTaxes } from '$lib/components/ui/features/sales/panel/salesTaxes';
	import {
		buildVoucherData,
		formatoMetodoPago
	} from '$lib/components/ui/features/vouchers/services/voucherGenerator';
	import {
		DEFAULT_VOUCHER_CONFIG,
		toIsoFecha,
		toIsoFechaHora,
		type VoucherConfig
	} from '$lib/components/ui/features/vouchers/state/voucherContext';
	import { voucherClient, type CreateVoucherPayload } from '$lib/features/vouchers';
	import {
		cargarEmpresaRemota,
		empresaActual,
		formatearDireccionFiscal
	} from '$lib/features/company';
	import { extractErrorMessage } from '$lib/utilities/errors';
	import { validateField } from '$lib/components/core/validation';

	const MEDIOS_PAGO = [
		{ value: '008', label: 'Efectivo' },
		{ value: '006', label: 'Tarjeta Visa (Crédito)' },
		{ value: '005', label: 'Tarjeta Visa (Débito)' },
		{ value: '003', label: 'Transferencia / Yape / Plin' }
	];

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$',
		EUR: '€'
	};

	let busqueda = $state('');
	let tipoComprobante = $state('03');
	let clienteId = $state<number | string>('');
	let serie = $state('');
	let medioSeleccionado = $state('008');
	let fondoCaja = $state<number | string>(0);
	let abriendoCaja = $state(false);
	let emitiendo = $state(false);
	let error = $state('');
	let exito = $state('');
	let recientes = $state<number[]>([]);

	onMount(() => {
		recientes = getRecentProductIds();
		void Promise.allSettled([
			catalogoStore.load(),
			productsStore.load(),
			customersStore.load(),
			cashStore.load()
		]);
	});

	const hayBusqueda = $derived(busqueda.trim().length > 0);

	const productosFiltrados = $derived.by(() => {
		const q = busqueda.trim().toLowerCase();
		if (!q) {
			const porId = new Map($productsStore.map((p) => [p.id, p]));
			return recientes.map((id) => porId.get(id)).filter((p): p is Product => Boolean(p?.activo));
		}
		return $productsStore
			.filter((p) => {
				if (!p.activo) return false;
				return [p.nombre, p.codigo_interno, p.marca, p.categoria].some((valor) =>
					(valor ?? '').toLowerCase().includes(q)
				);
			})
			.sort((a, b) => a.nombre.localeCompare(b.nombre, 'es'))
			.slice(0, 40);
	});

	const taxes = $derived(
		calculateSalesTaxes($salesStore, $catalogoStore.afectacionesVenta, $icbperStore)
	);
	const moneda = $derived($salesStore[0]?.moneda ?? 'PEN');
	const symbol = $derived(CURRENCY_SYMBOL[moneda] ?? 'S/');

	const clientesOptions = $derived(
		$customersStore
			.filter((c) =>
				tipoComprobante === '01' ? c.tipo_documento === 'RUC' : c.tipo_documento !== 'RUC'
			)
			.map((c) => ({
				value: c.id,
				label: esClienteVarios(c)
					? c.nombre
					: `${c.tipo_documento} ${c.numero_documento} - ${c.nombre}`
			}))
	);

	const seriesDisponibles = $derived($seriesOptionsPorTipo(tipoComprobante));

	const clienteSeleccionado: Customer | null = $derived(
		$customersStore.find((c) => String(c.id) === String(clienteId)) ?? null
	);

	const sesionCaja = $derived($cashStore.sesionActiva);
	const requiereAbrirCaja = $derived($cashStore.moduloActivo && !sesionCaja);

	$effect(() => {
		if (seriesDisponibles.length > 0) {
			if (!seriesDisponibles.some((s) => String(s.value) === serie)) {
				serie = String(seriesDisponibles[0].value);
			}
		} else {
			const respaldo = tipoComprobante === '03' ? 'B001' : 'F001';
			if (serie !== respaldo) serie = respaldo;
		}
	});

	$effect(() => {
		const clientes = $customersStore;
		const tipo = tipoComprobante;
		const actualId = clienteId;
		const actual = clientes.find((c) => String(c.id) === String(actualId));
		const cumpleFiltro = actual
			? tipo === '01'
				? actual.tipo_documento === 'RUC'
				: actual.tipo_documento !== 'RUC'
			: false;

		if (actual && cumpleFiltro) return;

		let siguiente: number | string = '';
		if (tipo !== '01') {
			const varios = clientes.find((c) => esClienteVarios(c));
			siguiente = varios?.id ?? '';
		}

		if (String(actualId) !== String(siguiente)) {
			clienteId = siguiente;
		}
	});

	function agregarProducto(p: Product) {
		salesStore.add({
			productoId: p.id,
			descripcion: p.nombre,
			unidad: p.codigo_unidad || 'NIU',
			cantidad: 1,
			precioUnitario: p.precio_unitario_venta,
			subtotal: p.precio_unitario_venta,
			total: p.precio_unitario_venta,
			afectacion: p.afectacion_venta || '20',
			tieneIcbper: p.tiene_icbper ?? false,
			moneda: p.moneda
		});
		recientes = rememberRecentProduct(p.id);
		error = '';
		exito = '';
	}

	function quitarItem(id: number) {
		salesStore.remove(id);
	}

	function limpiarCarrito() {
		salesStore.clear();
	}

	async function abrirCaja() {
		const monto = Number(fondoCaja);
		if (!Number.isFinite(monto) || monto < 0) {
			error = 'El fondo inicial debe ser 0 o superior.';
			return;
		}

		abriendoCaja = true;
		error = '';
		exito = '';
		try {
			await cashStore.abrirCaja({
				nombre: $sellerAuth?.dominio || 'Caja móvil',
				vendedor_id: $sellerAuth?.id ?? null,
				vendedor_nombre: $sellerAuth?.nombres || $sellerAuth?.usuario || 'Vendedor',
				monto_apertura: monto
			});
			exito = 'Caja abierta correctamente.';
		} catch (e) {
			error = extractErrorMessage(e, 'No se pudo abrir la caja.');
		} finally {
			abriendoCaja = false;
		}
	}

	async function cobrar() {
		if ($salesStore.length === 0) {
			error = 'Agrega al menos un producto.';
			return;
		}

		const cliente = clienteSeleccionado;

		if (tipoComprobante === '01') {
			if (!cliente || cliente.tipo_documento !== 'RUC') {
				error = 'Para emitir una factura debes seleccionar un cliente con RUC.';
				return;
			}
			if (!cliente.numero_documento?.trim()) {
				error = 'Debes registrar el RUC del cliente.';
				return;
			}
			const rucCheck = validateField('ruc', cliente.numero_documento);
			if (!rucCheck.valid) {
				error = rucCheck.message || 'RUC Inválido.';
				return;
			}
		}

		if (cliente?.tipo_documento === 'RUC' || cliente?.tipo_documento === 'DNI') {
			const regla = cliente.tipo_documento === 'RUC' ? 'ruc' : 'dni';
			if (cliente.tipo_documento === 'RUC' && !cliente.numero_documento?.trim()) {
				error = 'Debes registrar el RUC del cliente.';
				return;
			}
			const check = validateField(regla, cliente.numero_documento ?? '');
			if (!check.valid) {
				error = check.message || `${cliente.tipo_documento} inválido.`;
				return;
			}
		}

		if (requiereAbrirCaja) {
			error = 'Primero abre la caja para registrar la venta.';
			return;
		}

		emitiendo = true;
		error = '';
		exito = '';

		try {
			const empresa = (await cargarEmpresaRemota()) ?? empresaActual();
			if (!empresa?.ruc) {
				throw new Error('No se pudieron obtener los datos de la empresa emisora.');
			}

			const config: VoucherConfig = {
				...DEFAULT_VOUCHER_CONFIG,
				tipoComprobante,
				clienteId: cliente?.id ?? '',
				serie,
				establecimiento: '0000',
				tipoOperacion: '0101',
				moneda: $salesStore[0]?.moneda ?? 'PEN',
				tipoPago: 'Contado',
				medioPago: medioSeleccionado,
				medioPagoLabel: formatoMetodoPago(medioSeleccionado),
				fechaEmision: '',
				fechaVencimiento: '',
				infoAdicional: '',
				montoRecibido: taxes.totalPagable.toFixed(2)
			};

			let correlativo: number | undefined;
			try {
				correlativo = await voucherClient.getNextCorrelativo(config.serie);
			} catch {
				// Sin correlativo remoto: buildVoucherData usa su respaldo de sesión.
			}

			const voucherData = buildVoucherData(
				config,
				empresa,
				$salesStore,
				cliente,
				correlativo,
				$icbperStore
			);

			const fechaEmisionIso = toIsoFecha(config.fechaEmision || voucherData.fechaEmision);
			const registration: CreateVoucherPayload = {
				fecha_de_emision:
					toIsoFechaHora(fechaEmisionIso, voucherData.horaEmision) || voucherData.fechaEmision,
				cliente: voucherData.cliente?.nombre ?? 'Clientes Varios',
				numero_comprobante: voucherData.numeroCompleto,
				serie: voucherData.serie,
				correlativo: voucherData.correlativo,
				establecimiento: voucherData.establecimiento,
				tipo_comprobante: voucherData.tipoComprobante,
				moneda: voucherData.moneda,
				tipo_cambio: voucherData.tipoCambio || undefined,
				estado_pago: voucherData.estadoPago,
				pago_inicial:
					voucherData.montoPagado > 0
						? Math.min(voucherData.montoPagado, voucherData.total)
						: undefined,
				metodo_pago: voucherData.metodoPago || 'Efectivo',
				forma_pago: 'Contado',
				fecha_vencimiento: fechaEmisionIso,
				emisor_ruc: empresa.ruc,
				emisor_razon_social: empresa.razon_social,
				emisor_ubigeo: empresa.ubigeo || '',
				emisor_direccion: formatearDireccionFiscal(empresa),
				receptor_tipo_doc: voucherData.cliente?.tipoDocumento || '0',
				receptor_num_doc: voucherData.cliente?.numeroDocumento || '0',
				tipo_operacion: '0101',
				tasa_icbper: $icbperStore,
				items: voucherData.items.map((item) => ({
					unidad: item.unidad,
					cantidad: item.cantidad,
					precio_unitario: item.precioUnitario,
					total: item.total,
					afectacion: item.afectacion,
					tiene_icbper: item.tieneIcbper,
					descripcion: item.descripcion
				})),
				cuotas: []
			};

			const voucher = await voucherClient.createVoucher(registration);
			exito = `Comprobante ${voucher.numero_comprobante} emitido correctamente.`;
			salesStore.clear();
			if ($cashStore.moduloActivo) void cashStore.refresh();
		} catch (e) {
			error = extractErrorMessage(e, 'No se pudo emitir el comprobante.');
		} finally {
			emitiendo = false;
		}
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	<Scroll orientation="vertical" class="min-h-0 flex-1" contentClass="flex flex-col gap-3 p-3 pb-6">
		{#if error}
			<div
				role="alert"
				class="rounded-lg border border-red-500/20 bg-red-500/10 px-3 py-2 text-sm text-red-400"
			>
				{error}
			</div>
		{/if}

		{#if exito}
			<div
				role="status"
				class="rounded-lg border border-emerald-500/20 bg-emerald-500/10 px-3 py-2 text-sm text-emerald-400"
			>
				{exito}
			</div>
		{/if}

		<!-- Productos -->
		<section
			class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<div class="flex items-center justify-between gap-2">
				<h2 class="text-sm font-semibold text-brand-text-primary">Productos</h2>
				<span class="text-xs text-brand-text-secondary">
					{#if hayBusqueda}
						{productosFiltrados.length} resultados
					{:else}
						Últimos 2 usados
					{/if}
				</span>
			</div>

			<Search bind:value={busqueda} placeholder="Buscar producto..." />

			<Scroll orientation="vertical" class="max-h-52 min-h-0" contentClass="flex flex-col gap-1">
				{#if $productsStore.length === 0}
					<p class="px-2 py-3 text-center text-xs text-brand-text-secondary">
						No hay productos disponibles.
					</p>
				{:else if productosFiltrados.length === 0}
					<p class="px-2 py-3 text-center text-xs text-brand-text-secondary">
						{#if hayBusqueda}
							No se encontraron productos disponibles.
						{:else}
							Busca un producto en el buscador para agregarlo.
						{/if}
					</p>
				{:else}
					{#each productosFiltrados as p (p.id)}
						<button
							type="button"
							class="flex items-center justify-between gap-2 rounded-lg border border-brand-border bg-brand-bg-secondary px-3 py-2 text-left active:bg-brand-bg-hover"
							onclick={() => agregarProducto(p)}
						>
							<span class="min-w-0 flex-1">
								<span class="block truncate text-sm font-medium text-brand-text-primary">
									{p.nombre}
								</span>
								{#if p.codigo_interno}
									<span class="block truncate text-xs text-brand-text-secondary">
										{p.codigo_interno}
									</span>
								{/if}
							</span>
							<span
								class="flex shrink-0 items-center gap-1 text-sm font-semibold text-brand-text-primary"
							>
								<IconPlus size={15} class="text-brand-text-secondary" />
								{CURRENCY_SYMBOL[p.moneda] ?? 'S/'}{p.precio_unitario_venta.toFixed(2)}
							</span>
						</button>
					{/each}
				{/if}
			</Scroll>
		</section>

		<!-- Carrito -->
		<section
			class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<div class="flex items-center justify-between gap-2">
				<div class="flex items-center gap-2">
					<h2 class="text-sm font-semibold text-brand-text-primary">Carrito</h2>
					<Badge variant="basic">{$salesStore.length}</Badge>
				</div>
				{#if $salesStore.length > 0}
					<Button variant="outline" size="sm" onclick={limpiarCarrito}>Limpiar</Button>
				{/if}
			</div>

			{#if $salesStore.length === 0}
				<p
					class="rounded-lg border border-dashed border-brand-border px-3 py-4 text-center text-xs text-brand-text-secondary"
				>
					Agrega productos para iniciar la venta.
				</p>
			{:else}
				<div class="flex flex-col gap-1">
					{#each $salesStore as item (item.id)}
						<div
							class="flex items-center justify-between gap-2 rounded-lg border border-brand-border bg-brand-bg-secondary px-3 py-2"
						>
							<p class="min-w-0 flex-1 truncate text-sm font-medium text-brand-text-primary">
								{item.descripcion}
							</p>
							<div class="flex shrink-0 items-center gap-2">
								<span class="font-mono text-sm font-semibold text-brand-text-primary">
									{item.total.toFixed(2)}
								</span>
								<button
									type="button"
									aria-label="Quitar producto"
									class="rounded-md p-1 text-brand-text-secondary hover:bg-brand-bg-hover hover:text-red-400 active:bg-brand-bg-hover"
									onclick={() => quitarItem(item.id)}
								>
									<IconTrash size={16} />
								</button>
							</div>
						</div>
					{/each}
				</div>
			{/if}

			<div class="flex flex-col gap-1 border-t border-brand-border pt-2">
				{#if taxes.opGravadas > 0}
					<div class="flex items-center justify-between text-xs text-brand-text-secondary">
						<span>Op. gravadas</span>
						<span class="font-mono">{symbol} {taxes.opGravadas.toFixed(2)}</span>
					</div>
				{/if}
				{#if taxes.igv > 0}
					<div class="flex items-center justify-between text-xs text-brand-text-secondary">
						<span>IGV</span>
						<span class="font-mono">{symbol} {taxes.igv.toFixed(2)}</span>
					</div>
				{/if}
				{#if taxes.icbper > 0}
					<div class="flex items-center justify-between text-xs text-brand-text-secondary">
						<span>ICBPER</span>
						<span class="font-mono">{symbol} {taxes.icbper.toFixed(2)}</span>
					</div>
				{/if}
				<div class="flex items-center justify-between gap-2 pt-1">
					<span class="text-sm font-medium text-brand-text-primary">Total a pagar</span>
					<span
						class="font-mono text-lg font-bold {$salesStore.length > 0
							? 'text-emerald-400'
							: 'text-brand-text-primary'}"
					>
						{symbol}
						{taxes.totalPagable.toFixed(2)}
					</span>
				</div>
			</div>
		</section>

		<!-- Comprobante -->
		<section
			class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
		>
			<h2 class="text-sm font-semibold text-brand-text-primary">Comprobante</h2>
			<Select
				label="Comprobante"
				options={$tiposComprobanteOperacionOptions}
				bind:value={tipoComprobante}
			/>
			<Select label="Serie" options={seriesDisponibles} bind:value={serie} />
			<Select
				label="Cliente"
				options={clientesOptions}
				bind:value={clienteId}
				search
				placeholder="Seleccionar cliente..."
			/>
			<Select label="Método de pago" options={MEDIOS_PAGO} bind:value={medioSeleccionado} />
		</section>

		<!-- Caja -->
		{#if requiereAbrirCaja}
			<section class="flex flex-col gap-2 rounded-xl border border-amber-500/20 bg-amber-500/5 p-3">
				<h2 class="text-sm font-semibold text-amber-400">Caja</h2>
				<p class="text-xs text-brand-text-secondary">
					Control de caja activo: debes aperturar caja antes de vender.
				</p>
				<NumberInput label="Fondo inicial (S/)" bind:value={fondoCaja} min={0} step={0.5} />
				<Button variant="outline" onclick={abrirCaja} disabled={abriendoCaja} class="w-full">
					{abriendoCaja ? 'Abriendo caja...' : 'Abrir caja'}
				</Button>
			</section>
		{:else if sesionCaja}
			<div
				class="flex items-center gap-2 rounded-lg border border-emerald-500/20 bg-emerald-500/10 px-3 py-2 text-xs text-emerald-400"
			>
				<IconCash size={16} />
				<span>Caja abierta: {sesionCaja.nombre}</span>
			</div>
		{/if}

		<Button
			variant="primary"
			size="lg"
			class="w-full"
			disabled={emitiendo || $salesStore.length === 0 || requiereAbrirCaja}
			onclick={cobrar}
		>
			{emitiendo ? 'Emitiendo...' : 'Enviar comprobante'}
		</Button>
	</Scroll>
</div>
