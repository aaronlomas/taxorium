<script lang="ts">
	import { IconArrowRight, IconDeviceFloppy, IconPlus, IconTrash } from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import Switch from '$lib/components/core/primitives/actions/Switch.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import InputDate from '$lib/components/core/primitives/forms/InputDate.svelte';
	import InputTextarea from '$lib/components/core/primitives/forms/InputTextarea.svelte';
	import NumberField from '$lib/components/core/primitives/forms/Number.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import { isValidField } from '$lib/components/core/validation';
	import { draftsStore } from '$lib/core/drafts';
	import type { BorradorTipo, CreateBorradorPayload } from '$lib/core/drafts/types';
	import { customersStore } from '$lib/features/customers';
	import type { Customer } from '$lib/features/customers';
	import { productsStore } from '$lib/features/products';
	import type { Product } from '$lib/features/products';
	import {
		aPayloadItem,
		calcularTotales,
		crearItemFormulario,
		type ItemFormulario
	} from './formulario';
	import {
		formatearMonto,
		OPCIONES_AFECTACION,
		OPCIONES_FORMA_PAGO,
		OPCIONES_MONEDA,
		OPCIONES_TIPO_CREACION,
		OPCIONES_TIPO_DOCUMENTO
	} from './opciones';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
	}

	let { isOpen = $bindable(), onClose }: Props = $props();

	let tipo = $state<BorradorTipo>('cotizacion');
	let usarClienteRegistrado = $state(false);
	let clienteId = $state<number | ''>('');
	let clienteNombre = $state('CLIENTES VARIOS');
	let clienteNumDoc = $state('');
	let clienteTipoDoc = $state<'1' | '6'>('1');
	let clienteDireccion = $state('');
	let formaPago = $state<'Contado' | 'Crédito'>('Contado');
	let moneda = $state<'PEN' | 'USD'>('PEN');
	let observaciones = $state('');
	let conVencimiento = $state(false);
	let fechaVencimiento = $state('');
	let items = $state<ItemFormulario[]>([crearItemFormulario()]);
	let guardando = $state(false);
	let aviso = $state<{
		tone: 'info' | 'warning' | 'success' | 'danger';
		title: string;
		texto: string;
	} | null>(null);

	function avisar(texto: string, title = 'Validación', tone: 'warning' | 'danger' = 'warning') {
		aviso = { tone, title, texto };
	}

	const clientesOpciones = $derived(
		$customersStore.map((cliente) => ({ value: cliente.id, label: cliente.nombre }))
	);
	const productosOpciones = $derived(
		$productsStore.map((producto) => ({ value: producto.id, label: producto.nombre }))
	);
	const totales = $derived(calcularTotales(items));
	const simbolo = $derived(moneda === 'PEN' ? 'S/' : 'US$');

	function reiniciarFormulario() {
		tipo = 'cotizacion';
		usarClienteRegistrado = false;
		clienteId = '';
		clienteNombre = 'CLIENTES VARIOS';
		clienteNumDoc = '';
		clienteTipoDoc = '1';
		clienteDireccion = '';
		formaPago = 'Contado';
		moneda = 'PEN';
		observaciones = '';
		conVencimiento = false;
		fechaVencimiento = '';
		items = [crearItemFormulario()];
		aviso = null;
	}

	$effect(() => {
		if (isOpen) reiniciarFormulario();
	});

	$effect(() => {
		if (!isOpen) return;
		void productsStore.load();
		void customersStore.load();
	});

	$effect(() => {
		if (!usarClienteRegistrado || clienteId === '') return;
		const cliente = $customersStore.find((c: Customer) => c.id === Number(clienteId));
		if (!cliente) return;

		clienteNombre = cliente.nombre;
		clienteNumDoc = cliente.numero_documento;
		clienteTipoDoc = cliente.tipo_documento === 'RUC' ? '6' : '1';
		clienteDireccion = cliente.direccion ?? '';
	});

	$effect(() => {
		if (!usarClienteRegistrado) clienteId = '';
	});

	function agregarItem() {
		items = [...items, crearItemFormulario()];
	}

	function eliminarItem(index: number) {
		if (items.length > 1) {
			items = items.filter((_, indice) => indice !== index);
		}
	}

	function aplicarProducto(index: number) {
		const item = items[index];
		const producto = $productsStore.find((p: Product) => p.id === Number(item?.producto_id));
		if (!producto) return;

		items = items.map((fila, indice) =>
			indice === index
				? {
						...fila,
						descripcion: producto.nombre,
						codigo_unidad: producto.codigo_unidad,
						precio_unitario: producto.precio_unitario_venta,
						afectacion_venta: (producto.afectacion_venta === '20' ||
						producto.afectacion_venta === '30'
							? producto.afectacion_venta
							: '10') as ItemFormulario['afectacion_venta']
					}
				: fila
		);
	}

	function validar(): boolean {
		if (!items.some((item) => item.descripcion.trim())) {
			avisar('Agregue al menos una línea con descripción.', 'Datos incompletos', 'warning');
			return false;
		}

		if (clienteNumDoc.trim()) {
			const regla = clienteTipoDoc === '6' ? 'ruc' : 'dni';
			if (!isValidField(regla, clienteNumDoc)) {
				avisar(
					`El número de ${clienteTipoDoc === '6' ? 'RUC' : 'DNI'} no es válido.`,
					'Validación',
					'warning'
				);
				return false;
			}
		}

		return true;
	}

	async function guardar() {
		if (guardando || !validar()) return;

		guardando = true;
		try {
			const payload: CreateBorradorPayload = {
				tipo,
				cliente_nombre: clienteNombre.trim() || 'CLIENTES VARIOS',
				cliente_num_doc: clienteNumDoc.trim() || undefined,
				cliente_tipo_doc: clienteTipoDoc,
				cliente_direccion: clienteDireccion.trim() || undefined,
				moneda,
				forma_pago: formaPago,
				fecha_vencimiento: conVencimiento ? fechaVencimiento : undefined,
				observaciones: observaciones.trim() || undefined,
				items: items
					.filter((item) => item.descripcion.trim())
					.map((item) => aPayloadItem(item, $productsStore))
			};

			const creado = await draftsStore.crear(payload);
			if (creado) onClose();
		} finally {
			guardando = false;
		}
	}
</script>

<Modal {isOpen} {onClose} title="Nuevo documento comercial" variant="default">
	<div class="flex min-h-0 flex-1 flex-col">
		<Scroll
			orientation="vertical"
			class="min-h-0 flex-1"
			contentClass="flex flex-col gap-3 px-2 py-2"
		>
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
				<Select label="Tipo de documento" options={OPCIONES_TIPO_CREACION} bind:value={tipo} />
				<Select label="Moneda" options={OPCIONES_MONEDA} bind:value={moneda} />
				<Select label="Forma de pago" options={OPCIONES_FORMA_PAGO} bind:value={formaPago} />
			</div>

			<div class="grid grid-cols-1 gap-3 border-t border-brand-border pt-3 sm:grid-cols-2">
				<Switch
					label="Seleccionar cliente registrado"
					description="Buscar en el catálogo de clientes"
					bind:checked={usarClienteRegistrado}
				/>
				<Check label="El documento tiene fecha de vencimiento" bind:checked={conVencimiento} />
			</div>

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
				{#if usarClienteRegistrado}
					<div class="sm:col-span-2">
						<Select
							label="Cliente"
							options={clientesOpciones}
							bind:value={clienteId}
							placeholder="Buscar cliente..."
							search
						/>
					</div>
				{:else}
					<Input label="Nombre del cliente" bind:value={clienteNombre} required />
				{/if}
				<Select
					label="Tipo de documento"
					options={OPCIONES_TIPO_DOCUMENTO}
					bind:value={clienteTipoDoc}
				/>
				<Input
					label="Nro. documento"
					bind:value={clienteNumDoc}
					validation={clienteTipoDoc === '6' ? 'ruc' : 'dni'}
					placeholder="Opcional"
				/>
				<Input label="Dirección" bind:value={clienteDireccion} placeholder="Opcional" />
			</div>

			{#if conVencimiento}
				<div class="w-60">
					<InputDate label="Fecha de vencimiento" bind:value={fechaVencimiento} />
				</div>
			{/if}

			<section class="flex flex-col gap-2 rounded border border-brand-border p-2">
				<div class="flex items-center justify-between">
					<h4 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
						Líneas del documento
					</h4>
					<Hint text="Agregar línea" side="bottom" align="end">
						<Button variant="secondary" size="sm" double onclick={agregarItem}>
							<IconPlus size={14} />
							Agregar
						</Button>
					</Hint>
				</div>

				<div class="flex flex-col gap-2">
					{#each items as item, index (item.clave)}
						<div class="grid grid-cols-12 items-start gap-2 rounded border border-brand-border p-2">
							<div class="col-span-12 lg:col-span-3">
								<Select
									label="Producto"
									options={productosOpciones}
									bind:value={item.producto_id}
									placeholder="Opcional"
									search
								/>
								{#if item.producto_id !== ''}
									<div class="mt-1 flex justify-end">
										<Hint text="Aplicar producto seleccionado" side="top">
											<Button
												variant="outline"
												size="sm"
												aria-label="Aplicar producto"
												onclick={() => aplicarProducto(index)}
											>
												<IconArrowRight size={14} />
											</Button>
										</Hint>
									</div>
								{/if}
							</div>
							<div class="col-span-12 lg:col-span-3">
								<Input label="Descripción" bind:value={item.descripcion} required />
							</div>
							<div class="col-span-4 lg:col-span-1">
								<NumberField label="Cant." bind:value={item.cantidad} min={0} step={1} />
							</div>
							<div class="col-span-4 lg:col-span-2">
								<NumberField
									label="P. unitario"
									bind:value={item.precio_unitario}
									min={0}
									step={0.01}
									decimals={2}
								/>
							</div>
							<div class="col-span-3 lg:col-span-2">
								<Select
									label="Afectación"
									options={OPCIONES_AFECTACION}
									bind:value={item.afectacion_venta}
								/>
							</div>
							<div class="col-span-1 flex justify-end pt-6">
								<Hint text="Eliminar línea" side="top">
									<Button
										variant="danger"
										size="sm"
										aria-label="Eliminar línea"
										disabled={items.length === 1}
										onclick={() => eliminarItem(index)}
									>
										<IconTrash size={14} />
									</Button>
								</Hint>
							</div>
						</div>
					{/each}
				</div>

				<div class="grid grid-cols-1 gap-2 border-t border-brand-border pt-2 sm:grid-cols-3">
					<div class="flex items-center justify-between gap-2 text-xs text-brand-text-secondary">
						<span>Base gravada</span>
						<Badge variant="info">{simbolo} {formatearMonto(totales.gravado)}</Badge>
					</div>
					<div class="flex items-center justify-between gap-2 text-xs text-brand-text-secondary">
						<span>IGV (18%)</span>
						<Badge variant="warning">{simbolo} {formatearMonto(totales.igv)}</Badge>
					</div>
					<div
						class="flex items-center justify-between gap-2 text-xs font-bold text-brand-text-primary"
					>
						<span>Total</span>
						<Badge variant="success">{simbolo} {formatearMonto(totales.total)}</Badge>
					</div>
				</div>
			</section>

			<InputTextarea
				label="Observaciones / Notas"
				bind:value={observaciones}
				placeholder="Condiciones comerciales, validez de la oferta, etc."
				rows={2}
			/>
		</Scroll>

		<div class="flex shrink-0 justify-end gap-2 border-t border-brand-border p-2">
			<Button variant="outline" size="sm" onclick={onClose} disabled={guardando}>Cancelar</Button>
			<Button variant="primary" size="sm" double onclick={guardar} disabled={guardando}>
				<IconDeviceFloppy size={14} />
				{guardando ? 'Guardando...' : 'Crear documento'}
			</Button>
		</div>
	</div>
</Modal>

{#if aviso}
	<Notifier isOpen={true} tone={aviso.tone} title={aviso.title} onClose={() => (aviso = null)}>
		{aviso.texto}
	</Notifier>
{/if}
