#!/usr/bin/env node
// Issues a new installation token for one desktop installation.
//
//   npm run issue-token -- "Sevan's PC"
//
// Prints the token ONCE and the wrangler command that registers its hash.
// The token itself is never stored by the gateway; keep it only long enough
// to paste it into the desktop app's "Connect Live AI" dialog.

import { createHash, randomBytes, randomUUID } from "node:crypto";

const label = (process.argv[2] ?? "").trim();
if (!label || label.length > 80 || /['"\\;]/.test(label)) {
  console.error('Usage: npm run issue-token -- "<label, e.g. Sevan PC>" (no quotes or semicolons inside)');
  process.exit(1);
}

const token = `mrl_${randomBytes(32).toString("base64url")}`;
const hash = createHash("sha256").update(token).digest("hex");
const installId = randomUUID();
const createdAt = new Date().toISOString();
const sql = `INSERT INTO installations (install_id, token_hash, label, status, created_at) VALUES ('${installId}', '${hash}', '${label}', 'active', '${createdAt}');`;

console.log("\n1. Register the installation (run this command):\n");
console.log(`npx wrangler d1 execute mrl-gateway --remote --command "${sql}"`);
console.log("\n2. Paste this token into the desktop app (Live AI > Connect). It is shown only once:\n");
console.log(`   ${token}\n`);
console.log("To revoke it later:");
console.log(`npx wrangler d1 execute mrl-gateway --remote --command "UPDATE installations SET status = 'revoked' WHERE install_id = '${installId}';"\n`);
