<script lang="ts">
	import { onMount } from 'svelte';
	import {
		restaurantClient,
		type Ambiente,
		type Comanda,
		type Mesa
	} from '$lib/features/complements/restaurant';

	let ambientes: Ambiente[] = [];
	let mesaSeleccionada: Mesa | null = null;
	let comandaActiva: Comanda | null = null;
	let cargando = false;

	const ESTADO_MESA: Record<string, string> = {
		libre: 'bg-emerald-500/15 text-emerald-200 border-emerald-500/30',
		ocupada: 'bg-amber-500/15 text-amber-100 border-amber-500/30',
		reservada: 'bg-sky-500/15 text-sky-100 border-sky-500/30',
		cuenta_solicitada: 'bg-violet-500/15 text-violet-100 border-violet-500/30',
		sucia: 'bg-rose-500/15 text-rose-100 border-rose-500/30'
	};

	async function cargarAmbientes() {
		cargando = true;
		try {
			ambientes = await restaurantClient.getAmbientes();
			if (ambientes.length > 0 && ambientes[0].mesas.length > 0) {
				mesaSeleccionada = ambientes[0].mesas[0];
				await cargarComandaActiva(mesaSeleccionada.id);
			}
		} finally {
			cargando = false;
		}
	}

	async function cargarComandaActiva(mesaId: number) {
		comandaActiva = await restaurantClient.getComandaActiva(mesaId);
	}

	async function seleccionarMesa(mesa: Mesa) {
		mesaSeleccionada = mesa;
		await cargarComandaActiva(mesa.id);
	}

	onMount(() => {
		void cargarAmbientes();
	});
</script>

<section class="flex h-full min-h-0 gap-1">
	<aside
		class="w-[320px] min-w-65 rounded-2xl border border-brand-border bg-brand-bg-secondary p-3 shadow-sm"
	>
		<div class="mb-3 flex items-center justify-between">
			<h2 class="text-sm font-semibold text-brand-text-primary">Mesas</h2>
			<span
				class="bg-brand-bg rounded-full border border-brand-border px-2 py-0.5 text-[10px] tracking-wide text-brand-text-secondary uppercase"
			>
				{cargando
					? 'Cargando'
					: `${ambientes.reduce((total, ambiente) => total + ambiente.mesas.length, 0)} mesas`}
			</span>
		</div>

		<div class="space-y-3">
			{#if ambientes.length === 0}
				<div
					class="rounded-xl border border-dashed border-brand-border p-4 text-sm text-brand-text-secondary"
				>
					No hay ambientes configurados.
				</div>
			{:else}
				{#each ambientes as ambiente}
					<div class="bg-brand-bg rounded-xl border border-brand-border p-2">
						<div class="mb-2 flex items-center justify-between px-1">
							<p
								class="text-xs font-semibold tracking-[0.12em] text-brand-text-secondary uppercase"
							>
								{ambiente.nombre}
							</p>
							<span class="text-[10px] text-brand-text-secondary"
								>{ambiente.mesas.length} mesas</span
							>
						</div>

						<div class="grid grid-cols-2 gap-2">
							{#each ambiente.mesas as mesa}
								<button
									type="button"
									onclick={() => void seleccionarMesa(mesa)}
									class={`rounded-xl border px-2 py-3 text-left transition ${
										mesaSeleccionada?.id === mesa.id
											? 'border-brand-primary bg-brand-bg-hover shadow-inner'
											: 'border-brand-border bg-brand-bg-secondary hover:bg-brand-bg-hover'
									} `}
								>
									<div class="flex items-center justify-between">
										<span class="text-xs font-semibold text-brand-text-primary uppercase"
											>Mesa {mesa.numero}</span
										>
										<span class="text-[10px] text-brand-text-secondary">{mesa.capacidad} pax</span>
									</div>
									<span
										class={`mt-2 inline-flex rounded-full border px-2 py-0.5 text-[10px] font-medium ${ESTADO_MESA[mesa.estado] ?? 'border-neutral-500/20 bg-neutral-500/10 text-neutral-200'}`}
									>
										{mesa.estado}
									</span>
								</button>
							{/each}
						</div>
					</div>
				{/each}
			{/if}
		</div>
	</aside>

	<main
		class="flex min-h-0 flex-1 flex-col rounded-2xl border border-brand-border bg-brand-bg-secondary p-4 shadow-sm"
	>
		<header class="mb-4 flex items-center justify-between border-b border-brand-border pb-3">
			<div>
				<p class="text-[11px] tracking-[0.12em] text-brand-text-secondary uppercase">
					Comanda activa
				</p>
				<h1 class="text-xl font-semibold text-brand-text-primary">
					{mesaSeleccionada ? `Mesa ${mesaSeleccionada.numero}` : 'Selecciona una mesa'}
				</h1>
			</div>
			{#if comandaActiva}
				<span
					class="bg-brand-bg rounded-full border border-brand-border px-2 py-1 text-[10px] tracking-[0.12em] text-brand-text-secondary uppercase"
				>
					{comandaActiva.estado}
				</span>
			{/if}
		</header>

		{#if !comandaActiva}
			<div
				class="flex flex-1 items-center justify-center rounded-xl border border-dashed border-brand-border text-sm text-brand-text-secondary"
			>
				No hay una comanda abierta para esta mesa.
			</div>
		{:else}
			<div class="flex h-full flex-col gap-4">
				<div class="grid grid-cols-2 gap-3 text-sm text-brand-text-secondary">
					<div class="bg-brand-bg rounded-xl border border-brand-border p-3">
						<p class="text-[10px] tracking-[0.14em] text-brand-text-secondary uppercase">Comanda</p>
						<p class="mt-1 font-semibold text-brand-text-primary">{comandaActiva.numero_comanda}</p>
					</div>
					<div class="bg-brand-bg rounded-xl border border-brand-border p-3">
						<p class="text-[10px] tracking-[0.14em] text-brand-text-secondary uppercase">Meseros</p>
						<p class="mt-1 font-semibold text-brand-text-primary">
							{comandaActiva.mozo ?? 'Sin asignar'}
						</p>
					</div>
				</div>

				<div class="bg-brand-bg flex-1 overflow-auto rounded-xl border border-brand-border p-3">
					<div class="space-y-3">
						{#if comandaActiva.detalles.length === 0}
							<div
								class="rounded-lg border border-dashed border-brand-border p-4 text-sm text-brand-text-secondary"
							>
								La comanda aún no tiene productos agregados.
							</div>
						{:else}
							{#each comandaActiva.detalles as detalle}
								<div class="rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
									<div class="flex items-start justify-between gap-3">
										<div>
											<p class="font-medium text-brand-text-primary">{detalle.producto_nombre}</p>
											{#if detalle.notas}
												<p class="mt-1 text-xs text-brand-text-secondary">Notas: {detalle.notas}</p>
											{/if}
										</div>
										<div class="text-right text-sm text-brand-text-primary">
											<p>{detalle.cantidad} × S/ {detalle.precio_unitario.toFixed(2)}</p>
											<p class="mt-1 text-xs text-brand-text-secondary">{detalle.estado}</p>
										</div>
									</div>
								</div>
							{/each}
						{/if}
					</div>
				</div>
			</div>
		{/if}
	</main>
</section>
