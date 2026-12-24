<script lang="ts">
	import { onMount } from 'svelte';
	import { IconArrowLeft, IconRefresh } from '@tabler/icons-svelte';
	import {
		Badge,
		Button,
		Scroll,
		Search,
		Select,
		type BadgeVariant
	} from '$lib/components/core/primitives';
	import { draftsStore } from '$lib/core/drafts';
	import type { Borrador, BorradorEstado, BorradorTipo } from '$lib/core/drafts/types';

	let busqueda = $state('');
	let filtroTipo = $state<BorradorTipo | 'todos'>('todos');
	let filtroEstado = $state<BorradorEstado | 'todos'>('todos');
	let borradorSeleccionadoId = $state<number | null>(null);

	const OPCIONES_TIPO = [
		{ value: 'todos', label: 'Todos los tipos' },
		{ value: 'cotizacion', label: 'Cotización' },
		{ value: 'proforma', label: 'Proforma' },
		{ value: 'pedido', label: 'Pedido' },
		{ value: 'preventa', label: 'Preventa' },
		{ value: 'borrador', label: 'Borrador' }
	];

	const OPCIONES_ESTADO = [
		{ value: 'todos', label: 'Todos los estados' },
		{ value: 'pendiente', label: 'Pendiente' },
		{ value: 'aprobado', label: 'Aprobado' },
		{ value: 'rechazado', label: 'Rechazado' },
		{ value: 'convertido', label: 'Convertido' },
		{ value: 'anulado', label: 'Anulado' }
	];

	const ETIQUETAS_TIPO: Record<BorradorTipo, string> = {
		cotizacion: 'Cotización',
		proforma: 'Proforma',
		pedido: 'Pedido',
		preventa: 'Preventa',
		borrador: 'Borrador'
	};

	const ETIQUETAS_ESTADO: Record<BorradorEstado, string> = {
		pendiente: 'Pendiente',
		aprobado: 'Aprobado',
		rechazado: 'Rechazado',
		convertido: 'Convertido',
		anulado: 'Anulado'
	};

	onMount(() => {
		void draftsStore.cargar();
	});

	const itemsFiltrados = $derived.by(() => {
		const termino = busqueda.trim().toLowerCase();
		return [...$draftsStore.items]
			.filter((item) => {
				if (filtroTipo !== 'todos' && item.tipo !== filtroTipo) return false;
				if (filtroEstado !== 'todos' && item.estado !== filtroEstado) return false;
				if (!termino) return true;
				const campos = [item.numero, item.cliente_nombre, item.cliente_num_doc ?? ''];
				return campos.some((campo) => campo.toLowerCase().includes(termino));
			})
			.sort((a, b) => {
				const comparacion = a.fecha_emision.localeCompare(b.fecha_emision);
				return comparacion !== 0 ? -comparacion : b.id - a.id;
			});
	});

	const detalle = $derived(
		$draftsStore.selected?.id === borradorSeleccionadoId
			? $draftsStore.selected
			: ($draftsStore.items.find((item) => item.id === borradorSeleccionadoId) ?? null)
	);

	function varianteTipo(tipo: BorradorTipo): BadgeVariant {
		switch (tipo) {
			case 'cotizacion':
				return 'info';
			case 'pedido':
				return 'success';
			case 'proforma':
			case 'preventa':
			case 'borrador':
			default:
				return 'basic';
		}
	}

	function varianteEstado(estado: BorradorEstado): BadgeVariant {
		switch (estado) {
			case 'aprobado':
				return 'success';
			case 'rechazado':
				return 'alert';
			case 'convertido':
				return 'info';
			case 'pendiente':
				return 'warning';
			case 'anulado':
			default:
				return 'basic';
		}
	}

	function formatearFecha(valor?: string | null): string {
		if (!valor) return '-';
		const fecha = valor.split(/[T ]/)[0]?.trim();
		if (!fecha) return '-';
		const partes = fecha.split('-');
		if (partes.length !== 3) return fecha;
		const [anio, mes, dia] = partes;
		return `${dia}/${mes}/${anio}`;
	}

	function formatearMonto(valor?: number | string | null, moneda?: string | null): string {
		const numero = typeof valor === 'number' ? valor : Number(valor ?? 0);
		const monto = (Number.isFinite(numero) ? numero : 0).toFixed(2);
		const codigo = (moneda ?? '').toUpperCase();
		if (codigo === 'PEN') return `S/. ${monto}`;
		if (codigo === 'USD') return `$ ${monto}`;
		return moneda ? `${moneda} ${monto}` : monto;
	}

	async function abrirDetalle(item: Borrador) {
		borradorSeleccionadoId = item.id;
		await draftsStore.seleccionar(item.id);
	}

	function volver() {
		borradorSeleccionadoId = null;
		void draftsStore.seleccionar(null);
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	{#if borradorSeleccionadoId === null}
		<header class="flex shrink-0 items-start justify-between gap-2 px-3 pt-3 pb-2">
			<div class="flex flex-col gap-0.5">
				<h1 class="text-base font-semibold text-brand-text-primary">Cotizaciones</h1>
				<span class="text-xs text-brand-text-secondary">
					{itemsFiltrados.length} documento(s)
				</span>
			</div>
			<Button
				variant="outline"
				size="sm"
				aria-label="Actualizar documentos"
				disabled={$draftsStore.loading}
				onclick={() => void draftsStore.cargar()}
			>
				<IconRefresh size={16} class={$draftsStore.loading ? 'animate-spin' : ''} />
			</Button>
		</header>

		<div class="flex shrink-0 flex-wrap gap-2 px-3 pb-2">
			<Select
				options={OPCIONES_TIPO}
				bind:value={filtroTipo}
				placeholder="Tipo"
				class="min-w-32 flex-1"
				containerClass="min-w-32 flex-1"
			/>
			<Select
				options={OPCIONES_ESTADO}
				bind:value={filtroEstado}
				placeholder="Estado"
				class="min-w-32 flex-1"
				containerClass="min-w-32 flex-1"
			/>
		</div>

		<div class="shrink-0 px-3 pb-2">
			<Search bind:value={busqueda} placeholder="Buscar por número o cliente..." />
		</div>

		<Scroll
			orientation="vertical"
			class="min-h-0 flex-1"
			contentClass="flex flex-col gap-2 p-3 pt-0"
		>
			{#if $draftsStore.loading && $draftsStore.items.length === 0}
				<p class="py-8 text-center text-sm text-brand-text-secondary">Cargando documentos...</p>
			{:else if itemsFiltrados.length === 0}
				<p class="py-8 text-center text-sm text-brand-text-secondary">
					No se encontraron documentos.
				</p>
			{:else}
				{#each itemsFiltrados as item (item.id)}
					<div
						class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
					>
						<div class="flex flex-wrap items-center gap-1.5">
							<span class="font-mono text-sm font-semibold text-brand-text-primary">
								{item.numero}
							</span>
							<Badge variant={varianteTipo(item.tipo)}>{ETIQUETAS_TIPO[item.tipo]}</Badge>
							<Badge variant={varianteEstado(item.estado)}>
								{ETIQUETAS_ESTADO[item.estado]}
							</Badge>
						</div>

						<div class="flex flex-col">
							<span class="text-sm text-brand-text-primary">
								{item.cliente_nombre || 'Cliente sin nombre'}
							</span>
							{#if item.cliente_num_doc}
								<span class="text-xs text-brand-text-secondary">{item.cliente_num_doc}</span>
							{/if}
						</div>

						<div class="flex items-end justify-between gap-2 border-t border-brand-border pt-2">
							<span class="text-xs text-brand-text-secondary">
								{formatearFecha(item.fecha_emision)}
							</span>
							<span class="font-mono text-sm font-semibold text-emerald-400">
								{formatearMonto(item.total, item.moneda)}
							</span>
						</div>

						<Button
							variant="outline"
							size="sm"
							class="w-full"
							onclick={() => void abrirDetalle(item)}
						>
							Ver detalle
						</Button>
					</div>
				{/each}
			{/if}
		</Scroll>
	{:else}
		<header class="flex shrink-0 items-center gap-2 border-b border-brand-border px-3 py-2">
			<Button variant="outline" size="sm" aria-label="Volver a la lista" onclick={volver}>
				<IconArrowLeft size={16} />
				Volver
			</Button>
			<h1 class="min-w-0 flex-1 truncate text-base font-semibold text-brand-text-primary">
				{detalle?.numero ?? 'Documento'}
			</h1>
		</header>

		<Scroll orientation="vertical" class="min-h-0 flex-1" contentClass="flex flex-col gap-3 p-3">
			<section
				class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
			>
				{#if detalle}
					<div class="flex flex-wrap items-center gap-1.5">
						<Badge variant={varianteTipo(detalle.tipo)}>{ETIQUETAS_TIPO[detalle.tipo]}</Badge>
						<Badge variant={varianteEstado(detalle.estado)}>
							{ETIQUETAS_ESTADO[detalle.estado]}
						</Badge>
					</div>

					<div class="flex flex-col">
						<span class="text-sm font-medium text-brand-text-primary">
							{detalle.cliente_nombre || 'Cliente sin nombre'}
						</span>
						{#if detalle.cliente_num_doc}
							<span class="text-xs text-brand-text-secondary">{detalle.cliente_num_doc}</span>
						{/if}
					</div>

					<div class="flex flex-col gap-1 border-t border-brand-border pt-2 text-xs">
						<div class="flex items-center justify-between gap-2">
							<span class="text-brand-text-secondary">Emisión</span>
							<span class="text-brand-text-primary">
								{formatearFecha(detalle.fecha_emision)}
							</span>
						</div>
						{#if detalle.fecha_vencimiento}
							<div class="flex items-center justify-between gap-2">
								<span class="text-brand-text-secondary">Vencimiento</span>
								<span class="text-brand-text-primary">
									{formatearFecha(detalle.fecha_vencimiento)}
								</span>
							</div>
						{/if}
					</div>

					{#if detalle.observaciones}
						<p class="border-t border-brand-border pt-2 text-xs text-brand-text-secondary">
							<span class="font-medium text-brand-text-primary">Observaciones:</span>
							{detalle.observaciones}
						</p>
					{/if}
				{:else}
					<p class="text-sm text-brand-text-secondary">Cargando documento...</p>
				{/if}
			</section>

			<section
				class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
			>
				<h2 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
					Líneas
				</h2>

				{#if $draftsStore.loading && !detalle?.detalles}
					<p class="text-sm text-brand-text-secondary">Cargando detalle...</p>
				{:else if (detalle?.detalles ?? []).length === 0}
					<p class="text-sm text-brand-text-secondary">Sin líneas registradas.</p>
				{:else}
					{#each detalle?.detalles ?? [] as linea, index (linea.id ?? index)}
						<div
							class="flex items-start justify-between gap-2 border-b border-brand-border pb-2 last:border-b-0 last:pb-0"
						>
							<div class="flex min-w-0 flex-1 flex-col gap-0.5">
								<span class="text-sm text-brand-text-primary">{linea.descripcion}</span>
								<span class="text-xs text-brand-text-secondary">
									{linea.cantidad}
									{linea.codigo_unidad} x {formatearMonto(linea.precio_unitario, detalle?.moneda)}
								</span>
							</div>
							<span class="shrink-0 font-mono text-sm font-semibold text-brand-text-primary">
								{formatearMonto(linea.total, detalle?.moneda)}
							</span>
						</div>
					{/each}
				{/if}
			</section>

			{#if detalle}
				<section
					class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
				>
					<div class="flex items-center justify-between gap-2 text-xs">
						<span class="text-brand-text-secondary">Gravado</span>
						<span class="font-mono text-brand-text-primary">
							{formatearMonto(detalle.gravado, detalle.moneda)}
						</span>
					</div>
					<div class="flex items-center justify-between gap-2 text-xs">
						<span class="text-brand-text-secondary">IGV</span>
						<span class="font-mono text-brand-text-primary">
							{formatearMonto(detalle.igv, detalle.moneda)}
						</span>
					</div>
					<div
						class="flex items-center justify-between gap-2 border-t border-brand-border pt-2 text-sm font-semibold"
					>
						<span class="text-brand-text-primary">Total</span>
						<span class="font-mono text-emerald-400">
							{formatearMonto(detalle.total, detalle.moneda)}
						</span>
					</div>
				</section>
			{/if}
		</Scroll>
	{/if}
</div>
