import dotenv from 'dotenv';
import { z } from 'zod';

dotenv.config({ quiet: true });

export const envSchema = z.object({
  PORT: z.coerce.number().int().min(1).max(65535).default(5000),
  VITE_APP_URL: z.string().url().default('http://localhost:5000'),
  VITE_API_BASE_URL: z.string().url().default('http://localhost:8000/api'),
  VITE_APP_NAME: z.string().min(1).default('Sauron Template'),
});

export type AppEnv = z.infer<typeof envSchema>;

export function validateEnv(rawEnv: Record<string, string | undefined> = process.env): AppEnv {
  const parsed = envSchema.safeParse(rawEnv);
  if (!parsed.success) {
    const formatted = parsed.error.issues
      .map((issue) => `${issue.path.join('.')}: ${issue.message}`)
      .join('; ');
    throw new Error(`Invalid environment variables: ${formatted}`);
  }
  return parsed.data;
}
