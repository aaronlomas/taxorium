import { writable } from 'svelte/store';
import { dashboardClient, type DashboardData } from './api';

interface DashboardState {
	data: DashboardData | null;
	loading: boolean;
	error: string | null;
	lastLoaded: Date | null;
}

function createDashboardStore() {
	const { subscribe, set, update } = writable<DashboardState>({
		data: null,
		loading: false,
		error: null,
		lastLoaded: null
	});

	return {
		subscribe,
		load: async () => {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				const data = await dashboardClient.getDashboardData();
				set({ data, loading: false, error: null, lastLoaded: new Date() });
			} catch (e) {
				update((s) => ({
					...s,
					loading: false,
					error: e instanceof Error ? e.message : 'Error cargando el dashboard'
				}));
			}
		},
		reset: () => set({ data: null, loading: false, error: null, lastLoaded: null })
	};
}

export const dashboardStore = createDashboardStore();

