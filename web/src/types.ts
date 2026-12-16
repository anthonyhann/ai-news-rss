export type Lang = "zh" | "en";

export interface StorySource {
  item_id: string;
  source_id: string;
  source_name: string;
  kind: string;
  tier: number;
  title: string;
  url: string;
  author: string;
  published_at: string;
  excerpt?: string;
  score?: number | null;
}

export interface Story {
  id: string;
  primary_item_id: string;
  title_zh: string;
  title_en: string;
  summary_zh: string;
  summary_en: string;
  why_it_matters?: string;
  why_it_matters_en?: string;
  user_tip_zh?: string;
  user_tip_en?: string;
  background?: string;
  community?: string;
  tags?: string[];
  score: number;
  priority?: number;
  priority_kind?: string;
  breakdown?: Record<string, number>;
  confidence?: number;
  status?: string;
  first_seen_at: string;
  last_seen_at: string;
  sources: StorySource[];
  category?: string;
}

export interface BriefSummary {
  date: string;
  slot: string;
  lang: string;
  title: string;
  path: string;
}

export interface ActionOption {
  title: string;
  title_en?: string;
  why_now: string;
  why_now_en?: string;
  impact: number;
  feasibility: number;
  speed: number;
  confidence: number;
  evidence: string[];
}

export interface ActionPlan {
  date: string;
  candidates?: ActionOption[];
  top_action?: ActionOption;
  experiments: ActionOption[];
  watchlist: string[];
  watchlist_en?: string[];
  summary: string;
  summary_en?: string;
  model?: string;
}

export interface CreatorAngle {
  story_id: string;
  title_zh: string;
  title_en: string;
  hook_zh: string;
  hook_en: string;
  angle_zh: string;
  angle_en: string;
  format_zh: string;
  format_en: string;
  evidence_zh: string;
  evidence_en: string;
  counterpoint_zh: string;
  counterpoint_en: string;
  source_url: string;
}

export interface CreatorPack {
  daily_theme_zh: string;
  daily_theme_en: string;
  audience_tension_zh: string;
  audience_tension_en: string;
  angles: CreatorAngle[];
}

export interface TasteBet {
  story_id: string;
  title_zh: string;
  title_en: string;
  verdict_zh: string;
  verdict_en: string;
  why_zh: string;
  why_en: string;
  proof_zh: string;
  proof_en: string;
  caveat_zh: string;
  caveat_en: string;
}

export interface TasteDecline {
  title_zh: string;
  title_en: string;
  reason_zh: string;
  reason_en: string;
}

export interface TasteMemo {
  summary_zh: string;
  summary_en: string;
  bets: TasteBet[];
  declines: TasteDecline[];
  lessons_zh: string[];
  lessons_en: string[];
}

export interface LeaderSignal {
  speaker: string;
  title_zh: string;
  title_en: string;
  claim_zh: string;
  claim_en: string;
  source_name: string;
  source_url: string;
  published_at?: string | null;
}

export interface AgendaEvidence {
  title_zh: string;
  title_en: string;
  source_name: string;
  url: string;
}

export interface AgendaBet {
  id: string;
  story_ids: string[];
  title_zh: string;
  title_en: string;
  question_zh: string;
  question_en: string;
  thesis_zh: string;
  thesis_en: string;
  why_now_zh: string;
  why_now_en: string;
  impact_zh: string;
  impact_en: string;
  angle_zh: string;
  angle_en: string;
  proof_zh: string;
  proof_en: string;
  format_zh: string;
  format_en: string;
  hook_zh: string;
  hook_en: string;
  counterpoint_zh: string;
  counterpoint_en: string;
  heat: number;
  credibility: number;
  fit: number;
  virality: number;
  evidence: AgendaEvidence[];
}

export interface AgendaPack {
  date: string;
  window_days: number;
  theme_zh: string;
  theme_en: string;
  thesis_zh: string;
  thesis_en: string;
  narrative_zh: string;
  narrative_en: string;
  consensus_zh: string;
  consensus_en: string;
  tension_zh: string;
  tension_en: string;
  impact_zh: string;
  impact_en: string;
  leader_signals: LeaderSignal[];
  bets: AgendaBet[];
  declines: TasteDecline[];
  source_mix_zh: string;
  source_mix_en: string;
  model?: string;
}

export interface IntelItem {
  story_id: string;
  title_zh: string;
  title_en: string;
  fact_zh: string;
  fact_en: string;
  judgment_zh: string;
  judgment_en: string;
  verification_zh: string;
  verification_en: string;
  source_name: string;
  source_url: string;
}

export interface DealItem {
  id?: string;
  provider?: string;
  offer_type?: string;
  status?: string;
  title_zh: string;
  title_en: string;
  offer_zh: string;
  offer_en: string;
  eligibility_zh: string;
  eligibility_en: string;
  expiry_zh: string;
  expiry_en: string;
  verification_zh: string;
  verification_en: string;
  risk_zh: string;
  risk_en: string;
  source_name: string;
  source_url: string;
  verified_at?: string | null;
  expires_at?: string | null;
  priority?: number;
}

export interface OpportunityPack {
  intel: IntelItem[];
  deals: DealItem[];
  note_zh: string;
  note_en: string;
}

export interface SourceHealth {
  source_id: string;
  name: string;
  kind: string;
  tier: number;
  enabled: boolean;
  ok: boolean;
  item_count: number;
  error?: string | null;
  checked_at: string;
}

export interface RunStats {
  id: string;
  started_at: string;
  finished_at?: string | null;
  status: string;
  fetched: number;
  stories: number;
  scored: number;
  alerts: number;
  briefs: number;
  errors?: string[];
}

export interface Brief {
  schema_version: number;
  date: string;
  slot: string;
  lang: Lang;
  executive_summary: string[];
  sections: Array<{
    title_zh: string;
    title_en: string;
    items: Array<{
      story_id: string;
      title_zh: string;
      title_en: string;
      summary_zh: string;
      summary_en: string;
      why_it_matters: string;
      why_it_matters_en?: string;
      user_tip_zh?: string;
      user_tip_en?: string;
      background: string;
      community: string;
      tags: string[];
      score: number;
      priority?: number;
      priority_kind?: string;
      url: string;
      sources: StorySource[];
    }>;
  }>;
  top_signals: Brief["sections"][number]["items"];
  action_plan?: ActionPlan;
  creator_pack?: CreatorPack;
  taste_memo?: TasteMemo;
  agenda_pack?: AgendaPack;
  opportunity_pack?: OpportunityPack;
  markdown: string;
  model: string;
}

export interface FeedPayload {
  schema_version: number;
  generated_at: string;
  total_items: number;
  items: Story[];
  sources: SourceHealth[];
  briefs: BriefSummary[];
  action_plan?: ActionPlan;
  deals?: DealItem[];
  run: RunStats;
}

export interface RadarCandidate {
  story_id: string;
  title_zh: string;
  title_en: string;
  summary_zh: string;
  summary_en: string;
  url: string;
  video_url?: string | null;
  source: string;
  source_names?: string[];
  source_count: number;
  category: string;
  score: number;
  priority: number;
  final_viral_score: number;
  tier: string;
  tier_label_zh: string;
  tier_label_en: string;
  resonance_tags: string[];
  matched_entities: string[];
  last_seen_at: string;
}

export interface RadarEntityHeat {
  key: string;
  label: string;
  story_count: number;
  dimension_count: number;
  heat_score: number;
  dimensions: string[];
}

export interface RadarPayload {
  schema_version: number;
  generated_at: string;
  window_days: number;
  total_collected: number;
  top_candidates: RadarCandidate[];
  video_candidates?: RadarCandidate[];
  entity_heat: RadarEntityHeat[];
}
