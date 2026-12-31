import { createClient } from '@supabase/supabase-js';

const supabaseUrl = import.meta.env.PUBLIC_SUPABASE_URL;
const supabasePublishableKey = import.meta.env.PUBLIC_SUPABASE_PUBLISHABLE_KEY;

/**
 * Create the Lumina website's browser-safe Supabase client.
 * The public/publishable key is intended for client use; database access must
 * still be protected by Supabase Row Level Security policies.
 */
export function createLuminaSupabaseClient() {
  if (!supabaseUrl || !supabasePublishableKey) {
    throw new Error(
      'Supabase is not configured. Set PUBLIC_SUPABASE_URL and PUBLIC_SUPABASE_PUBLISHABLE_KEY.'
    );
  }

  return createClient(supabaseUrl, supabasePublishableKey);
}
