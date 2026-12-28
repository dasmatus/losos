/* Made by scripts/graph.ts from edge/graph/graphql-manage/settings.graphql: change that. */

export interface GatewayEdge {
  /** What the settings file the edge started with holds. */
  measured: EdgeSettings;
  /** What the published image runs with. */
  defaults: EdgeSettings;
}

export interface EdgeSettings {
  /** How long a box may stay silent before its routes go. */
  heartbeat_ttl_secs: number | null;
  /** How often the edge checks its routes again. */
  reconcile_interval_secs: number | null;
  market: EdgeMarketSettings | null;
}

export interface EdgeMarketSettings {
  /** The operator's fee on an order, in basis points. */
  fee_bps: number | null;
  /** The most a coin payment's network fee may be, in basis points. */
  coin_fee_limit_bps: number | null;
  /** How long a box may be offline before its buyers are refunded. */
  offline_refund_after_secs: number | null;
  /** Lower-case ISO 4217. */
  currency: string | null;
  /** Pay sellers directly instead of through the platform. */
  direct_pay: boolean | null;
}

export interface SettingsDraftInput {
  edge: EdgeSettingsInput;
}

export interface EdgeSettingsInput {
  heartbeat_ttl_secs?: number | null;
  reconcile_interval_secs?: number | null;
  market?: EdgeMarketSettingsInput | null;
}

export interface EdgeMarketSettingsInput {
  fee_bps?: number | null;
  coin_fee_limit_bps?: number | null;
  offline_refund_after_secs?: number | null;
  currency?: string | null;
  direct_pay?: boolean | null;
}

export interface SettingsDraft {
  /** The whole settings file as text. */
  settings: string;
}
