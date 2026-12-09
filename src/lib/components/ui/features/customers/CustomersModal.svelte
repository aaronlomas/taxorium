<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { onMount } from 'svelte';
	import { get } from 'svelte/store';

	import { customerClient, type CreateCustomerPayload } from '$lib/features/customers';
	import { customersStore, editingCustomer } from '$lib/features/customers';
	import {
		catalogoStore,
		departamentosOptions,
		provinciasOptions,
		distritosOptions
	} from '$lib/features/catalogos';
	import { validateField, type ValidationName } from '$lib/components/core/validation';
	import { taxoLog } from '$lib/features/taxoLog';
	import { IconSearch } from '@tabler/icons-svelte';
	import {
		factilizaTypeForDocument,
		lookupDocument,
		validateDocumentNumber
	} from '$lib/integrations/factiliza';

	let { isOpen = $bindable(false), onClose }: { isOpen: boolean; onClose: () => void } = $props();

	// Form State
	let tipo_documento = $state('RUC');
	let numero_documento = $state('');
	let nombre = $state('');
	let nombre_comercial = $state('');
	let pais = $state('PERU');
	let departamento = $state('');
	let provincia = $state('');
	let distrito = $state('');
	let direccion = $state('');
	let telefono = $state('');
	let correo = $state('');

	let error = $state('');
	let loading = $state(false);
	let lookupLoading = $state(false);

	const tiposDoc = [
		{ value: 'RUC', label: 'RUC' },
		{ value: 'DNI', label: 'DNI' },
		{ value: 'CE', label: 'CE' },
		{ value: 'PASAPORTE', label: 'PASAPORTE' }
	];

	const paises = [{ value: 'PERU', label: 'PERU' }];

	const provinciasDisponibles = $derived($provinciasOptions(departamento));
	const distritosDisponibles = $derived($distritosOptions(departamento, provincia));

	function coincide(a: string, b: string): boolean {
		return a.localeCompare(b, 'es', { sensitivity: 'base' }) === 0;
	}

	onMount(() => {
		catalogoStore.load();
	});

	// Al cambiar de departamento o provincia se descartan las selecciones que
	// ya no pertenecen al nivel superior.
	$effect(() => {
		if (!$catalogoStore.loaded) return;
		if (provincia && !provinciasDisponibles.some((o) => coincide(String(o.value), provincia))) {
			provincia = '';
		}
	});

	$effect(() => {
		if (!$catalogoStore.loaded) return;
		if (distrito && !distritosDisponibles.some((o) => coincide(String(o.value), distrito))) {
			distrito = '';
		}
	});

	const DOCUMENT_VALIDATION: Record<string, ValidationName> = {
		RUC: 'ruc',
		DNI: 'dni'
	};

	const documentValidation = $derived(DOCUMENT_VALIDATION[tipo_documento]);

	function validateForm(): boolean {
		// La obligatoriedad la controla el formulario; validation.ts considera
		// válidos los valores vacíos.
		if (!numero_documento.trim() || !nombre.trim()) {
			error = 'Número de documento y nombre son requeridos';
			return false;
		}

		if (documentValidation) {
			const documentResult = validateField(documentValidation, numero_documento);
			if (!documentResult.valid) {
				error = documentResult.message;
				return false;
			}
		}

		const phoneResult = validateField('telefono', telefono);
		if (!phoneResult.valid) {
			error = phoneResult.message;
			return false;
		}

		const emailResult = validateField('email', correo);
		if (!emailResult.valid) {
			error = emailResult.message;
			return false;
		}

		error = '';
		return true;
	}

	// Sync with editingCustomer
	$effect(() => {
		if ($editingCustomer) {
			tipo_documento = $editingCustomer.tipo_documento || 'RUC';
			numero_documento = $editingCustomer.numero_documento || '';
			nombre = $editingCustomer.nombre || '';
			nombre_comercial = $editingCustomer.nombre_comercial || '';
			pais = $editingCustomer.pais || 'PERU';
			departamento = $editingCustomer.departamento || '';
			provincia = $editingCustomer.provincia || '';
			distrito = $editingCustomer.distrito || '';
			direccion = $editingCustomer.direccion || '';
			telefono = $editingCustomer.telefono || '';
			correo = $editingCustomer.correo || '';
			error = '';
		} else if (isOpen) {
			resetForm();
		}
	});

	function resetForm() {
		tipo_documento = 'RUC';
		numero_documento = '';
		nombre = '';
		nombre_comercial = '';
		pais = 'PERU';
		departamento = '';
		provincia = '';
		distrito = '';
		direccion = '';
		telefono = '';
		correo = '';
		error = '';
	}

	// El banner muestra errores de envío; al editar un campo se limpia y el
	// feedback de formato queda a cargo del Input.
	$effect(() => {
		void tipo_documento;
		void numero_documento;
		void nombre;
		void telefono;
		void correo;
		error = '';
	});

	async function handleSubmit() {
		if (!validateForm()) {
			return;
		}

		loading = true;

		try {
			const payload: CreateCustomerPayload = {
				tipo_documento,
				numero_documento: numero_documento.trim(),
				nombre: nombre.trim(),
				nombre_comercial: nombre_comercial.trim() || undefined,
				pais: pais.trim() || undefined,
				departamento: departamento.trim() || undefined,
				provincia: provincia.trim() || undefined,
				distrito: distrito.trim() || undefined,
				direccion: direccion.trim() || undefined,
				telefono: telefono.trim() || undefined,
				correo: correo.trim() || undefined
			};

			if ($editingCustomer) {
				await customerClient.updateCustomer($editingCustomer.id, payload);
				taxoLog.info(`Cliente '${payload.nombre}' actualizado`, 'clientes');
			} else {
				await customerClient.createCustomer(payload);
				taxoLog.info(`Cliente '${payload.nombre}' creado`, 'clientes');
			}

			$editingCustomer = null;
			resetForm();
			await customersStore.load();
			onClose();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'Error al guardar el cliente');
			error = msg;
			taxoLog.error(msg, 'clientes');
		} finally {
			loading = false;
		}
	}

	function handleCloseModal() {
		$editingCustomer = null;
		resetForm();
		onClose();
	}

	function resolveOptionValue(
		options: { value: string | number; label: string }[],
		value?: string
	): string {
		const raw = value?.trim();
		if (!raw) return '';
		const found = options.find(
			(option) => String(option.value).localeCompare(raw, 'es', { sensitivity: 'base' }) === 0
		);
		return found ? String(found.value) : raw;
	}

	function fillFromLookup(data: {
		nombre?: string;
		nombre_comercial?: string;
		direccion?: string;
		departamento?: string;
		provincia?: string;
		distrito?: string;
	}) {
		if (data.nombre) nombre = data.nombre;
		if (data.nombre_comercial) nombre_comercial = data.nombre_comercial;
		if (data.direccion) direccion = data.direccion;

		const deps = get(departamentosOptions);
		if (data.departamento) {
			departamento = resolveOptionValue(deps, data.departamento);
		}
		if (data.provincia) {
			const provs = get(provinciasOptions)(departamento);
			provincia = resolveOptionValue(provs, data.provincia);
		}
		if (data.distrito) {
			const dists = get(distritosOptions)(departamento, provincia);
			distrito = resolveOptionValue(dists, data.distrito);
		}
	}

	async function handleSunatLookup() {
		if (lookupLoading) return;

		const docType = tipo_documento.trim();
		const docNumber = numero_documento.trim();

		const validationError = validateDocumentNumber(docType, docNumber);
		if (validationError) {
			error = validationError;
			return;
		}

		if (!factilizaTypeForDocument(docType)) {
			error = 'Consulta disponible solo para DNI, RUC o CE.';
			return;
		}

		error = '';
		lookupLoading = true;

		try {
			const catalogState = get(catalogoStore);
			if (!catalogState.loaded) {
				await catalogoStore.load();
			}

			let list = get(customersStore);
			if (list.length === 0) {
				await customersStore.load();
				list = get(customersStore);
			}

			const existing = list.find(
				(customer) =>
					customer.tipo_documento.trim().toUpperCase() === docType.toUpperCase() &&
					customer.numero_documento.trim() === docNumber
			);

			if (existing) {
				fillFromLookup({
					nombre: existing.nombre,
					nombre_comercial: existing.nombre_comercial,
					direccion: existing.direccion,
					departamento: existing.departamento,
					provincia: existing.provincia,
					distrito: existing.distrito
				});
				if (existing.telefono) telefono = existing.telefono;
				if (existing.correo) correo = existing.correo;
				if (existing.pais) pais = existing.pais;
				taxoLog.info(`Cliente ${docNumber} encontrado en base de datos local`, 'clientes');
				return;
			}

			const result = await lookupDocument(docType, docNumber);
			fillFromLookup(result);
			taxoLog.info(`Datos de ${docNumber} obtenidos desde Factiliza`, 'clientes');
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'Error al consultar documento');
			error = msg;
			taxoLog.warn(msg, 'clientes');
		} finally {
			lookupLoading = false;
		}
	}
</script>

{#snippet sunatButton()}
	<button
		type="button"
		onclick={handleSunatLookup}
		disabled={lookupLoading}
		class="flex h-full cursor-pointer items-center justify-center text-xs font-medium text-brand-text-secondary hover:text-brand-text-primary disabled:cursor-not-allowed disabled:opacity-50"
	>
		<IconSearch size={14} class={lookupLoading ? 'animate-pulse' : ''} />
	</button>
{/snippet}

<Modal
	bind:isOpen
	onClose={handleCloseModal}
	title={$editingCustomer ? 'Editar Cliente' : 'Nuevo Cliente'}
>
	<div class="flex w-150 flex-col gap-3 p-4">
		<div class="grid grid-cols-2 gap-4">
			<Select
				id="tipo_documento"
				label="Tipo Doc. Identidad"
				required
				bind:value={tipo_documento}
				options={tiposDoc}
			/>
			<Input
				id="numero_documento"
				label="Número"
				required
				variant="double"
				action={sunatButton}
				bind:value={numero_documento}
				placeholder="Número o guion"
				validation={documentValidation}
			/>
		</div>

		<div class="grid grid-cols-2 gap-4">
			<Input id="nombre" label="Nombre" required variant="simple" bind:value={nombre} />
			<Input
				id="nombre_comercial"
				label="Nombre comercial"
				variant="simple"
				bind:value={nombre_comercial}
			/>
		</div>

		<div class="grid grid-cols-3 gap-4">
			<Select id="pais" label="País" bind:value={pais} options={paises} />
			<Select
				id="departamento"
				label="Departamento"
				bind:value={departamento}
				options={$departamentosOptions}
				placeholder="Seleccionar"
				allowEmpty
			/>
			<Select
				id="provincia"
				label="Provincia"
				bind:value={provincia}
				options={provinciasDisponibles}
				disabled={!departamento}
				placeholder="Seleccionar"
				allowEmpty
			/>
		</div>

		<div class="grid grid-cols-3 gap-4">
			<Select
				id="distrito"
				label="Distrito"
				bind:value={distrito}
				options={distritosDisponibles}
				disabled={!provincia}
				placeholder="Seleccionar"
				allowEmpty
			/>
			<div class="col-span-2">
				<Input id="direccion" label="Dirección" variant="simple" bind:value={direccion} />
			</div>
		</div>

		<div class="grid grid-cols-2 gap-4">
			<Input
				id="telefono"
				label="Teléfono"
				variant="simple"
				bind:value={telefono}
				validation="telefono"
			/>
			<Input
				id="correo"
				label="Correo electrónico"
				variant="simple"
				bind:value={correo}
				validation="email"
			/>
		</div>

		{#if error}
			<div class="text-xs text-red-400">
				{error}
			</div>
		{/if}
	</div>

	<!-- Footer -->
	<div class="flex items-center justify-end gap-3 p-3">
		<Button type="button" variant="outline" onclick={handleCloseModal}>Cancelar</Button>
		<Button type="button" variant="primary" onclick={handleSubmit} disabled={loading}>
			{loading ? 'Guardando...' : 'Guardar'}
		</Button>
	</div>
</Modal>
