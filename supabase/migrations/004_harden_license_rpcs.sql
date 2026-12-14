-- Endurecer las funciones administrativas de licencias.
--
-- `generate_license_key` y `revoke_license` son `SECURITY DEFINER`. No deben
-- ser invocables por `anon` ni por `authenticated`: el panel admin y las Edge
-- Functions usan `service_role`, y el SQL Editor usa el rol `postgres`.

REVOKE EXECUTE ON FUNCTION public.generate_license_key(uuid, timestamptz)
  FROM PUBLIC, anon, authenticated;

REVOKE EXECUTE ON FUNCTION public.revoke_license(text, text)
  FROM PUBLIC, anon, authenticated;

GRANT EXECUTE ON FUNCTION public.generate_license_key(uuid, timestamptz)
  TO service_role;

GRANT EXECUTE ON FUNCTION public.revoke_license(text, text)
  TO service_role;
