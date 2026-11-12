import { derived, get, writable } from 'svelte/store';
import { catalogoClient } from './api';
import type {
	Afectacion,
	Moneda,
	Serie,
	Sede,
	TipoComprobante,
	TipoOperacion,
	TipoPago,
	Ubigeo,
	Unidad
} from './types';

interface CatalogoState {
	monedas: Moneda[];
	unidades: Unidad[];
	sedes: Sede[];
	afectacionesVenta: Afectacion[];
	afectacionesCompra: Afectacion[];
	tiposOperacion: TipoOperacion[];
	tiposPago: TipoPago[];
	tiposComprobante: TipoComprobante[];
	series: Serie[];
	ubigeos: Ubigeo[];
	loaded: boolean;
	loading: boolean;
}

const initialState: CatalogoState = {
	monedas: [],
	unidades: [],
	sedes: [],
	afectacionesVenta: [],
	afectacionesCompra: [],
	tiposOperacion: [],
	tiposPago: [],
	tiposComprobante: [],
	series: [],
	ubigeos: [],
	loaded: false,
	loading: false
};

function createCatalogoStore() {
	const { subscribe, set, update } = writable<CatalogoState>(initialState);

	return {
		subscribe,
		load: async () => {
			if (get(catalogoStore).loaded || get(catalogoStore).loading) return;

			update((s) => ({ ...s, loading: true }));

			try {
				const [
					monedas,
					unidades,
					sedes,
					afectacionesVenta,
					afectacionesCompra,
					tiposOperacion,
					tiposPago,
					tiposComprobante,
					series,
					ubigeos
				] = await Promise.all([
					catalogoClient.getMonedas(),
					catalogoClient.getUnidades(),
					catalogoClient.getSedes(),
					catalogoClient.getAfectacionesVenta(),
					catalogoClient.getAfectacionesCompra(),
					catalogoClient.getTiposOperacion(),
					catalogoClient.getTiposPago(),
					catalogoClient.getTiposComprobante(),
					catalogoClient.getSeries(),
					catalogoClient.getUbigeos()
				]);

				set({
					monedas,
					unidades,
					sedes,
					afectacionesVenta,
					afectacionesCompra,
					tiposOperacion,
					tiposPago,
					tiposComprobante,
					series,
					ubigeos,
					loaded: true,
					loading: false
				});
			} catch (e) {
				console.error('Error cargando catálogos:', e);
				update((s) => ({ ...s, loading: false }));
			}
		},
		/**
		 * Vuelve a leer solo las series (por ejemplo, después de crearlas,
		 * editarlas o desactivarlas desde Configuración).
		 */
		refreshSeries: async () => {
			try {
				const series = await catalogoClient.getSeries();
				update((s) => ({ ...s, series }));
			} catch (e) {
				console.error('Error recargando series:', e);
			}
		},
		/** Vuelve a leer las sedes después de renombrarlas o cambiar su estado. */
		refreshSedes: async () => {
			try {
				const sedes = await catalogoClient.getSedes();
				update((s) => ({ ...s, sedes }));
			} catch (e) {
				console.error('Error recargando sedes:', e);
			}
		}
	};
}

export const catalogoStore = createCatalogoStore();

export const monedasOptions = derived(catalogoStore, ($c) =>
	$c.monedas.map((m) => ({ value: m.codigo, label: m.descripcion }))
);

export const unidadesOptions = derived(catalogoStore, ($c) =>
	$c.unidades.map((u) => ({
		value: u.codigo,
		label: u.simbolo ? `${u.simbolo} / ${u.descripcion}` : u.descripcion
	}))
);

export const sedesOptions = derived(catalogoStore, ($c) =>
	$c.sedes.filter((s) => s.activo).map((s) => ({ value: s.codigo, label: s.label }))
);

export const afectacionesVentaOptions = derived(catalogoStore, ($c) =>
	$c.afectacionesVenta.map((a) => ({ value: a.codigo, label: a.descripcion }))
);

export const afectacionesCompraOptions = derived(catalogoStore, ($c) =>
	$c.afectacionesCompra.map((a) => ({ value: a.codigo, label: a.descripcion }))
);

export const tiposOperacionOptions = derived(catalogoStore, ($c) =>
	$c.tiposOperacion.map((t) => ({ value: t.codigo, label: t.descripcion }))
);

export const tiposPagoOptions = derived(catalogoStore, ($c) =>
	$c.tiposPago.map((t) => ({ value: t.codigo, label: t.descripcion }))
);

export const tiposComprobanteOptions = derived(catalogoStore, ($c) =>
	$c.tiposComprobante.map((t) => ({ value: t.codigo, label: t.descripcion }))
);

/**
 * Tipos de comprobante que pueden emitirse en ventas o registrarse en compras.
 * Solo facturas ('01') y boletas ('03'); las notas de crédito/débito se usan
 * exclusivamente en sus propios flujos.
 */
export const tiposComprobanteOperacionOptions = derived(catalogoStore, ($c) =>
	$c.tiposComprobante
		.filter((t) => t.codigo === '01' || t.codigo === '03')
		.map((t) => ({ value: t.codigo, label: t.descripcion }))
);

export const seriesOptions = derived(catalogoStore, ($c) =>
	$c.series.filter((s) => s.activo).map((s) => ({ value: s.codigo, label: s.codigo }))
);

export const seriesOptionsPorTipo = derived(catalogoStore, ($c) => {
	const byTipo = new Map<string, { value: string; label: string }[]>();
	for (const s of $c.series) {
		if (!s.activo) continue;
		const list = byTipo.get(s.tipo_documento) ?? [];
		list.push({ value: s.codigo, label: s.codigo });
		byTipo.set(s.tipo_documento, list);
	}
	return (tipoDocumento: string) => byTipo.get(tipoDocumento) ?? [];
});

function ordenarNombres(nombres: Iterable<string>): string[] {
	return [...nombres].sort((a, b) => a.localeCompare(b, 'es'));
}

/** Clave tolerante a mayúsculas y espacios para emparejar nombres guardados. */
function normalizarClave(valor: string): string {
	return valor.trim().toLocaleLowerCase('es');
}

export const departamentosOptions = derived(catalogoStore, ($c) =>
	ordenarNombres(new Set($c.ubigeos.map((u) => u.departamento))).map((nombre) => ({
		value: nombre,
		label: nombre
	}))
);

/** Provincias de un departamento, listas para `Select`. */
export const provinciasOptions = derived(catalogoStore, ($c) => {
	const porDepartamento = new Map<string, Set<string>>();
	for (const u of $c.ubigeos) {
		const key = normalizarClave(u.departamento);
		const provincias = porDepartamento.get(key) ?? new Set<string>();
		provincias.add(u.provincia);
		porDepartamento.set(key, provincias);
	}

	return (departamento: string) => {
		const provincias = porDepartamento.get(normalizarClave(departamento));
		if (!provincias) return [];
		return ordenarNombres(provincias).map((nombre) => ({ value: nombre, label: nombre }));
	};
});

/** Distritos de un departamento y provincia, listos para `Select`. */
export const distritosOptions = derived(catalogoStore, ($c) => {
	const porProvincia = new Map<string, Set<string>>();
	const clave = (departamento: string, provincia: string) =>
		`${normalizarClave(departamento)}\u0000${normalizarClave(provincia)}`;

	for (const u of $c.ubigeos) {
		const key = clave(u.departamento, u.provincia);
		const distritos = porProvincia.get(key) ?? new Set<string>();
		distritos.add(u.distrito);
		porProvincia.set(key, distritos);
	}

	return (departamento: string, provincia: string) => {
		const distritos = porProvincia.get(clave(departamento, provincia));
		if (!distritos) return [];
		return ordenarNombres(distritos).map((nombre) => ({ value: nombre, label: nombre }));
	};
});

export function getUnitDisplay(code: string): string {
	const state = get(catalogoStore);
	const found = state.unidades.find((u) => u.codigo === code);
	return found ? `${found.codigo} (${found.simbolo || found.codigo})` : code;
}
