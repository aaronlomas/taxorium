import { ApiClient } from '$lib/core/http';
import type {
	VentasPeriodo,
	TopProducto,
	VentasMetodoPago,
	EstadoCpe
} from '$lib/features/reports/types';
import { ESTADO_SUNAT } from '$lib/features/vouchers/estadoSunat';

interface DashboardKPIs {
	ventas_hoy: number;
	ventas_mes: number;
	documentos_mes: number;
	igv_mes: number;
	cpe_pendientes: number;
	cpe_rechazados: number;
}

export interface DashboardData {
	kpis: DashboardKPIs;
	ventas_semana: VentasPeriodo[];
	top_productos: TopProducto[];
	metodos_pago: VentasMetodoPago[];
	estado_cpe_resumen: EstadoCpe[];
}

class DashboardClient extends ApiClient {
	async getDashboardData(): Promise<DashboardData> {
		const hoy = new Date();
		const primerDiaMes = new Date(hoy.getFullYear(), hoy.getMonth(), 1);
		const haceSieteDias = new Date(hoy);
		haceSieteDias.setDate(hoy.getDate() - 6);

		const toIso = (d: Date) => {
			const day = String(d.getDate()).padStart(2, '0');
			const month = String(d.getMonth() + 1).padStart(2, '0');
			return `${d.getFullYear()}-${month}-${day}`;
		};

		const fechaHoy = toIso(hoy);
		const fechaMesInicio = toIso(primerDiaMes);
		const fechaSemanaInicio = toIso(haceSieteDias);

		const [ventasMes, ventasHoy, ventasSemana, topProductos, metodosPago, estadoCpe] =
			await Promise.allSettled([
				this.request<VentasPeriodo[]>(
					'api/reports/ventas_periodo',
					'get_ventas_periodo',
					{},
					undefined,
					{
						fechaInicio: fechaMesInicio,
						fechaFin: fechaHoy,
						agrupacion: 'mes'
					}
				),
				this.request<VentasPeriodo[]>(
					'api/reports/ventas_periodo',
					'get_ventas_periodo',
					{},
					undefined,
					{
						fechaInicio: fechaHoy,
						fechaFin: fechaHoy,
						agrupacion: 'dia'
					}
				),
				this.request<VentasPeriodo[]>(
					'api/reports/ventas_periodo',
					'get_ventas_periodo',
					{},
					undefined,
					{
						fechaInicio: fechaSemanaInicio,
						fechaFin: fechaHoy,
						agrupacion: 'dia'
					}
				),
				this.request<TopProducto[]>(
					'api/reports/top_productos',
					'get_top_productos',
					{},
					undefined,
					{
						fechaInicio: fechaMesInicio,
						fechaFin: fechaHoy,
						limite: 5
					}
				),
				this.request<VentasMetodoPago[]>(
					'api/reports/ventas_metodo_pago',
					'get_ventas_metodo_pago',
					{},
					undefined,
					{
						fechaInicio: fechaMesInicio,
						fechaFin: fechaHoy
					}
				),
				this.request<EstadoCpe[]>('api/reports/estado_cpe', 'get_estado_cpe', {}, undefined, {
					fechaInicio: fechaMesInicio,
					fechaFin: fechaHoy
				})
			]);

		const mesData = ventasMes.status === 'fulfilled' ? ventasMes.value : [];
		const hoyData = ventasHoy.status === 'fulfilled' ? ventasHoy.value : [];
		const semanaData = ventasSemana.status === 'fulfilled' ? ventasSemana.value : [];
		// Las notas de crédito/débito (07/08) no son ventas ni CPE de venta:
		// ajustan a un comprobante y no deben inflar los contadores del panel.
		const cpeData = (estadoCpe.status === 'fulfilled' ? estadoCpe.value : []).filter(
			(c) => c.tipo_documento !== '07' && c.tipo_documento !== '08'
		);

		const ventasMesTotal = mesData.reduce((s, r) => s + r.total, 0);
		const igvMes = mesData.reduce((s, r) => s + r.igv, 0);
		const documentosMes = mesData.reduce((s, r) => s + r.documentos, 0);
		const ventasHoyTotal = hoyData.reduce((s, r) => s + r.total, 0);

		const cpePendientes = cpeData.filter(
			(c) =>
				c.estado_validez !== 'anulado' &&
				(c.estado_sunat === ESTADO_SUNAT.PENDIENTE || c.estado_sunat === ESTADO_SUNAT.EN_PROCESO)
		).length;
		const cpeRechazados = cpeData.filter(
			(c) => c.estado_validez !== 'anulado' && c.estado_sunat === ESTADO_SUNAT.RECHAZADO
		).length;

		return {
			kpis: {
				ventas_hoy: ventasHoyTotal,
				ventas_mes: ventasMesTotal,
				documentos_mes: documentosMes,
				igv_mes: igvMes,
				cpe_pendientes: cpePendientes,
				cpe_rechazados: cpeRechazados
			},
			ventas_semana: semanaData,
			top_productos: topProductos.status === 'fulfilled' ? topProductos.value : [],
			metodos_pago: metodosPago.status === 'fulfilled' ? metodosPago.value : [],
			estado_cpe_resumen: cpeData
		};
	}
}

export const dashboardClient = new DashboardClient();
