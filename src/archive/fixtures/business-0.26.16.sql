-- The archive schema ZapFast Business 0.26.16 leaves on disk, with one
-- synthetic row or more in every table. No real chat, number or name.

CREATE TABLE chats (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    last_activity INTEGER NOT NULL DEFAULT 0,
    unread INTEGER NOT NULL DEFAULT 0,
    archived INTEGER NOT NULL DEFAULT 0,
    pinned INTEGER NOT NULL DEFAULT 0,
    muted_until INTEGER,
    locked INTEGER NOT NULL DEFAULT 0
, participants TEXT NOT NULL DEFAULT '[]', read_only INTEGER NOT NULL DEFAULT 0, read_through INTEGER, pending_read INTEGER, ephemeral_expiration INTEGER, ephemeral_setting_timestamp INTEGER, pinned_at INTEGER NOT NULL DEFAULT 0, pin_updated_at INTEGER, mute_updated_at INTEGER, lock_updated_at INTEGER, archive_updated_at INTEGER, notification_sound TEXT, left INTEGER NOT NULL DEFAULT 0, group_subject_known INTEGER NOT NULL DEFAULT 0, marked_unread INTEGER NOT NULL DEFAULT 0, pending_unread INTEGER, info_locked INTEGER, group_admin INTEGER NOT NULL DEFAULT 0, history_start INTEGER NOT NULL DEFAULT 0, description TEXT);
CREATE TABLE messages (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    sender TEXT NOT NULL,
    sender_name TEXT,
    from_me INTEGER NOT NULL,
    timestamp INTEGER NOT NULL,
    content TEXT NOT NULL,
    status INTEGER NOT NULL DEFAULT 0,
    quoted TEXT,
    reactions TEXT NOT NULL DEFAULT '[]',
    edited INTEGER NOT NULL DEFAULT 0,
    raw BLOB,
    revoked INTEGER NOT NULL DEFAULT 0, thumbnail BLOB, mentions TEXT NOT NULL DEFAULT '[]', forwarded INTEGER NOT NULL DEFAULT 0, delivered_at INTEGER, read_at INTEGER,
    PRIMARY KEY (chat, id)
);
CREATE TABLE contacts (
    id TEXT PRIMARY KEY,
    full_name TEXT,
    push_name TEXT
, first_name TEXT);
CREATE TABLE meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE chat_removals (
    chat TEXT PRIMARY KEY,
    through INTEGER NOT NULL
);
CREATE TABLE lids (
    lid TEXT PRIMARY KEY,
    pn TEXT NOT NULL
);
CREATE TABLE stickers (
    hash TEXT PRIMARY KEY,
    raw BLOB NOT NULL,
    last_used INTEGER NOT NULL DEFAULT 0,
    weight REAL NOT NULL DEFAULT 0,
    path TEXT
);
CREATE TABLE group_receipts (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    recipient TEXT NOT NULL,
    expected INTEGER NOT NULL DEFAULT 0,
    status INTEGER NOT NULL DEFAULT 0,
    delivered_at INTEGER,
    read_at INTEGER,
    played_at INTEGER,
    PRIMARY KEY (chat, id, recipient)
);
CREATE TABLE local_labels (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    color TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE local_chat_labels (
    chat TEXT NOT NULL,
    label TEXT NOT NULL,
    PRIMARY KEY (chat, label)
);
CREATE TABLE business_quick_replies (
    id TEXT PRIMARY KEY,
    shortcut TEXT NOT NULL,
    message TEXT NOT NULL,
    keywords TEXT NOT NULL,
    count INTEGER NOT NULL DEFAULT 0,
    voice BLOB
);
CREATE TABLE business_broadcast_lists (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    chats TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE crm_columns (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    color TEXT NOT NULL,
    sort_order INTEGER NOT NULL
);
CREATE TABLE crm_deals (
    chat_id TEXT PRIMARY KEY,
    column_id TEXT NOT NULL,
    value_cents INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    tags TEXT NOT NULL DEFAULT '[]',
    updated_at INTEGER NOT NULL
);
CREATE TABLE crm_followups (
    id TEXT PRIMARY KEY,
    chat_id TEXT NOT NULL,
    title TEXT NOT NULL,
    remind_at INTEGER NOT NULL,
    done INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);
CREATE TABLE crm_tasks (
    id TEXT PRIMARY KEY,
    chat_id TEXT,
    project_id TEXT,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'todo',
    priority TEXT NOT NULL DEFAULT 'normal',
    kind TEXT NOT NULL DEFAULT 'task',
    duration_minutes INTEGER,
    assignee TEXT NOT NULL DEFAULT '',
    call_result TEXT NOT NULL DEFAULT '',
    next_step TEXT NOT NULL DEFAULT '',
    revenue_cents INTEGER NOT NULL DEFAULT 0,
    due_at INTEGER,
    completed_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE crm_projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'client',
    status TEXT NOT NULL DEFAULT 'active',
    color TEXT NOT NULL DEFAULT '#00a884',
    icon TEXT NOT NULL DEFAULT 'briefcase',
    start_at INTEGER,
    due_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    assignee TEXT NOT NULL DEFAULT '',
    client_name TEXT NOT NULL DEFAULT '',
    client_phone TEXT NOT NULL DEFAULT '',
    client_email TEXT NOT NULL DEFAULT ''
);
CREATE TABLE crm_project_chats (
    project_id TEXT NOT NULL,
    chat_id TEXT NOT NULL,
    PRIMARY KEY (project_id, chat_id)
);
CREATE TABLE polls (
    chat TEXT NOT NULL, id TEXT NOT NULL, creator TEXT NOT NULL, secret BLOB NOT NULL,
    PRIMARY KEY (chat, id)
);
CREATE TABLE poll_history (
    chat TEXT NOT NULL, id TEXT NOT NULL, PRIMARY KEY (chat, id)
);
CREATE TABLE poll_votes (
    chat TEXT NOT NULL, poll TEXT NOT NULL, voter TEXT NOT NULL, sender TEXT NOT NULL,
    update_id TEXT NOT NULL, at INTEGER NOT NULL, from_me INTEGER NOT NULL,
    choices TEXT, encrypted BLOB, attempted INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (chat, poll, voter)
);
CREATE TABLE drafts (
    chat TEXT PRIMARY KEY,
    text TEXT NOT NULL,
    updated_at INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE scheduled_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chat TEXT NOT NULL,
    text TEXT NOT NULL,
    mentions TEXT NOT NULL DEFAULT '[]',
    quoting TEXT,
    send_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
, kind TEXT NOT NULL DEFAULT 'text', voice BLOB);
CREATE TABLE removed_recent_stickers (
    hash TEXT PRIMARY KEY,
    removed_at INTEGER NOT NULL
);
CREATE TABLE favorite_stickers (
    hash TEXT PRIMARY KEY,
    favorite INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    action BLOB,
    pushed INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE favorites (
    chat TEXT PRIMARY KEY,
    jid TEXT NOT NULL,
    position INTEGER NOT NULL
);
CREATE TABLE favorite_changes (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    chat TEXT NOT NULL,
    favorite INTEGER NOT NULL
);
CREATE TABLE contact_origins (
    chat_id TEXT PRIMARY KEY,
    ad_id TEXT,
    ad_name TEXT NOT NULL DEFAULT '',
    campaign_name TEXT NOT NULL DEFAULT '',
    adset_name TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL DEFAULT '',
    body TEXT NOT NULL DEFAULT '',
    source_type TEXT NOT NULL DEFAULT '',
    source_url TEXT NOT NULL DEFAULT '',
    thumbnail BLOB,
    thumbnail_path TEXT,
    ctwa_clid TEXT,
    first_contact_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE ad_campaign_mappings (
    ad_id TEXT PRIMARY KEY,
    ad_name TEXT NOT NULL DEFAULT '',
    campaign_name TEXT NOT NULL DEFAULT '',
    adset_name TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT 'manual',
    updated_at INTEGER NOT NULL
);
CREATE TABLE ctwa_discovery_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chat_masked TEXT NOT NULL,
    is_first_contact INTEGER NOT NULL,
    ad_id TEXT,
    title TEXT,
    body TEXT,
    media_type TEXT,
    source_url TEXT,
    source_type TEXT,
    has_thumbnail INTEGER NOT NULL DEFAULT 0,
    thumbnail_bytes INTEGER NOT NULL DEFAULT 0,
    ctwa_clid TEXT,
    ref_param TEXT,
    utm_source TEXT,
    utm_campaign TEXT,
    conversion_source TEXT,
    has_signals INTEGER NOT NULL DEFAULT 0,
    has_payload INTEGER NOT NULL DEFAULT 0,
    greeting_message TEXT,
    created_at INTEGER NOT NULL
);
CREATE TABLE text_attribution_rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ad_id TEXT,
    ad_name TEXT NOT NULL DEFAULT '',
    campaign_name TEXT NOT NULL DEFAULT '',
    adset_name TEXT NOT NULL DEFAULT '',
    pattern TEXT NOT NULL,
    match_type TEXT NOT NULL DEFAULT 'contains',
    case_sensitive INTEGER NOT NULL DEFAULT 0,
    active INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL
);
CREATE TABLE meta_conversion_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chat_id TEXT NOT NULL,
    event_name TEXT NOT NULL DEFAULT 'Purchase',
    value_cents INTEGER NOT NULL DEFAULT 0,
    currency TEXT NOT NULL DEFAULT 'BRL',
    ctwa_clid TEXT,
    phone_masked TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'sent',
    response_json TEXT NOT NULL DEFAULT '',
    error_message TEXT NOT NULL DEFAULT '',
    sent_at INTEGER NOT NULL
);
CREATE INDEX messages_by_time ON messages (chat, timestamp);
CREATE INDEX messages_stickers ON messages (from_me, timestamp)
    WHERE json_extract(content, '$.kind') = 'sticker';
CREATE INDEX group_receipts_by_recipient ON group_receipts (recipient);
CREATE INDEX local_chat_labels_by_label ON local_chat_labels (label);
CREATE INDEX idx_crm_followups_remind ON crm_followups (remind_at, done);
CREATE INDEX idx_crm_tasks_status_due ON crm_tasks (status, due_at);
CREATE INDEX idx_crm_tasks_chat ON crm_tasks (chat_id);
CREATE INDEX idx_crm_project_chats_chat ON crm_project_chats (chat_id);
CREATE INDEX pending_poll_votes ON poll_votes (at)
    WHERE choices IS NULL AND encrypted IS NOT NULL AND attempted = 0;
CREATE INDEX scheduled_messages_due ON scheduled_messages(send_at, id);
CREATE INDEX idx_contact_origins_ad ON contact_origins (ad_id);
CREATE INDEX idx_contact_origins_campaign ON contact_origins (campaign_name);
CREATE INDEX idx_ctwa_logs_created ON ctwa_discovery_logs (created_at DESC);
CREATE INDEX idx_meta_conversion_logs_chat ON meta_conversion_logs (chat_id, sent_at DESC);
CREATE TRIGGER delete_group_receipts AFTER DELETE ON messages BEGIN
    DELETE FROM group_receipts WHERE chat = OLD.chat AND id = OLD.id;
END;
CREATE TRIGGER delete_poll_history AFTER DELETE ON messages BEGIN
    DELETE FROM poll_history WHERE chat = OLD.chat AND id = OLD.id;
END;
CREATE TRIGGER delete_polls AFTER DELETE ON messages BEGIN
    DELETE FROM polls WHERE chat = OLD.chat AND id = OLD.id;
    DELETE FROM poll_votes WHERE chat = OLD.chat AND poll = OLD.id;
END;
INSERT INTO chats (id, name, kind, last_activity, unread, archived, pinned, muted_until, locked, participants, read_only, read_through, pending_read, ephemeral_expiration, ephemeral_setting_timestamp, pinned_at, pin_updated_at, mute_updated_at, lock_updated_at, archive_updated_at, notification_sound, left, group_subject_known, marked_unread, pending_unread, info_locked, group_admin, history_start, description) VALUES ('fixture@g.us', 'Grupo ficticio', 'group', 1790000004, 2, 0, 1, NULL, 0, '["a@s.whatsapp.net"]', 0, 1790000012, NULL, NULL, 1, 1790000016, 1790000017, 1790000018, 1790000019, 1790000020, NULL, 0, 1, 0, NULL, 1, 1, 0, 'Descricao ficticia');
INSERT INTO chats (id, name, kind, last_activity, unread, archived, pinned, muted_until, locked, participants, read_only, read_through, pending_read, ephemeral_expiration, ephemeral_setting_timestamp, pinned_at, pin_updated_at, mute_updated_at, lock_updated_at, archive_updated_at, notification_sound, left, group_subject_known, marked_unread, pending_unread, info_locked, group_admin, history_start, description) VALUES ('a@s.whatsapp.net', 'Cliente ficticio', 'direct', 1790000033, 0, 0, 0, NULL, 0, '[]', 0, 1790000041, NULL, NULL, 1, 1790000045, 1790000046, 1790000047, 1790000048, 1790000049, NULL, 0, 1, 0, NULL, 1, 1, 0, NULL);
INSERT INTO messages (chat, id, sender, sender_name, from_me, timestamp, content, status, quoted, reactions, edited, raw, revoked, thumbnail, mentions, forwarded, delivered_at, read_at) VALUES ('fixture@g.us', 'm1', 'a@s.whatsapp.net', 'messages.sender_name', 0, 1790000000, '{"kind":"text","text":"ola"}', 0, NULL, '[]', 0, x'01020304', 0, x'01020304', '["a@s.whatsapp.net"]', 0, NULL, NULL);
INSERT INTO messages (chat, id, sender, sender_name, from_me, timestamp, content, status, quoted, reactions, edited, raw, revoked, thumbnail, mentions, forwarded, delivered_at, read_at) VALUES ('fixture@g.us', 'm2', 'a@s.whatsapp.net', 'messages.sender_name', 0, 1790000005, '{"kind":"text","text":"apagada pelo contato"}', 0, NULL, '[]', 0, x'01020304', 1, x'01020304', '["a@s.whatsapp.net"]', 0, NULL, NULL);
INSERT INTO contacts (id, full_name, push_name, first_name) VALUES ('a@s.whatsapp.net', 'contacts.full_name', 'contacts.push_name', 'contacts.first_name');
INSERT INTO meta (key, value) VALUES ('fixture', 'kept');
INSERT INTO chat_removals (chat, through) VALUES ('removed@s.whatsapp.net', 1);
INSERT INTO lids (lid, pn) VALUES ('1@lid', 'a@s.whatsapp.net');
INSERT INTO stickers (hash, raw, last_used, weight, path) VALUES ('stickers.hash', x'01020304', 1790000107, 1.5, 'stickers.path');
INSERT INTO group_receipts (chat, id, recipient, expected, status, delivered_at, read_at, played_at) VALUES ('fixture@g.us', 'm1', 'a@s.whatsapp.net', 1, 1, 1790000115, 1790000116, 1790000117);
INSERT INTO local_labels (id, name, color, created_at) VALUES ('l1', 'Cliente', '#22c55e', 1790000121);
INSERT INTO local_chat_labels (chat, label) VALUES ('fixture@g.us', 'l1');
INSERT INTO business_quick_replies (id, shortcut, message, keywords, count, voice) VALUES ('business_quick_replies.id', 'business_quick_replies.shortcut', 'business_quick_replies.message', '["preco"]', 1, x'01020304');
INSERT INTO business_broadcast_lists (id, name, chats, created_at) VALUES ('business_broadcast_lists.id', 'business_broadcast_lists.name', '["a@s.whatsapp.net"]', 1790000133);
INSERT INTO crm_columns (id, title, color, sort_order) VALUES ('col1', 'Negociando', '#22c55e', 1);
INSERT INTO crm_deals (chat_id, column_id, value_cents, notes, tags, updated_at) VALUES ('fixture@g.us', 'col1', 12345, 'crm_deals.notes', '["vip"]', 1790000143);
INSERT INTO crm_followups (id, chat_id, title, remind_at, done, created_at) VALUES ('f1', 'fixture@g.us', 'crm_followups.title', 4102444800, 0, 1790000149);
INSERT INTO crm_tasks (id, chat_id, project_id, title, description, status, priority, kind, duration_minutes, assignee, call_result, next_step, revenue_cents, due_at, completed_at, created_at, updated_at) VALUES ('t1', 'fixture@g.us', 'p1', 'crm_tasks.title', 'crm_tasks.description', 'todo', 'normal', 'task', 1, 'crm_tasks.assignee', 'crm_tasks.call_result', 'crm_tasks.next_step', 1, 1790000163, NULL, 1790000165, 1790000166);
INSERT INTO crm_tasks (id, chat_id, project_id, title, description, status, priority, kind, duration_minutes, assignee, call_result, next_step, revenue_cents, due_at, completed_at, created_at, updated_at) VALUES ('t2', 'fixture@g.us', NULL, 'crm_tasks.title', 'crm_tasks.description', 'done', 'high', 'call', 1, 'crm_tasks.assignee', 'crm_tasks.call_result', 'crm_tasks.next_step', 1, 1790000180, 1790000181, 1790000182, 1790000183);
INSERT INTO crm_projects (id, name, description, kind, status, color, icon, start_at, due_at, created_at, updated_at, assignee, client_name, client_phone, client_email) VALUES ('p1', 'crm_projects.name', 'crm_projects.description', 'client', 'active', '#22c55e', 'crm_projects.icon', 1790000191, 1790000192, 1790000193, 1790000194, 'crm_projects.assignee', 'crm_projects.client_name', 'crm_projects.client_phone', 'crm_projects.client_email');
INSERT INTO crm_project_chats (project_id, chat_id) VALUES ('p1', 'fixture@g.us');
INSERT INTO polls (chat, id, creator, secret) VALUES ('fixture@g.us', 'm1', 'a@s.whatsapp.net', x'01020304');
INSERT INTO poll_history (chat, id) VALUES ('fixture@g.us', 'm1');
INSERT INTO poll_votes (chat, poll, voter, sender, update_id, at, from_me, choices, encrypted, attempted) VALUES ('fixture@g.us', 'm1', 'a@s.whatsapp.net', 'a@s.whatsapp.net', 'poll_votes.update_id', 1790000212, 1, '[]', NULL, 1);
INSERT INTO drafts (chat, text, updated_at) VALUES ('fixture@g.us', 'drafts.text', 1790000219);
INSERT INTO scheduled_messages (id, chat, text, mentions, quoting, send_at, created_at, kind, voice) VALUES (1, 'fixture@g.us', 'scheduled_messages.text', '["a@s.whatsapp.net"]', 'm1', 4102444800, 1790000226, 'text', NULL);
INSERT INTO scheduled_messages (id, chat, text, mentions, quoting, send_at, created_at, kind, voice) VALUES (2, 'fixture@g.us', '', '["a@s.whatsapp.net"]', NULL, 4102444800, 1790000235, 'voice', x'0000003f');
INSERT INTO removed_recent_stickers (hash, removed_at) VALUES ('removed_recent_stickers.hash', 1790000239);
INSERT INTO favorite_stickers (hash, favorite, updated_at, action, pushed) VALUES ('favorite_stickers.hash', 1, 1790000242, x'01020304', 1);
INSERT INTO favorites (chat, jid, position) VALUES ('fixture@g.us', 'fixture@g.us', 0);
INSERT INTO favorite_changes (seq, chat, favorite) VALUES (1, 'fixture@g.us', 1);
INSERT INTO contact_origins (chat_id, ad_id, ad_name, campaign_name, adset_name, title, body, source_type, source_url, thumbnail, thumbnail_path, ctwa_clid, first_contact_at, created_at) VALUES ('fixture@g.us', 'contact_origins.ad_id', 'contact_origins.ad_name', 'contact_origins.campaign_name', 'contact_origins.adset_name', 'contact_origins.title', 'contact_origins.body', 'contact_origins.source_type', 'contact_origins.source_url', x'01020304', NULL, 'contact_origins.ctwa_clid', 1790000263, 1790000264);
INSERT INTO ad_campaign_mappings (ad_id, ad_name, campaign_name, adset_name, source, updated_at) VALUES ('ad_campaign_mappings.ad_id', 'ad_campaign_mappings.ad_name', 'ad_campaign_mappings.campaign_name', 'ad_campaign_mappings.adset_name', 'ad_campaign_mappings.source', 1790000270);
INSERT INTO ctwa_discovery_logs (id, chat_masked, is_first_contact, ad_id, title, body, media_type, source_url, source_type, has_thumbnail, thumbnail_bytes, ctwa_clid, ref_param, utm_source, utm_campaign, conversion_source, has_signals, has_payload, greeting_message, created_at) VALUES (1, 'ctwa_discovery_logs.chat_masked', 1, 'ctwa_discovery_logs.ad_id', 'ctwa_discovery_logs.title', 'ctwa_discovery_logs.body', 'ctwa_discovery_logs.media_type', 'ctwa_discovery_logs.source_url', 'ctwa_discovery_logs.source_type', 1, 1, 'ctwa_discovery_logs.ctwa_clid', 'ctwa_discovery_logs.ref_param', 'ctwa_discovery_logs.utm_source', 'ctwa_discovery_logs.utm_campaign', 'ctwa_discovery_logs.conversion_source', 1, 1, 'ctwa_discovery_logs.greeting_message', 1790000290);
INSERT INTO text_attribution_rules (id, ad_id, ad_name, campaign_name, adset_name, pattern, match_type, case_sensitive, active, created_at) VALUES (1, 'text_attribution_rules.ad_id', 'text_attribution_rules.ad_name', 'text_attribution_rules.campaign_name', 'text_attribution_rules.adset_name', 'text_attribution_rules.pattern', 'contains', 0, 1, 1790000300);
INSERT INTO meta_conversion_logs (id, chat_id, event_name, value_cents, currency, ctwa_clid, phone_masked, status, response_json, error_message, sent_at) VALUES (1, 'fixture@g.us', 'meta_conversion_logs.event_name', 1, 'meta_conversion_logs.currency', 'meta_conversion_logs.ctwa_clid', 'meta_conversion_logs.phone_masked', 'meta_conversion_logs.status', 'meta_conversion_logs.response_json', 'meta_conversion_logs.error_message', 1790000311);
