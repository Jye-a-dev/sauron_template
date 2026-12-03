import dotenv from 'dotenv';
import { z } from 'zod';

dotenv.config({ quiet: true });

export const envSchema = z.object({
  PORT: z.coerce.number().int().min(1).max(65535).default(5000),
  VITE_APP_URL: z.string().url().default('http://localhost:5000'),
  VITE_API_BASE_URL: z.string().url().default('http://localhost:8000/api'),
  VITE_APP_NAME: z.string().min(1).default('Sauron Template'),
});

export function loadAndValidateEnv() {
  const parsed = envSchema.safeParse(process.env);
  if (!parsed.success) {
    const formatted = parsed.error.issues
      .map((issue) => `${issue.path.join('.')}: ${issue.message}`)
      .join('; ');
    console.error(`[env] Invalid environment configuration: ${formatted}`);
    process.exit(1);
  }
  return parsed.data;
}
