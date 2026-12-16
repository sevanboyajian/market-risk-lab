// Per-installation bearer tokens (gating layer 1 at the gateway). Tokens are
// random, issued by the course operator, revocable, and stored only as hashes.

/** "mrl_" followed by 43 base64url characters (32 random bytes). */
const TOKEN_PATTERN = /^mrl_[A-Za-z0-9_-]{43}$/;

export function bearerToken(header: string | null): string | null {
  if (!header) return null;
  const match = /^Bearer (\S+)$/.exec(header.trim());
  const token = match?.[1];
  return token && TOKEN_PATTERN.test(token) ? token : null;
}

export async function hashToken(token: string): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(token));
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
