# Lumina OS — Supabase website configuration

**Status:** setup instructions. No database or account-flow validation is implied by this document.

## Expected build variables

The Astro client in website/src/lib/supabase.js reads exactly these variables:

- PUBLIC_SUPABASE_URL
- PUBLIC_SUPABASE_PUBLISHABLE_KEY

They are build-time public configuration values. The publishable key (or legacy anon key) may be used in browser code only when Row Level Security is enabled and correctly tested.

Never place any of the following in a browser bundle:
- service_role key;
- Supabase secret key;
- database password;
- private signing or JWT secret.

## Current Hostinger observation

The Hostinger connector listed the following environment-variable names on 2026-12-31, with values masked:
- SUPABASE_URL
- SUPABASE_API_KEY

These names do not match the two names read by the Astro code. The values were not read or copied. Do not assume that SUPABASE_API_KEY is safe for browser use; verify its key type in the Supabase dashboard first.

## Correct configuration procedure

1. Open the Supabase project dashboard.
2. Open Project Settings and the API / API Keys section.
3. Copy the project URL.
4. Copy the publishable key, or the legacy anon public key if the project still uses the legacy key model.
5. In Hostinger's build environment configuration, set PUBLIC_SUPABASE_URL and PUBLIC_SUPABASE_PUBLISHABLE_KEY to those public values.
6. Preserve any other required variables when editing environment configuration. Some Hostinger operations replace the entire variable set.
7. Trigger a fresh Astro build so the static browser bundle receives the new values.
8. Inspect the built site and verify that no secret key appears in the generated JavaScript or source maps.

Do not paste key values into GitHub issues, commits, chat messages or public documentation.

## Database verification

Before enabling public sign-up:
- Confirm the initial migration is applied in the intended Supabase project.
- Confirm RLS is enabled on profiles and user_settings.
- Test read/write isolation using two separate test accounts.
- Test the auth.users trigger creates exactly one profile and settings row.
- Test email confirmation, sign-in, sign-out and password recovery.
- Test account deletion and the retention/deletion policy.
- Confirm no service-role key is used by the browser.

## Current status

The repository contains the initial migration and browser client. Hostinger variable names do not currently match the code. No authenticated database tests have been run through the available tools. Keep the account feature labelled experimental until these tests pass.
