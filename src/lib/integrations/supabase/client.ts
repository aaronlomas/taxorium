import { createClient } from '@supabase/supabase-js';
import type { Database } from '$lib/database.types';

const supabaseUrl = import.meta.env.VITE_SUPABASE_URL;
const supabaseAnonKey = import.meta.env.VITE_SUPABASE_ANON_KEY;

const isTest = import.meta.env.MODE === 'test';

if (!supabaseUrl || !supabaseAnonKey) {
	if (!isTest) {
		throw new Error('[Taxorium] Variables de entorno de Supabase no configuradas.');
	}
}

export const supabase = createClient<Database>(
	supabaseUrl || 'http://localhost:54321',
	supabaseAnonKey || 'test-anon-key',
	{
		auth: {
			persistSession: true,
			autoRefreshToken: true,
			detectSessionInUrl: false // Tauri no usa URLs para auth
		}
	}
);
