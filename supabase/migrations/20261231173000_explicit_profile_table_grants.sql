-- Lumina OS: explicit table privileges for the browser-facing authenticated role.
-- RLS policies remain the row-level boundary. No anonymous or public table access is granted.

grant usage on schema public to authenticated;

revoke all on table public.profiles from public, anon;
revoke all on table public.user_settings from public, anon;

grant select, insert, update on table public.profiles to authenticated;
grant select, insert, update on table public.user_settings to authenticated;
