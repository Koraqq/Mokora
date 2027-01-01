import type { LucideIcon } from 'lucide-react'
import { Bot, Gamepad2 } from 'lucide-react'

/** One feature highlight inside an announcement's expanded view. */
export type AnnouncementFeature = {
  icon: LucideIcon
  /**
   * i18n leaf name: the dialog reads
   * `announcements.entries.<id>.<key>_title` and `…_desc`.
   */
  key: string
}

/** The sections of a release's notes, in the order they are shown;
 *  `planned` is what the next releases are to bring. */
export const NOTE_SECTIONS = ['added', 'removed', 'fixed', 'planned'] as const
export type NoteSection = (typeof NOTE_SECTIONS)[number]

/**
 * A release's notes, the text published with it on GitHub: per section,
 * i18n leaf names read from `announcements.entries.<id>.<item>`.
 */
export type ReleaseNotes = Partial<Record<NoteSection, string[]>>

export type AnnouncementEntry = {
  /** Stable i18n slug: strings live under `announcements.entries.<id>`. */
  id: string
  /**
   * Publish date, ISO `YYYY-MM-DD`. Must be unique and strictly
   * descending down the array — it doubles as the "which announcements
   * has the user seen" ordering.
   */
  date: string
  /**
   * For release announcements: the exact Cargo.toml package version,
   * rendered as a badge on the row. Product news entries omit this.
   * Purely cosmetic — it does not gate visibility. Entries are bundled
   * into the build, so a client that can see an entry is already on the
   * matching release (or newer); there is nothing to hide.
   */
  version?: string
  /** Optional bundled image shown expanded; requires `<id>.image_alt`. */
  image?: string
  /** Optional external action URL; requires `<id>.link_label`. */
  link?: string
  /**
   * Shown above every other entry whatever its date (the welcome card).
   * The date still orders the array and the seen baseline.
   */
  pinned?: boolean
  /** Highlights in a two-column grid. An entry has these, notes, or both. */
  features?: AnnouncementFeature[]
  /** For release announcements: the release notes, section by section. */
  notes?: ReleaseNotes
}

/**
 * All in-app announcements, newest first. Add an entry (plus locale
 * strings in all four i18n resources) for every release BEFORE tagging
 * it — the release tagging script refuses to tag a version that has no
 * committed entry here. See README.md in this directory for the workflow.
 */
export const ANNOUNCEMENTS: AnnouncementEntry[] = [
  {
    id: 'v0_2_6',
    date: '2027-01-01',
    version: '0.2.6',
    notes: {
      added: ['mora_yonma', 'history_buttons', 'driver_progress'],
      fixed: ['web_pages', 'driver_download', 'share_import', 'settings_draft', 'log_privacy'],
      planned: ['steam_full_auto', 'game_review'],
    },
  },
  {
    id: 'v0_2_5',
    date: '2026-12-30',
    version: '0.2.5',
    notes: {
      added: ['majsoul_steam', 'steam_connection', 'required_update', 'old_installers'],
      fixed: ['crash', 'settings_redesign', 'recent_games', 'cut_text', 'log_masking'],
      planned: ['steam_full_auto', 'mora_yonma'],
    },
  },
  {
    id: 'v0_2_4',
    date: '2026-12-28',
    version: '0.2.4',
    notes: {
      added: ['riichi_city'],
      fixed: ['round_count', 'furiten', 'blank_account'],
      planned: ['riichi_city_full_auto', 'mora_yonma', 'majsoul_steam'],
    },
  },
  {
    id: 'v0_2_3',
    date: '2026-12-23',
    version: '0.2.3',
    notes: {
      added: ['review_redesign', 'sanma_grades', 'mora_sanma'],
      planned: ['yonma_grades', 'new_games'],
    },
  },
  {
    id: 'v0_2_2',
    date: '2026-12-22',
    version: '0.2.2',
    notes: {
      fixed: ['old_logs', 'first_account', 'friend_import', 'ai_update', 'closed_account', 'pip_switch'],
      planned: ['new_games'],
    },
  },
  {
    id: 'v0_2_1',
    date: '2026-12-21',
    version: '0.2.1',
    notes: {
      added: ['pip', 'new_characters'],
      planned: ['new_games'],
    },
  },
  {
    id: 'v0_2_0',
    date: '2026-12-19',
    version: '0.2.0',
    notes: {
      added: ['launch_animation', 'panel_fold'],
      fixed: ['logo_spot', 'crimson_actions'],
      planned: ['new_games'],
    },
  },
  {
    id: 'v0_1_10',
    date: '2026-12-04',
    version: '0.1.10',
    notes: {
      added: ['language_sync', 'notice_languages'],
      fixed: ['login', 'logs', 'installer_bar', 'updating'],
      planned: ['tenhou_more', 'new_games'],
    },
  },
  {
    id: 'v0_1_9',
    date: '2026-12-01',
    version: '0.1.9',
    notes: {
      added: ['tenhou_id_full'],
      fixed: ['log_ids', 'id_display', 'dialogs'],
      planned: ['tenhou_more', 'new_games'],
    },
  },
  {
    id: 'v0_1_8',
    date: '2026-11-24',
    version: '0.1.8',
    notes: {
      added: ['tenhou', 'tenhou_features', 'top_n', 'characters'],
      planned: ['tenhou_more'],
    },
  },
  {
    id: 'v0_1_7',
    date: '2026-11-11',
    version: '0.1.7',
    notes: {
      added: ['crimson', 'riichi_bot', 'bot_settings', 'bots_page', 'accounts_page'],
      fixed: ['macro_switch', 'first_account'],
      planned: ['other_riichi'],
    },
  },
  {
    id: 'v0_1_6',
    date: '2026-11-07',
    version: '0.1.6',
    notes: {
      fixed: ['macro_status', 'new_account_name', 'switch_on_midturn', 'multi_account_overlap'],
      planned: ['bloodshed_ai', 'other_riichi'],
    },
  },
  {
    id: 'v0_1_5',
    date: '2026-11-04',
    version: '0.1.5',
    notes: {
      added: ['bot_switch_motion'],
      fixed: ['game_page_commands', 'account_refresh'],
      planned: ['bloodshed_ai', 'other_riichi'],
    },
  },
  {
    id: 'v0_1_4',
    date: '2026-11-03',
    version: '0.1.4',
    notes: {
      added: ['share_records', 'macro', 'sidebar_links'],
      fixed: ['toolbar_lag'],
      planned: ['other_games'],
    },
  },
  {
    id: 'v0_1_3',
    date: '2026-11-02',
    version: '0.1.3',
    notes: {
      fixed: ['multi_screen'],
      planned: ['share_records', 'other_games'],
    },
  },
  {
    id: 'v0_1_2',
    date: '2026-10-30',
    version: '0.1.2',
    notes: {
      added: ['linux_support', 'appearance_page', 'manual_update', 'room_highest', 'sidebar_order'],
      fixed: ['dialog_blur', 'autoplay_fixes', 'top_discards', 'visual_feel'],
      planned: ['share_records', 'other_games'],
    },
  },
  {
    id: 'v0_1_1',
    date: '2026-10-26',
    version: '0.1.1',
    notes: {
      added: ['member_multi_screen', 'info_panel_side', 'discord_link'],
      fixed: [
        'account_switch_stuck',
        'toolbar_flicker',
        'toolbar_layer',
        'membership_switch',
        'long_run_freeze',
        'dialog_partial',
        'settings_save',
        'resource_saving_stuck',
      ],
      planned: ['linux_0_1_2', 'appearance_settings'],
    },
  },
  {
    id: 'v0_1_0',
    date: '2026-10-23',
    version: '0.1.0',
    notes: {
      added: ['live_info', 'builtin_models', 'autoplay', 'multi_account', 'history', 'languages'],
      planned: ['planned_tenhou', 'planned_split_view'],
    },
  },
  {
    id: 'welcome',
    date: '2026-10-19',
    pinned: true,
    features: [
      { icon: Bot, key: 'bot' },
      { icon: Gamepad2, key: 'majsoul' },
    ],
  },
]
