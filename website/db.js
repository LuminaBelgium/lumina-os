import { createClient } from '@supabase/supabase-js';

const supabaseUrl = process.env.SUPABASE_URL;
const supabaseKey =
  process.env.SUPABASE_ANON_KEY ??
  process.env.SUPABASE_PUBLISHABLE_KEY;

if (!supabaseUrl || !supabaseKey) {
  throw new Error(
    'Supabase is not configured. Set SUPABASE_URL and SUPABASE_ANON_KEY in the Hostinger environment.'
  );
}

export const supabase = createClient(supabaseUrl, supabaseKey);
