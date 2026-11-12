<script lang="ts">
	import { onMount } from 'svelte';
	import { cashStore, cajasStore, cajasOptions, type CajaSesion } from '$lib/features/cash';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { auth } from '$lib/features/auth';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Switch from '$lib/components/core/primitives/actions/Switch.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import CashMovementModal from './CashMovementModal.svelte';
	import CashCloseModal from './CashCloseModal.svelte';
	import CashSessionDetailModal from './CashSessionDetailModal.svelte';
	import {
		IconCashRegister,
		IconLock,
		IconLockOpen,
		IconPlus,
		IconMinus,
		IconCash,
		IconCreditCard,
		IconDeviceMobile,
		IconBuildingBank,
		IconHistory,
		IconArrowDownLeft,
		IconArrowUpRight,
		IconEye,
		IconArrowRight
	} from '@tabler/icons-svelte';
	import { navegarA } from '$lib/features/navigation';

	// Modales
	let isMovimientoOpen = $state(false);
	let tipoMovimientoDefault = $state<'ingreso' | 'egreso'>('ingreso');
	let isCierreOpen = $state(false);
	let isDetalleOpen = $state(false);
	let sesionParaDetalle = $state<CajaSesion | null>(null);
	let showOptionalFeatureNotice = $state(true);

	// Formulario de apertura de caja
	let nombreCaja = $state('Admin');
	let cajeroNombre = $state('');
	let montoApertura = $state<number | string>(0);
	let notaApertura = $state('');
	let abriendoCaja = $state(false);
	let errorApertura = $state<string | null>(null);

	// Filtro de movimientos
	let filtroMovimientos = $state<'todos' | 'venta' | 'ingreso' | 'egreso'>('todos');
	let pestanaActiva = $state<'turno' | 'historial'>('turno');

	const sesion = $derived($cashStore.sesionActiva);
	const moduloActivo = $derived($cashStore.moduloActivo);
	const movimientos = $derived($cashStore.movimientos);
	const historial = $derived($cashStore.historial);

	$effect(() => {
		if ($sellerAuth?.dominio) {
			nombreCaja = $sellerAuth.dominio;
		} else if ($cajasStore.length > 0) {
			const admin = $cajasStore.find(
				(c) => c.nombre.toLowerCase() === 'admin' || c.nombre.toLowerCase() === 'administrador'
			);
			if (!nombreCaja || nombreCaja === 'CAJA-1') {
				nombreCaja = admin?.nombre || $cajasStore[0].nombre;
			}
		}
	});
	const movimientosFiltrados = $derived.by(() => {
		if (filtroMovimientos === 'todos') return movimientos;
		if (filtroMovimientos === 'venta')
			return movimientos.filter((m) => m.origen === 'venta' || m.origen === 'pago');
		if (filtroMovimientos === 'ingreso')
			return movimientos.filter((m) => m.tipo === 'ingreso' && m.origen === 'manual');
		if (filtroMovimientos === 'egreso') return movimientos.filter((m) => m.tipo === 'egreso');
		return movimientos;
	});

	onMount(async () => {
		await cashStore.load();
		await cashStore.cargarHistorial(30);
		await cajasStore.load();

		if ($sellerAuth?.dominio) {
			nombreCaja = $sellerAuth.dominio;
		} else {
			// Sin sesión de vendedor: pre-seleccionar la caja "Admin" si existe,
			// de lo contrario la primera disponible.
			const admin = $cajasStore.find(
				(c) => c.nombre.toLowerCase() === 'admin' || c.nombre.toLowerCase() === 'administrador'
			);
			nombreCaja = admin?.nombre ?? $cajasStore[0]?.nombre ?? 'Admin';
		}

		// Sugerir nombre del cajero según sesión activa
		const nombreUsuario =
			$sellerAuth?.nombres || $sellerAuth?.usuario || $auth?.user?.email || 'Administrador';
		cajeroNombre = nombreUsuario;
	});

	function abrirModalIngreso() {
		tipoMovimientoDefault = 'ingreso';
		isMovimientoOpen = true;
	}

	function abrirModalEgreso() {
		tipoMovimientoDefault = 'egreso';
		isMovimientoOpen = true;
	}

	function verDetalle(s: CajaSesion) {
		sesionParaDetalle = s;
		isDetalleOpen = true;
	}

	async function handleAbrirCaja() {
		if (!cajeroNombre.trim()) {
			errorApertura = 'Indique el nombre del cajero.';
			return;
		}

		const valApertura = Number(montoApertura);
		if (!Number.isFinite(valApertura) || valApertura < 0) {
			errorApertura = 'El fondo inicial de apertura debe ser 0 o superior.';
			return;
		}

		abriendoCaja = true;
		errorApertura = null;

		try {
			await cashStore.abrirCaja({
				nombre: nombreCaja.trim() || 'Caja Principal',
				vendedor_id: $sellerAuth?.id ?? null,
				vendedor_nombre: cajeroNombre.trim(),
				monto_apertura: valApertura,
				nota_apertura: notaApertura.trim() || undefined
			});
		} catch (e) {
			errorApertura = e instanceof Error ? e.message : String(e);
		} finally {
			abriendoCaja = false;
		}
	}

	async function toggleModuloCaja() {
		await cashStore.setModuloActivo(!moduloActivo);
	}
</script>

<Scroll orientation="vertical" class="h-full min-h-0 bg-brand-bg-secondary">
	<div class="flex flex-col gap-1 text-brand-text-secondary">
		<!-- Switch -->
		<div
			class="flex flex-wrap items-center justify-between gap-3 border-b border-brand-border bg-brand-bg-primary p-2"
		>
			<div
				class="flex items-center gap-2 rounded-md border border-brand-border px-3 py-1.5 text-xs"
			>
				<span class="text-brand-text-secondary">Exigir caja para ventas:</span>
				<Switch
					checked={moduloActivo}
					onChange={toggleModuloCaja}
					title={moduloActivo
						? 'Módulo obligatorio: el POS requiere caja abierta'
						: 'Módulo opcional: el POS puede vender libremente'}
				/>
				<span
					class="font-medium {moduloActivo ? 'text-brand-text-sky' : 'text-brand-text-secondary'}"
				>
					{moduloActivo ? 'Activo' : 'Opcional'}
				</span>
			</div>
		</div>

		{#if !moduloActivo}
			<Notifier
				bind:isOpen={showOptionalFeatureNotice}
				title="Control de Caja opcional"
				tone="info"
			>
				<strong>El Control de Caja es opcional:</strong> puedes vender en el POS libremente sin abrir
				caja. Si abres una caja aquí, los cobros y arqueos se registrarán automáticamente. Puedes activar
				la obligatoriedad con el interruptor superior.
			</Notifier>
		{/if}

		<!-- ── VISTA 1: CAJA ABIERTA (OPERACIÓN Y ARQUEO EN VIVO) ──────── -->
		{#if sesion}
			<!-- Tarjetas de Acciones Rápidas y Resumen del Turno -->
			<div class="grid grid-cols-1 gap-3 lg:grid-cols-4">
				<!-- Tarjeta Principal: Saldo en Efectivo (Cajón) -->
				<div
					class="rounded-lg border border-emerald-500/30 bg-linear-to-br from-emerald-950/40 to-brand-bg-secondary p-4 shadow-sm lg:col-span-2"
				>
					<div class="flex items-center justify-between">
						<span class="text-xs font-semibold tracking-wider text-emerald-400 uppercase">
							Efectivo Esperado en Cajón (Sencillo + Ventas)
						</span>
						<IconCash size={20} class="text-emerald-400" />
					</div>
					<div class="mt-2 text-3xl font-extrabold text-white">
						S/ {sesion.saldo_actual_efectivo.toFixed(2)}
					</div>
					<div class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-emerald-300/80">
						<span>Fondo inicial: S/ {sesion.monto_apertura.toFixed(2)}</span>
						<span>•</span>
						<span>Cobrado en efvo: +S/ {sesion.total_ventas_efectivo.toFixed(2)}</span>
						{#if sesion.total_ingresos_manuales > 0}
							<span>•</span>
							<span>Entradas: +S/ {sesion.total_ingresos_manuales.toFixed(2)}</span>
						{/if}
						{#if sesion.total_egresos_manuales > 0}
							<span>•</span>
							<span>Salidas: -S/ {sesion.total_egresos_manuales.toFixed(2)}</span>
						{/if}
					</div>
				</div>

				<!-- Tarjeta Total General de Ventas -->
				<div class="rounded-lg border border-brand-border bg-brand-bg-secondary p-4 shadow-sm">
					<div class="flex items-center justify-between">
						<span class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
							Total Recaudado (Ventas)
						</span>
						<IconCreditCard size={18} class="text-blue-400" />
					</div>
					<div class="mt-2 text-2xl font-bold text-white">
						S/ {sesion.total_ventas.toFixed(2)}
					</div>
					<p class="mt-2 text-xs text-brand-text-secondary">
						Efectivo + Tarjetas + Billeteras + Transf.
					</p>
				</div>

				<!-- Botones de Acción de Turno -->
				<div
					class="flex flex-col justify-between gap-2 rounded-lg border border-brand-border bg-brand-bg-primary p-3"
				>
					<div class="grid grid-cols-2 gap-2">
						<button
							type="button"
							class="flex cursor-pointer items-center justify-center gap-1 rounded border border-emerald-500/40 bg-emerald-950/30 py-2 text-xs font-medium text-emerald-300 transition-colors hover:bg-emerald-900/40"
							onclick={abrirModalIngreso}
						>
							<IconPlus size={15} />
							<span>Ingreso</span>
						</button>

						<button
							type="button"
							class="flex cursor-pointer items-center justify-center gap-1 rounded border border-rose-500/40 bg-rose-950/30 py-2 text-xs font-medium text-rose-300 transition-colors hover:bg-rose-900/40"
							onclick={abrirModalEgreso}
						>
							<IconMinus size={15} />
							<span>Egreso / Gasto</span>
						</button>
					</div>

					<button
						type="button"
						class="flex w-full cursor-pointer items-center justify-center gap-1.5 rounded bg-linear-to-r from-amber-600 to-amber-700 py-2 text-xs font-bold text-white shadow transition-opacity hover:opacity-95"
						onclick={() => (isCierreOpen = true)}
					>
						<IconLock size={15} />
						<span>Cerrar Caja / Arqueo</span>
					</button>
				</div>
			</div>

			<!-- Desglose por Medio de Pago (Normativa SUNAT PEI-WEB & Ley 28194) -->
			<div>
				<span
					class="mb-2 block text-xs font-semibold tracking-wider text-brand-text-primary uppercase"
				>
					Desglose por Medios de Pago del Turno Actual
				</span>
				<div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
					<div class="rounded-md border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between text-xs text-emerald-400">
							<span class="font-medium">1. Efectivo</span>
							<IconCash size={16} />
						</div>
						<div class="mt-1 text-lg font-bold text-white">
							S/ {sesion.total_ventas_efectivo.toFixed(2)}
						</div>
						<span class="text-[10px] text-brand-text-secondary">Cajón físico de ventas</span>
					</div>

					<div class="rounded-md border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between text-xs text-blue-400">
							<span class="font-medium">2. Tarjetas / POS</span>
							<IconCreditCard size={16} />
						</div>
						<div class="mt-1 text-lg font-bold text-white">
							S/ {sesion.total_ventas_tarjeta.toFixed(2)}
						</div>
						<span class="text-[10px] text-brand-text-secondary">Crédito y Débito Visa/MC</span>
					</div>

					<div class="rounded-md border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between text-xs text-purple-400">
							<span class="font-medium">3. Billeteras Digitales</span>
							<IconDeviceMobile size={16} />
						</div>
						<div class="mt-1 text-lg font-bold text-white">
							S/ {sesion.total_ventas_billetera.toFixed(2)}
						</div>
						<span class="text-[10px] text-brand-text-secondary">Yape / Plin (PEI-WEB)</span>
					</div>

					<div class="rounded-md border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between text-xs text-cyan-400">
							<span class="font-medium">4. Transferencias</span>
							<IconBuildingBank size={16} />
						</div>
						<div class="mt-1 text-lg font-bold text-white">
							S/ {sesion.total_ventas_transferencia.toFixed(2)}
						</div>
						<span class="text-[10px] text-brand-text-secondary">Bancos / Cuenta Corriente</span>
					</div>
				</div>
			</div>

			<!-- Pestañas de Vista: Movimientos vs Historial -->
			<div class="mt-2">
				<div class="flex items-center justify-between border-b border-brand-border pb-2">
					<div class="flex gap-2">
						<button
							type="button"
							class="cursor-pointer rounded-sm px-3 py-1.5 text-xs font-semibold transition-colors {pestanaActiva ===
							'turno'
								? 'border border-brand-border bg-brand-bg-secondary text-brand-text-sky'
								: 'text-brand-text-secondary hover:text-white'}"
							onclick={() => (pestanaActiva = 'turno')}
						>
							Movimientos del Turno ({movimientos.length})
						</button>
						<button
							type="button"
							class="cursor-pointer rounded-sm px-3 py-1.5 text-xs font-semibold transition-colors {pestanaActiva ===
							'historial'
								? 'border border-brand-border bg-brand-bg-secondary text-brand-text-sky'
								: 'text-brand-text-secondary hover:text-white'}"
							onclick={() => (pestanaActiva = 'historial')}
						>
							Historial de Cierres ({historial.length})
						</button>
					</div>

					{#if pestanaActiva === 'turno'}
						<!-- Filtros de movimientos -->
						<div class="flex items-center gap-1 text-xs">
							<button
								type="button"
								class="rounded px-2 py-1 {filtroMovimientos === 'todos'
									? 'bg-brand-bg-secondary text-brand-text-primary'
									: 'text-brand-text-secondary hover:text-brand-text-hover'}"
								onclick={() => (filtroMovimientos = 'todos')}
							>
								Todos
							</button>
							<button
								type="button"
								class="rounded px-2 py-1 {filtroMovimientos === 'venta'
									? 'bg-brand-bg-secondary text-brand-text-primary'
									: 'text-brand-text-secondary hover:text-brand-text-hover'}"
								onclick={() => (filtroMovimientos = 'venta')}
							>
								Ventas
							</button>
							<button
								type="button"
								class="rounded px-2 py-1 {filtroMovimientos === 'ingreso'
									? 'bg-brand-bg-secondary text-brand-text-primary'
									: 'text-brand-text-secondary hover:text-brand-text-hover'}"
								onclick={() => (filtroMovimientos = 'ingreso')}
							>
								Entradas
							</button>
							<button
								type="button"
								class="rounded px-2 py-1 {filtroMovimientos === 'egreso'
									? 'bg-brand-bg-secondary text-brand-text-primary'
									: 'text-brand-text-secondary hover:text-brand-text-hover'}"
								onclick={() => (filtroMovimientos = 'egreso')}
							>
								Salidas
							</button>
						</div>
					{:else}
						<button
							type="button"
							class="flex cursor-pointer items-center gap-1.5 rounded-sm border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-semibold text-brand-text-sky hover:bg-brand-bg-hover hover:text-white"
							onclick={() => navegarA('Sesiones de Caja')}
							title="Ver todas las sesiones de caja en Reportes"
						>
							Ver Todo
							<IconArrowRight size={14} />
						</button>
					{/if}
				</div>

				<!-- TAB 1: MOVIMIENTOS DEL TURNO ACTUAL -->
				{#if pestanaActiva === 'turno'}
					<div class="mt-3">
						{#if movimientosFiltrados.length === 0}
							<div
								class="rounded-md border border-brand-border bg-brand-bg-secondary p-8 text-center text-xs text-brand-text-secondary"
							>
								No hay movimientos registrados en este turno con el filtro seleccionado.
							</div>
						{:else}
							<div class="overflow-x-auto rounded-md border border-brand-border">
								<table class="w-full text-left text-xs">
									<thead class="bg-brand-bg-secondary text-brand-text-secondary">
										<tr>
											<th class="p-2.5">Hora</th>
											<th class="p-2.5">Tipo</th>
											<th class="p-2.5">Origen</th>
											<th class="p-2.5">Medio de Pago</th>
											<th class="p-2.5">Descripción / Concepto</th>
											<th class="p-2.5">Usuario</th>
											<th class="p-2.5 text-right">Importe</th>
										</tr>
									</thead>
									<tbody class="divide-y divide-brand-border bg-brand-bg-primary">
										{#each movimientosFiltrados as mov (mov.id)}
											<tr class="hover:bg-brand-bg-secondary/40">
												<td class="p-2.5 text-brand-text-secondary"
													>{mov.fecha.split(' ')[1] || mov.fecha}</td
												>
												<td class="p-2.5">
													<span
														class="inline-flex items-center gap-1 rounded px-2 py-0.5 text-[10px] font-semibold {mov.tipo ===
														'ingreso'
															? 'bg-emerald-950/60 text-emerald-400'
															: 'bg-rose-950/60 text-rose-400'}"
													>
														{#if mov.tipo === 'ingreso'}
															<IconArrowDownLeft size={12} />
														{:else}
															<IconArrowUpRight size={12} />
														{/if}
														{mov.tipo.toUpperCase()}
													</span>
												</td>
												<td class="p-2.5 font-medium text-brand-text-secondary uppercase"
													>{mov.origen}</td
												>
												<td class="p-2.5">{mov.metodo_pago}</td>
												<td class="max-w-sm truncate p-2.5 text-white">{mov.motivo}</td>
												<td class="p-2.5 text-brand-text-secondary">{mov.usuario || '-'}</td>
												<td
													class="p-2.5 text-right font-bold {mov.tipo === 'ingreso'
														? 'text-emerald-400'
														: 'text-rose-400'}"
												>
													{mov.tipo === 'ingreso' ? '+' : '-'} S/ {mov.monto.toFixed(2)}
												</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				{:else}
					<!-- TAB 2: HISTORIAL DE CIERRES ANTERIORES -->
					<div class="mt-3">
						{#if historial.length === 0}
							<div
								class="rounded-md border border-brand-border bg-brand-bg-secondary p-8 text-center text-xs text-brand-text-secondary"
							>
								No hay turnos de caja cerrados en el historial.
							</div>
						{:else}
							<div class="overflow-x-auto rounded-md border border-brand-border">
								<table class="w-full text-left text-xs">
									<thead class="bg-brand-bg-secondary text-brand-text-secondary">
										<tr>
											<th class="p-2.5">Turno</th>
											<th class="p-2.5">Cajero</th>
											<th class="p-2.5">Apertura</th>
											<th class="p-2.5">Cierre</th>
											<th class="p-2.5 text-right">Fondo Inic.</th>
											<th class="p-2.5 text-right">Ventas Totales</th>
											<th class="p-2.5 text-right">Efvo. Esperado</th>
											<th class="p-2.5 text-right">Efvo. Contado</th>
											<th class="p-2.5 text-right">Diferencia</th>
											<th class="p-2.5 text-center">Acciones</th>
										</tr>
									</thead>
									<tbody class="divide-y divide-brand-border bg-brand-bg-primary">
										{#each historial as item (item.id)}
											<tr class="hover:bg-brand-bg-secondary/40">
												<td class="p-2.5 font-bold text-white">#{item.id}</td>
												<td class="p-2.5">{item.vendedor_nombre}</td>
												<td class="p-2.5 text-brand-text-secondary">{item.fecha_apertura}</td>
												<td class="p-2.5 text-brand-text-secondary">{item.fecha_cierre || '-'}</td>
												<td class="p-2.5 text-right">S/ {item.monto_apertura.toFixed(2)}</td>
												<td class="p-2.5 text-right font-medium text-white"
													>S/ {item.total_ventas.toFixed(2)}</td
												>
												<td class="p-2.5 text-right text-emerald-400"
													>S/ {(item.monto_esperado_efectivo ?? 0).toFixed(2)}</td
												>
												<td class="p-2.5 text-right font-bold text-white"
													>S/ {(item.monto_cierre_efectivo ?? 0).toFixed(2)}</td
												>
												<td
													class="p-2.5 text-right font-bold {Math.abs(
														item.diferencia_efectivo ?? 0
													) < 0.01
														? 'text-emerald-400'
														: (item.diferencia_efectivo ?? 0) > 0
															? 'text-blue-400'
															: 'text-rose-400'}"
												>
													{#if Math.abs(item.diferencia_efectivo ?? 0) < 0.01}
														S/ 0.00
													{:else if (item.diferencia_efectivo ?? 0) > 0}
														+ S/ {(item.diferencia_efectivo ?? 0).toFixed(2)}
													{:else}
														- S/ {Math.abs(item.diferencia_efectivo ?? 0).toFixed(2)}
													{/if}
												</td>
												<td class="p-2.5 text-center">
													<button
														type="button"
														class="cursor-pointer rounded p-1 text-brand-text-sky hover:bg-brand-bg-secondary"
														onclick={() => verDetalle(item)}
														title="Ver detalle del arqueo"
													>
														<IconEye size={16} />
													</button>
												</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				{/if}
			</div>
		{:else}
			<!-- ── VISTA 2: CAJA CERRADA (FORMULARIO DE APERTURA) ───────── -->
			<div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
				<!-- Formulario para Iniciar Turno -->
				<div class="rounded-lg border border-brand-border bg-brand-bg-primary p-5 shadow-md">
					<div class="flex items-center gap-2 border-b border-brand-border pb-3">
						<IconLockOpen size={20} class="text-emerald-400" />
						<h2 class="text-sm font-bold text-brand-text-primary">Apertura de Nuevo Turno</h2>
					</div>

					<div class="mt-4 flex flex-col gap-3">
						<div>
							<Select
								id="nombreCajaApertura"
								label="Terminal o Nombre de Caja"
								options={$cajasOptions}
								bind:value={nombreCaja}
								placeholder="Seleccionar caja o terminal..."
							/>
						</div>

						<div>
							<Input
								id="cajeroApertura"
								label="Cajero / Vendedor Responsable"
								bind:value={cajeroNombre}
								placeholder="Nombre del cajero"
							/>
						</div>

						<div>
							<NumberInput
								id="montoApertura"
								label="Fondo Inicial de Apertura en Efectivo (S/ Sencillo)"
								bind:value={montoApertura}
								min={0}
								step={10}
							/>
							<span class="mt-1 block text-[11px] text-brand-text-secondary">
								El dinero en monedas y billetes colocado en el cajón para dar vuelto.
							</span>
						</div>

						<div>
							<Input
								id="notaApertura"
								label="Observación / Nota (Opcional)"
								bind:value={notaApertura}
								placeholder="Ej. Turno mañana, cambio entregado por administración"
							/>
						</div>

						{#if errorApertura}
							<div
								class="flex flex-col gap-1.5 rounded border border-red-500/30 bg-red-950/30 px-3 py-2 text-xs text-red-300"
							>
								<div>{errorApertura}</div>
								{#if errorApertura.includes('Ya existe una caja abierta')}
									<button
										type="button"
										class="cursor-pointer self-start font-semibold text-brand-text-sky underline hover:text-sky-300"
										onclick={() => cashStore.load()}
									>
										Recargar y ver turno abierto
									</button>
								{/if}
							</div>
						{/if}

						<div class="pt-2">
							<Button variant="primary" onclick={handleAbrirCaja} disabled={abriendoCaja}>
								{#snippet children()}
									<IconLockOpen size={16} />
									<span>{abriendoCaja ? 'Iniciando turno...' : 'Aperturar'}</span>
								{/snippet}
							</Button>
						</div>
					</div>
				</div>

				<!-- Historial Rápido de Últimos Cierres -->
				<div class="rounded-lg border border-brand-border bg-brand-bg-primary p-5 shadow-md">
					<div class="flex items-center justify-between gap-2 border-b border-brand-border pb-3">
						<div class="flex items-center gap-2">
							<IconHistory size={20} class="text-brand-text-sky" />
							<h2 class="text-sm font-bold text-brand-text-primary">Últimos Cierres Registrados</h2>
						</div>
						<button
							type="button"
							class="flex cursor-pointer items-center gap-1.5 rounded-sm border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-semibold text-brand-text-sky hover:bg-brand-bg-hover hover:text-white"
							onclick={() => navegarA('Sesiones de Caja')}
							title="Ver todas las sesiones de caja en Reportes"
						>
							Ver Todo
							<IconArrowRight size={14} />
						</button>
					</div>

					<div class="mt-3">
						{#if historial.length === 0}
							<p class="py-8 text-center text-xs text-brand-text-secondary">
								Aún no hay turnos cerrados en el sistema.
							</p>
						{:else}
							<div class="max-h-80 space-y-2 overflow-y-auto">
								{#each historial.slice(0, 5) as item (item.id)}
									<div
										class="flex items-center justify-between rounded border border-brand-border bg-brand-bg-primary p-2.5 text-xs transition-colors hover:border-brand-border-sky"
									>
										<div>
											<div class="flex items-center gap-2">
												<span class="font-bold text-brand-text-primary">Turno #{item.id}</span>
												<span class="text-brand-text-secondary">• {item.vendedor_nombre}</span>
											</div>
											<p class="mt-0.5 text-[11px] text-brand-text-secondary">
												{#if item.estado === 'abierta'}
													<span class="font-semibold text-emerald-400"
														>Turno en curso (abierto)</span
													>
												{:else}
													Cerrado: {item.fecha_cierre || item.fecha_apertura}
												{/if}
											</p>
										</div>

										<div class="flex items-center gap-3">
											<div class="text-right">
												<span class="block font-bold text-brand-text-primary"
													>S/ {item.total_ventas.toFixed(2)}</span
												>
												<span
													class="block text-[11px] {Math.abs(item.diferencia_efectivo ?? 0) < 0.01
														? 'text-emerald-400'
														: 'text-rose-400'}"
												>
													{Math.abs(item.diferencia_efectivo ?? 0) < 0.01
														? 'Cuadre OK'
														: `Dif: S/ ${(item.diferencia_efectivo ?? 0).toFixed(2)}`}
												</span>
											</div>
											<button
												type="button"
												class="cursor-pointer rounded p-1 text-brand-text-sky hover:bg-brand-bg-secondary"
												onclick={() => verDetalle(item)}
												title="Ver detalle del arqueo"
											>
												<IconEye size={16} />
											</button>
										</div>
									</div>
								{/each}
							</div>
						{/if}
					</div>
				</div>
			</div>
		{/if}
	</div>
</Scroll>

<!-- Modales de Caja -->
{#if sesion}
	<CashMovementModal
		bind:isOpen={isMovimientoOpen}
		onClose={() => (isMovimientoOpen = false)}
		sesionId={sesion.id}
		tipoDefault={tipoMovimientoDefault}
	/>

	<CashCloseModal bind:isOpen={isCierreOpen} onClose={() => (isCierreOpen = false)} {sesion} />
{/if}

<CashSessionDetailModal
	bind:isOpen={isDetalleOpen}
	onClose={() => {
		isDetalleOpen = false;
		sesionParaDetalle = null;
	}}
	sesion={sesionParaDetalle}
/>
