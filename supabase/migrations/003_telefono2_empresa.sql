-- ============================================================
-- TAXORIUM — Migración 003: segundo teléfono de la empresa
-- ============================================================

ALTER TABLE public.tenants
  ADD COLUMN IF NOT EXISTS telefono2 VARCHAR(20);
