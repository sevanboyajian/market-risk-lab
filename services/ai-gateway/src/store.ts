// Installation registry and usage counters (gating layer 6). Records hold
// pseudonymous installation ids, categories, counts, and timestamps only.

import type { Scope } from "./types";

export type InstallationStatus = "active" | "suspended" | "revoked";

export interface Installation {
  installId: string;
  status: InstallationStatus;
}

export interface RequestCounts {
  hour: number;
  day: number;
  globalDay: number;
}

export interface TurnOutcome {
  scope: Scope | null;
  injection: boolean;
  blockedOutput: boolean;
  providerError: boolean;
  inputTokens: number;
  outputTokens: number;
}

export interface GatewayStore {
  findInstallation(tokenHash: string): Promise<Installation | null>;
  /** Counts one request and returns the updated counts. */
  recordRequest(installId: string, now: Date): Promise<RequestCounts>;
  recordOutcome(installId: string, now: Date, outcome: TurnOutcome): Promise<void>;
}

/** UTC hour bucket, e.g. "2026-12-16T19". */
export function hourBucket(now: Date): string {
  return now.toISOString().slice(0, 13);
}

function dayPrefix(now: Date): string {
  return `${now.toISOString().slice(0, 10)}%`;
}

const SCOPE_COLUMNS: Record<Scope, string> = {
  in_scope: "in_scope",
  adjacent: "adjacent",
  off_topic: "off_topic",
  prohibited: "prohibited",
};

export class D1Store implements GatewayStore {
  constructor(private readonly db: D1Database) {}

  async findInstallation(tokenHash: string): Promise<Installation | null> {
    const row = await this.db
      .prepare("SELECT install_id, status FROM installations WHERE token_hash = ?")
      .bind(tokenHash)
      .first<{ install_id: string; status: InstallationStatus }>();
    return row ? { installId: row.install_id, status: row.status } : null;
  }

  async recordRequest(installId: string, now: Date): Promise<RequestCounts> {
    const hour = hourBucket(now);
    const day = dayPrefix(now);
    const [upsert, installDay, globalDay] = await this.db.batch<{ n: number }>([
      this.db
        .prepare(
          `INSERT INTO usage_hourly (install_id, hour, requests) VALUES (?, ?, 1)
           ON CONFLICT (install_id, hour) DO UPDATE SET requests = requests + 1
           RETURNING requests AS n`,
        )
        .bind(installId, hour),
      this.db
        .prepare("SELECT COALESCE(SUM(requests), 0) AS n FROM usage_hourly WHERE install_id = ? AND hour LIKE ?")
        .bind(installId, day),
      this.db.prepare("SELECT COALESCE(SUM(requests), 0) AS n FROM usage_hourly WHERE hour LIKE ?").bind(day),
    ]);
    return {
      hour: upsert?.results[0]?.n ?? 0,
      day: installDay?.results[0]?.n ?? 0,
      globalDay: globalDay?.results[0]?.n ?? 0,
    };
  }

  async recordOutcome(installId: string, now: Date, o: TurnOutcome): Promise<void> {
    const scopeColumn = o.scope ? SCOPE_COLUMNS[o.scope] : null;
    const scopeSet = scopeColumn ? `, ${scopeColumn} = ${scopeColumn} + 1` : "";
    await this.db
      .prepare(
        `UPDATE usage_hourly SET
           injection_flags = injection_flags + ?,
           blocked_outputs = blocked_outputs + ?,
           provider_errors = provider_errors + ?,
           input_tokens = input_tokens + ?,
           output_tokens = output_tokens + ?${scopeSet}
         WHERE install_id = ? AND hour = ?`,
      )
      .bind(
        o.injection ? 1 : 0,
        o.blockedOutput ? 1 : 0,
        o.providerError ? 1 : 0,
        o.inputTokens,
        o.outputTokens,
        installId,
        hourBucket(now),
      )
      .run();
  }
}

/** In-memory store for tests and local experiments. */
export class MemoryStore implements GatewayStore {
  readonly installations = new Map<string, Installation>();
  readonly rows = new Map<string, Record<string, number>>();

  async findInstallation(tokenHash: string): Promise<Installation | null> {
    return this.installations.get(tokenHash) ?? null;
  }

  private row(installId: string, now: Date): Record<string, number> {
    const key = `${installId}|${hourBucket(now)}`;
    let row = this.rows.get(key);
    if (!row) {
      row = {};
      this.rows.set(key, row);
    }
    return row;
  }

  private sum(filter: (key: string) => boolean): number {
    let total = 0;
    for (const [key, row] of this.rows) if (filter(key)) total += row.requests ?? 0;
    return total;
  }

  async recordRequest(installId: string, now: Date): Promise<RequestCounts> {
    const row = this.row(installId, now);
    row.requests = (row.requests ?? 0) + 1;
    const day = now.toISOString().slice(0, 10);
    return {
      hour: row.requests,
      day: this.sum((k) => k.startsWith(`${installId}|${day}`)),
      globalDay: this.sum((k) => k.split("|")[1]?.startsWith(day) ?? false),
    };
  }

  async recordOutcome(installId: string, now: Date, o: TurnOutcome): Promise<void> {
    const row = this.row(installId, now);
    const add = (k: string, n: number) => (row[k] = (row[k] ?? 0) + n);
    if (o.scope) add(o.scope, 1);
    add("injection_flags", o.injection ? 1 : 0);
    add("blocked_outputs", o.blockedOutput ? 1 : 0);
    add("provider_errors", o.providerError ? 1 : 0);
    add("input_tokens", o.inputTokens);
    add("output_tokens", o.outputTokens);
  }
}
