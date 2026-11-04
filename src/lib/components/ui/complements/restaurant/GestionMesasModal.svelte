<script lang="ts">
	import type { Ambiente } from '$lib/features/complements/restaurant/types';
	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { Button, Modal } from '$lib/components/core/primitives';

	interface Props {
		isOpen: boolean;
		ambientes: Ambiente[];
		onClose: () => void;
	}

	let { isOpen = $bindable(), ambientes, onClose }: Props = $props();

	let pestana = $state<'nueva_mesa' | 'nuevo_ambiente' | 'administrar'>('nueva_mesa');

	// Formulario Nueva Mesa
	let ambienteSeleccionadoId = $state<number>(0);
	let numeroMesa = $state('');
	let capacidadMesa = $state(4);
	let isCreatingMesa = $state(false);

	// Formulario Nuevo Ambiente
	let nombreAmbiente = $state('');
	let isCreatingAmbiente = $state(false);

	// Mensajes
	let feedbackMsg = $state<{ tipo: 'ok' | 'error'; texto: string } | null>(null);

	$effect(() => {
		if (isOpen && ambientes.length > 0 && !ambienteSeleccionadoId) {
			ambienteSeleccionadoId = ambientes[0].id;
		}
		if (isOpen) {
			feedbackMsg = null;
		}
	});

	async function handleCrearMesa() {
		if (!numeroMesa.trim()) {
			feedbackMsg = { tipo: 'error', texto: 'Debes ingresar un número o nombre para la mesa.' };
			return;
		}
		if (!ambienteSeleccionadoId) {
			feedbackMsg = { tipo: 'error', texto: 'Selecciona un ambiente.' };
			return;
		}

		isCreatingMesa = true;
		feedbackMsg = null;
		try {
			await restaurantStore.crearMesa(ambienteSeleccionadoId, numeroMesa.trim(), capacidadMesa);
			feedbackMsg = { tipo: 'ok', texto: `¡Mesa "${numeroMesa.trim()}" creada con éxito!` };
			numeroMesa = '';
			capacidadMesa = 4;
		} catch (e) {
			feedbackMsg = { tipo: 'error', texto: e instanceof Error ? e.message : 'Error al crear mesa' };
		} finally {
			isCreatingMesa = false;
		}
	}

	async function handleCrearAmbiente() {
		if (!nombreAmbiente.trim()) {
			feedbackMsg = { tipo: 'error', texto: 'Ingresa el nombre del nuevo ambiente.' };
			return;
		}

		isCreatingAmbiente = true;
		feedbackMsg = null;
		try {
			await restaurantStore.crearAmbiente(nombreAmbiente.trim());
			feedbackMsg = { tipo: 'ok', texto: `¡Ambiente "${nombreAmbiente.trim()}" creado exitosamente!` };
			nombreAmbiente = '';
		} catch (e) {
			feedbackMsg = { tipo: 'error', texto: e instanceof Error ? e.message : 'Error al crear ambiente' };
		} finally {
			isCreatingAmbiente = false;
		}
	}

	async function handleEliminarMesa(mesaId: number, numero: string) {
		feedbackMsg = null;
		try {
			await restaurantStore.eliminarMesa(mesaId);
			feedbackMsg = { tipo: 'ok', texto: `Mesa "${numero}" eliminada.` };
		} catch (e) {
			feedbackMsg = { tipo: 'error', texto: e instanceof Error ? e.message : 'Error al eliminar mesa' };
		}
	}
</script>

{#if isOpen}
	<Modal {isOpen} {onClose} title="Gestión de Mesas y Salones">
		<div class="p-4 space-y-4 max-w-xl w-full text-slate-200 text-xs">
			<!-- Selector de Pestañas -->
			<div class="flex items-center gap-1.5 border-b border-brand-border pb-2.5">
				<button
					type="button"
					class={[
						'px-3 py-1.5 rounded text-xs font-medium transition-colors cursor-pointer',
						pestana === 'nueva_mesa'
							? 'bg-blue-900 text-white'
							: 'bg-brand-bg-secondary text-slate-400 hover:text-white'
					]}
					onclick={() => { pestana = 'nueva_mesa'; feedbackMsg = null; }}
				>
					+ Nueva Mesa
				</button>
				<button
					type="button"
					class={[
						'px-3 py-1.5 rounded text-xs font-medium transition-colors cursor-pointer',
						pestana === 'nuevo_ambiente'
							? 'bg-blue-900 text-white'
							: 'bg-brand-bg-secondary text-slate-400 hover:text-white'
					]}
					onclick={() => { pestana = 'nuevo_ambiente'; feedbackMsg = null; }}
				>
					+ Nuevo Ambiente
				</button>
				<button
					type="button"
					class={[
						'px-3 py-1.5 rounded text-xs font-medium transition-colors cursor-pointer',
						pestana === 'administrar'
							? 'bg-blue-900 text-white'
							: 'bg-brand-bg-secondary text-slate-400 hover:text-white'
					]}
					onclick={() => { pestana = 'administrar'; feedbackMsg = null; }}
				>
					Listado de Mesas ({ambientes.flatMap((a) => a.mesas).length})
				</button>
			</div>

			<!-- Mensaje de Feedback -->
			{#if feedbackMsg}
				<div
					class={[
						'p-2.5 rounded border text-xs',
						feedbackMsg.tipo === 'ok'
							? 'bg-emerald-950/60 border-emerald-500/40 text-emerald-300'
							: 'bg-rose-950/60 border-rose-500/40 text-rose-300'
					]}
				>
					{feedbackMsg.texto}
				</div>
			{/if}

			<!-- Contenido según pestaña -->
			{#if pestana === 'nueva_mesa'}
				<div class="space-y-3 rounded-lg border border-brand-border bg-brand-bg-secondary/40 p-4">
					<h4 class="text-sm font-semibold text-white">Agregar una nueva mesa al restaurante</h4>
					<p class="text-slate-400 text-xs">
						Asigna la mesa a un salón y define su número o código visible para mozos y caja.
					</p>

					<div class="space-y-3 pt-2">
						<div>
							<label for="ambiente-select" class="block font-medium text-slate-300 mb-1">
								Ambiente / Salón:
							</label>
							<select
								id="ambiente-select"
								bind:value={ambienteSeleccionadoId}
								class="w-full bg-brand-bg-primary border border-brand-border rounded px-3 py-1.5 text-white focus:outline-none focus:border-sky-400"
							>
								{#each ambientes as amb}
									<option value={amb.id}>{amb.nombre}</option>
								{/each}
							</select>
						</div>

						<div class="grid grid-cols-2 gap-3">
							<div>
								<label for="numero-mesa-input" class="block font-medium text-slate-300 mb-1">
									Número o Nombre:
								</label>
								<input
									id="numero-mesa-input"
									type="text"
									placeholder="Ej. 9, 10, Barra 1, VIP..."
									bind:value={numeroMesa}
									class="w-full bg-brand-bg-primary border border-brand-border rounded px-3 py-1.5 text-white focus:outline-none focus:border-sky-400"
								/>
							</div>

							<div>
								<label for="capacidad-mesa-input" class="block font-medium text-slate-300 mb-1">
									Capacidad (comensales):
								</label>
								<input
									id="capacidad-mesa-input"
									type="number"
									min="1"
									max="50"
									bind:value={capacidadMesa}
									class="w-full bg-brand-bg-primary border border-brand-border rounded px-3 py-1.5 text-white focus:outline-none focus:border-sky-400"
								/>
							</div>
						</div>

						<div class="pt-2 flex justify-end">
							<Button
								variant="primary"
								size="md"
								onclick={handleCrearMesa}
								disabled={isCreatingMesa || !numeroMesa.trim()}
							>
								{isCreatingMesa ? 'Creando Mesa...' : 'Crear Mesa'}
							</Button>
						</div>
					</div>
				</div>
			{:else if pestana === 'nuevo_ambiente'}
				<div class="space-y-3 rounded-lg border border-brand-border bg-brand-bg-secondary/40 p-4">
					<h4 class="text-sm font-semibold text-white">Crear nuevo ambiente o salón</h4>
					<p class="text-slate-400 text-xs">
						Agrupa mesas por áreas físicas (ej. Salón Principal, Terraza, Segundo Piso, VIP, Barra).
					</p>

					<div class="space-y-3 pt-2">
						<div>
							<label for="nombre-ambiente-input" class="block font-medium text-slate-300 mb-1">
								Nombre del Ambiente:
							</label>
							<input
								id="nombre-ambiente-input"
								type="text"
								placeholder="Ej. Segundo Piso, Terraza Exterior, Zona VIP..."
								bind:value={nombreAmbiente}
								class="w-full bg-brand-bg-primary border border-brand-border rounded px-3 py-1.5 text-white focus:outline-none focus:border-sky-400"
							/>
						</div>

						<div class="pt-2 flex justify-end">
							<Button
								variant="primary"
								size="md"
								onclick={handleCrearAmbiente}
								disabled={isCreatingAmbiente || !nombreAmbiente.trim()}
							>
								{isCreatingAmbiente ? 'Creando Ambiente...' : 'Crear Ambiente'}
							</Button>
						</div>
					</div>
				</div>
			{:else if pestana === 'administrar'}
				<div class="space-y-3">
					<p class="text-slate-400 text-xs">
						Mesas activas registradas en cada ambiente. Solo puedes eliminar mesas que no tengan comandas activas.
					</p>

					<div class="max-h-72 overflow-y-auto space-y-3">
						{#each ambientes as amb}
							<div class="rounded-lg border border-brand-border bg-brand-bg-secondary/50 p-3 space-y-2">
								<div class="flex items-center justify-between font-semibold text-slate-200">
									<span>{amb.nombre}</span>
									<span class="text-slate-400 text-[11px]">{amb.mesas.length} mesas</span>
								</div>

								{#if amb.mesas.length === 0}
									<p class="text-slate-500 italic text-xs py-1">No hay mesas en este ambiente.</p>
								{:else}
									<div class="grid grid-cols-2 sm:grid-cols-3 gap-2">
										{#each amb.mesas as m}
											<div class="flex items-center justify-between rounded border border-brand-border bg-brand-bg-primary p-2 text-xs">
												<div>
													<span class="font-bold text-white">Mesa {m.numero}</span>
													<span class="block text-[10px] text-slate-400">{m.capacidad} pers. ({m.estado})</span>
												</div>
												<button
													type="button"
													class="rounded p-1 text-slate-400 hover:text-rose-400 hover:bg-rose-950/40 transition-colors cursor-pointer"
													onclick={() => handleEliminarMesa(m.id, m.numero)}
													title="Eliminar mesa"
												>
													✕
												</button>
											</div>
										{/each}
									</div>
								{/if}
							</div>
						{/each}
					</div>
				</div>
			{/if}

			<div class="flex justify-end pt-3 border-t border-brand-border">
				<Button variant="outline" size="sm" onclick={onClose}>
					Cerrar
				</Button>
			</div>
		</div>
	</Modal>
{/if}

