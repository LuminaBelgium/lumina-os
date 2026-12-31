# Database migrations

This directory contains timestamped SQL migrations for the Lumina OS Supabase project.

## Current migrations

1. `20261231161500_initial_user_foundation.sql`
   - Creates profiles and user_settings.
   - Enables row-level security.
   - Adds per-user read/insert/update policies.
   - Adds updated_at and auth-user creation triggers.
2. `20261231173000_explicit_profile_table_grants.sql`
   - Grants only select/insert/update to authenticated.
   - Revokes table privileges from PUBLIC and anon.
   - Leaves row-level access controlled by the RLS policies.

## Applying migrations

The repository is connected to the Supabase project through its GitHub integration, but this alone does not prove that these SQL files have been applied to the live database.

Before enabling account sign-up:
- Verify the migration history in the Supabase dashboard or via Supabase CLI.
- Apply any missing migrations to the intended project.
- Confirm that the actual schema, RLS policies, grants and triggers match these files.
- Test access isolation with two separate authenticated test users.
- Record the migration versions and test results without recording user data or secrets.

Using the CLI, after installing and authenticating the Supabase CLI and linking the correct project, the intended command is `supabase db push`. Review the migration plan and target project before running it.

Do not add destructive schema changes without reviewing their impact on production data. Prefer forward-only migrations.
