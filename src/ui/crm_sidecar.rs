//! Client sidecar panel (Mini-CRM): encrypted internal notes, pipeline stage selector,
//! deal value (R$), tags, and follow-up reminders attached to the active chat.

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2, pos2, vec2,
};
use jiff::civil::Date;

use crate::app::App;
use crate::model::{
    Action, Chat, Content, CrmDeal, CrmFollowup, CrmProject, CrmTask, Dialog, SidecarView,
};
use crate::theme::{self, Icon, Palette};

pub const MIN_WIDTH: f32 = 240.0;
pub const MAX_WIDTH: f32 = 560.0;

/// Returns a palette tuned to the Pitch-Black and Neon Green CRM design system.
pub fn crm_palette(base: &Palette) -> Palette {
    let mut p = *base;
    p.panel = Color32::from_rgb(0x0C, 0x12, 0x16);
    p.surface = Color32::from_rgb(0x13, 0x1B, 0x21);
    p.surface_hover = Color32::from_rgb(0x1A, 0x25, 0x2E);
    p.outline = Color32::from_rgb(0x20, 0x2C, 0x36);
    p.accent = Color32::from_rgb(0x00, 0xE6, 0x99);
    p.secondary = Color32::from_rgb(0xA1, 0xB0, 0xBA);
    p.text = Color32::from_rgb(0xF3, 0xF6, 0xF8);
    p.dim = Color32::from_rgb(0x6F, 0x80, 0x8C);
    p
}

#[derive(Clone)]
struct QuickWorkDraft {
    open: bool,
    cal_open: bool,
    kind: String,
    title: String,
    project_id: Option<String>,
    assignee: String,
    date: Date,
    hour: u8,
    minute: u8,
    duration_minutes: u16,
    link_chat: bool,
}

impl Default for QuickWorkDraft {
    fn default() -> Self {
        Self {
            open: false,
            cal_open: false,
            kind: "task".into(),
            title: String::new(),
            project_id: None,
            assignee: String::new(),
            date: crate::util::today()
                .tomorrow()
                .unwrap_or_else(|_| crate::util::today()),
            hour: 9,
            minute: 0,
            duration_minutes: 30,
            link_chat: false,
        }
    }
}

/// Docks the CRM sidecar panel at the right edge of the chat.
/// Allows the user to freely resize its width, adapts to any window size,
/// persists the chosen width in settings, and never clips content.
pub fn show(app: &mut App, ui: &mut egui::Ui, chat: &Chat) {
    let palette = crm_palette(&app.palette);
    let avail = ui.available_width();
    let min = MIN_WIDTH.min(avail * 0.45);
    let max = (avail - 100.0).max(min).min(MAX_WIDTH);
    let wanted = app.settings.crm_sidecar_width.clamp(min, max);
    let id = egui::Id::unique("crm_sidecar_panel");

    let response = egui::Panel::right(id)
        .exact_size(wanted)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(palette.panel).inner_margin(Margin::ZERO))
        .show(ui, |ui| {
            render_content(app, ui, chat);
        });

    let rect = response.response.rect;

    // Draggable Splitter Handle along the left edge
    let splitter_w = 10.0;
    let splitter_rect = Rect::from_min_max(
        pos2(rect.left() - splitter_w * 0.5, rect.top()),
        pos2(rect.left() + splitter_w * 0.5, rect.bottom()),
    );
    let splitter_id = id.with("splitter_handle");
    let splitter_resp = ui.interact(splitter_rect, splitter_id, egui::Sense::click_and_drag());

    if splitter_resp.hovered() || splitter_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }

    if splitter_resp.dragged() {
        let delta = splitter_resp.drag_delta().x;
        let new_w = (app.settings.crm_sidecar_width - delta).clamp(min, max);
        if (new_w - app.settings.crm_sidecar_width).abs() > 0.2 {
            app.settings.crm_sidecar_width = new_w;
            app.actions.push(Action::SettingsChanged);
            ui.ctx().request_repaint();
        }
    } else if splitter_resp.double_clicked() {
        app.settings.crm_sidecar_width = 340.0;
        app.actions.push(Action::SettingsChanged);
        ui.ctx().request_repaint();
    }

    let is_active = splitter_resp.hovered() || splitter_resp.dragged();
    splitter_resp.on_hover_text("Arraste para ajustar largura (duplo clique para restaurar 340px)");

    // Visual Splitter Hairline & Handle
    let line_color = if is_active {
        palette.accent
    } else {
        palette.outline
    };
    ui.painter().rect_filled(
        Rect::from_min_max(
            pos2(rect.left() - 0.5, rect.top()),
            pos2(rect.left() + 0.5, rect.bottom()),
        ),
        0.0,
        line_color,
    );

    // Visible centered grip pill
    let pill_h = 42.0;
    let pill_w = if is_active { 5.0 } else { 3.5 };
    let pill_center_y = rect.center().y;
    let pill_rect = Rect::from_center_size(pos2(rect.left(), pill_center_y), vec2(pill_w, pill_h));
    let pill_color = if is_active {
        palette.accent
    } else {
        palette.dim.gamma_multiply(0.8)
    };
    ui.painter()
        .rect_filled(pill_rect, CornerRadius::same(2), pill_color);
}

/// Shows the CRM sidecar as a floating overlay panel on small windows,
/// avoiding squashing the chat conversation.
pub fn show_overlay(app: &mut App, ctx: &egui::Context, chat: &Chat) {
    let palette = crm_palette(&app.palette);
    let screen = ctx.content_rect();
    let panel_w = (screen.width() * 0.82)
        .clamp(280.0, 380.0)
        .min(screen.width() - 20.0);
    let height = screen.height();
    let id = egui::Id::unique("crm_sidecar_overlay");

    // Click outside scrim dismisses overlay
    let scrim_id = id.with("scrim");
    let response = egui::Area::new(scrim_id)
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(90));
            resp
        });
    if response.inner.clicked() {
        app.actions.push(Action::ToggleCrmSidecar);
        ctx.request_repaint();
    }

    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(screen.right() - panel_w, screen.top()))
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.panel)
                .stroke(Stroke::new(1.0, palette.outline))
                .shadow(palette.float_shadow())
                .inner_margin(Margin::ZERO)
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    ui.set_height(height);
                    render_content(app, ui, chat);
                });
        });
}

fn url_encode(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric()
            || byte == b'-'
            || byte == b'_'
            || byte == b'.'
            || byte == b'~'
        {
            encoded.push(byte as char);
        } else if byte == b' ' {
            encoded.push('+');
        } else {
            encoded.push_str(&format!("%{:02X}", byte));
        }
    }
    encoded
}

fn render_content(app: &mut App, ui: &mut egui::Ui, chat: &Chat) {
    let palette = crm_palette(&app.palette);
    let existing_deal = app.crm_deals.get(&chat.id).cloned();

    Frame::new()
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            render_top_bar(app, ui, &palette, chat);

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            match app.sidecar_view {
                SidecarView::ContactInfo => {
                    render_contact_info_view(app, ui, &palette, chat);
                }
                SidecarView::Crm => {
                    render_crm_view(app, ui, &palette, chat, existing_deal.as_ref());
                }
            }
        });
}

fn render_top_bar(app: &mut App, ui: &mut egui::Ui, palette: &Palette, _chat: &Chat) {
    ui.horizontal(|ui| {
        let is_info = app.sidecar_view == SidecarView::ContactInfo;
        let is_crm = app.sidecar_view == SidecarView::Crm;

        let info_btn = ui.selectable_label(
            is_info,
            egui::RichText::new("👤 Detalhes").font(theme::semibold(13.0)),
        );
        if info_btn.clicked() {
            app.sidecar_view = SidecarView::ContactInfo;
        }

        let crm_btn = ui.selectable_label(
            is_crm,
            egui::RichText::new("💼 CRM").font(theme::semibold(13.0)),
        );
        if crm_btn.clicked() {
            app.sidecar_view = SidecarView::Crm;
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                15.0,
                palette.dim,
                palette.text,
                "Fechar lateral",
            )
            .clicked()
            {
                app.actions.push(Action::ToggleCrmSidecar);
            }

            if is_crm {
                if theme::icon_button(
                    ui,
                    Icon::ListChecks,
                    16.0,
                    palette.secondary,
                    palette.accent,
                    "Abrir no Funil Kanban",
                )
                .clicked()
                {
                    app.actions.push(Action::OpenCrmView("funnel".into()));
                }
            }
        });
    });
}

fn render_contact_info_view(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    let title = app.chat_title(chat);
    let is_group = chat.is_group();

    if !is_group && !app.business_profiles.contains_key(&chat.id) && app.is_connected() {
        app.actions
            .push(Action::FetchBusinessProfile(chat.id.clone()));
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            // 1. Identity Header
            render_identity_card(app, ui, palette, chat, &title);

            // 2. Quick Actions
            render_quick_actions(app, ui, palette, chat);

            // 3. WhatsApp Business Profile (for contacts)
            if !is_group {
                render_business_profile_card(app, ui, palette, chat);
            }

            // 4. Group Details (for groups)
            if is_group {
                render_group_details_card(app, ui, palette, chat);
            }

            // 5. Shared Media, Documents & Links
            render_shared_media_card(app, ui, palette, chat);

            ui.add_space(24.0);
        });
}

fn render_identity_card(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    title: &str,
) {
    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let photo_size = 72.0;
                let picture = app.avatar_full(&chat.id).or_else(|| app.avatar(&chat.id));
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(photo_size), Sense::click());
                super::widgets::paint_avatar(
                    ui,
                    palette,
                    rect,
                    title,
                    &chat.id,
                    picture.as_deref(),
                );
                if resp.clicked() {
                    if let Some(path) = picture {
                        app.actions.push(Action::PreviewImage {
                            path,
                            chat: chat.id.clone(),
                            message: String::new(),
                            card: None,
                        });
                    }
                }
                if resp.hovered() {
                    resp.on_hover_text("Clique para visualizar foto");
                }

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(title)
                        .font(theme::bold(15.5))
                        .color(palette.text),
                );

                if let Some(phone) = chat.phone() {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("+{}", phone))
                                .font(theme::regular(13.0))
                                .color(palette.secondary),
                        );
                        let copy_btn = theme::icon_button(
                            ui,
                            Icon::Copy,
                            13.0,
                            palette.dim,
                            palette.accent,
                            "Copiar número",
                        );
                        if copy_btn.clicked() {
                            app.actions.push(Action::CopyText(format!("+{phone}")));
                            app.toast("Número copiado!");
                        }
                    });
                }

                if chat.is_group() {
                    ui.add_space(2.0);
                    let count = chat.participants.len();
                    ui.label(
                        egui::RichText::new(format!("Grupo • {} participantes", count))
                            .font(theme::medium(12.0))
                            .color(palette.dim),
                    );
                } else if let Some(presence) = app.presence.get(&chat.id) {
                    ui.add_space(2.0);
                    let status_str = if presence.online {
                        "● online".to_string()
                    } else if let Some(seen) = presence.last_seen {
                        crate::util::last_seen(app.locale, seen)
                    } else {
                        String::new()
                    };
                    if !status_str.is_empty() {
                        let color = if presence.online {
                            palette.accent
                        } else {
                            palette.dim
                        };
                        ui.label(
                            egui::RichText::new(status_str)
                                .font(theme::regular(12.0))
                                .color(color),
                        );
                    }
                }
            });
        });
}

fn render_quick_actions(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let btn_w = (ui.available_width() - 18.0) / 4.0;

        // 1. Search in conversation
        if ui
            .add_sized(
                [btn_w, 28.0],
                egui::Button::new(
                    egui::RichText::new("🔍 Buscar")
                        .font(theme::medium(11.0))
                        .color(palette.text),
                )
                .fill(palette.surface),
            )
            .clicked()
        {
            app.actions.push(Action::OpenChatSearch);
        }

        // 2. Mute
        let is_muted = chat.muted(crate::util::now());
        let mute_txt = if is_muted {
            "🔔 Ativar"
        } else {
            "🔕 Silenciar"
        };
        if ui
            .add_sized(
                [btn_w, 28.0],
                egui::Button::new(
                    egui::RichText::new(mute_txt)
                        .font(theme::medium(11.0))
                        .color(palette.text),
                )
                .fill(palette.surface),
            )
            .clicked()
        {
            if is_muted {
                app.actions.push(Action::SetMuted(chat.id.clone(), None));
            } else {
                app.actions.push(Action::SetMuted(chat.id.clone(), Some(0)));
            }
        }

        // 3. Clear chat
        if ui
            .add_sized(
                [btn_w, 28.0],
                egui::Button::new(
                    egui::RichText::new("🧹 Limpar")
                        .font(theme::medium(11.0))
                        .color(palette.text),
                )
                .fill(palette.surface),
            )
            .clicked()
        {
            app.actions
                .push(Action::ShowDialog(Dialog::ConfirmClearChat(
                    chat.id.clone(),
                )));
        }

        // 4. CRM switch
        if ui
            .add_sized(
                [btn_w, 28.0],
                egui::Button::new(
                    egui::RichText::new("💼 CRM")
                        .font(theme::medium(11.0))
                        .color(palette.accent),
                )
                .fill(palette.surface),
            )
            .clicked()
        {
            app.sidecar_view = SidecarView::Crm;
        }
    });
}

fn render_business_profile_card(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    let biz_opt = app
        .business_profiles
        .get(&chat.id)
        .and_then(|o| o.as_ref())
        .cloned();
    let Some(biz) = biz_opt else {
        return;
    };

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                // Badge
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Contact, 15.0, palette.accent);
                    ui.label(
                        egui::RichText::new("CONTA COMERCIAL")
                            .font(theme::bold(12.0))
                            .color(palette.accent),
                    );
                });

                // Categories
                if !biz.categories.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(biz.categories.join(" • "))
                            .font(theme::medium(12.0))
                            .color(palette.secondary),
                    );
                }

                // Description
                if !biz.description.trim().is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(&biz.description)
                            .font(theme::regular(12.0))
                            .color(palette.text),
                    );
                }

                // Catalog Button
                if let Some(phone) = chat.phone() {
                    ui.add_space(8.0);
                    let cat_url = format!("https://wa.me/c/{phone}");
                    if ui
                        .add_sized(
                            [ui.available_width(), 30.0],
                            egui::Button::new(
                                egui::RichText::new("🛍️ Abrir Catálogo no WhatsApp")
                                    .font(theme::semibold(12.0))
                                    .color(palette.panel),
                            )
                            .fill(palette.accent),
                        )
                        .clicked()
                    {
                        app.actions.push(Action::OpenUrl(cat_url));
                    }
                }

                // Websites
                if !biz.websites.is_empty() {
                    ui.add_space(6.0);
                    for url in &biz.websites {
                        ui.horizontal(|ui| {
                            theme::icon(ui, Icon::ExternalLink, 13.0, palette.secondary);
                            if ui
                                .link(
                                    egui::RichText::new(url)
                                        .font(theme::medium(11.5))
                                        .color(palette.accent),
                                )
                                .clicked()
                            {
                                app.actions.push(Action::OpenUrl(url.clone()));
                            }
                        });
                    }
                }

                // Location / Address
                if let Some(ref addr) = biz.address {
                    if !addr.trim().is_empty() {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            theme::icon(ui, Icon::MapPin, 14.0, palette.secondary);
                            ui.label(
                                egui::RichText::new(addr)
                                    .font(theme::regular(11.5))
                                    .color(palette.text),
                            );
                        });
                        let encoded = url_encode(addr);
                        let map_url =
                            format!("https://www.google.com/maps/search/?api=1&query={encoded}");
                        if ui
                            .button(
                                egui::RichText::new("🗺️ Abrir no Google Maps")
                                    .font(theme::medium(11.0))
                                    .color(palette.accent),
                            )
                            .clicked()
                        {
                            app.actions.push(Action::OpenUrl(map_url));
                        }
                    }
                }

                // Email
                if let Some(ref email) = biz.email {
                    if !email.trim().is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("✉ {}", email))
                                    .font(theme::medium(11.5))
                                    .color(palette.text),
                            );
                            let copy_email = theme::icon_button(
                                ui,
                                Icon::Copy,
                                12.0,
                                palette.dim,
                                palette.accent,
                                "Copiar e-mail",
                            );
                            if copy_email.clicked() {
                                app.actions.push(Action::CopyText(email.clone()));
                                app.toast("E-mail copiado!");
                            }
                        });
                    }
                }

                // Business Hours
                if let Some(ref hours) = biz.hours_description {
                    if !hours.trim().is_empty() {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            theme::icon(ui, Icon::Clock, 13.0, palette.secondary);
                            ui.label(
                                egui::RichText::new("Horário de Funcionamento:")
                                    .font(theme::semibold(11.5))
                                    .color(palette.text),
                            );
                        });
                        ui.label(
                            egui::RichText::new(hours)
                                .font(theme::regular(11.0))
                                .color(palette.secondary),
                        );
                    }
                }
            });
        });
}

fn render_group_details_card(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                // Section: Description
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::FileText, 14.0, palette.accent);
                    ui.label(
                        egui::RichText::new("Descrição do Grupo")
                            .font(theme::bold(12.5))
                            .color(palette.text),
                    );
                    if chat.can_edit_info() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let pencil = theme::icon_button(
                                ui,
                                Icon::Pencil,
                                13.0,
                                palette.dim,
                                palette.accent,
                                "Editar descrição",
                            );
                            if pencil.clicked() {
                                app.actions.push(Action::OpenInfo(chat.id.clone()));
                            }
                        });
                    }
                });

                ui.add_space(4.0);
                let desc = chat
                    .group_description
                    .as_deref()
                    .unwrap_or("Nenhuma descrição definida.");
                ui.label(egui::RichText::new(desc).font(theme::regular(12.0)).color(
                    if chat.group_description.is_some() {
                        palette.text
                    } else {
                        palette.dim
                    },
                ));

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // Section: Invite Link
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Contact, 14.0, palette.accent);
                    ui.label(
                        egui::RichText::new("Link de Convite")
                            .font(theme::bold(12.5))
                            .color(palette.text),
                    );
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let copy_link = ui.button(
                        egui::RichText::new("📋 Ver Link do Grupo")
                            .font(theme::medium(11.5))
                            .color(palette.text),
                    );
                    if copy_link.clicked() {
                        app.actions.push(Action::OpenInfo(chat.id.clone()));
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // Section: Members List
                let members = app.participant_list(chat);
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Users, 14.0, palette.accent);
                    ui.label(
                        egui::RichText::new(format!("Participantes ({})", members.len()))
                            .font(theme::bold(12.5))
                            .color(palette.text),
                    );
                });

                ui.add_space(6.0);
                let row_h = 32.0;
                let visible_rows = members.len().min(8);
                egui::ScrollArea::vertical()
                    .id_salt("group_sidecar_members")
                    .max_height(row_h * (visible_rows as f32).max(3.0))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (member_id, name) in &members {
                            let is_admin =
                                chat.admin && member_id == app.me.as_deref().unwrap_or_default();
                            ui.horizontal(|ui| {
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                                let picture = app.avatar(member_id);
                                super::widgets::paint_avatar(
                                    ui,
                                    palette,
                                    rect,
                                    name,
                                    member_id,
                                    picture.as_deref(),
                                );
                                if resp.clicked() {
                                    app.actions.push(Action::OpenChat(member_id.clone()));
                                }
                                let member_btn = ui.link(
                                    egui::RichText::new(name)
                                        .font(theme::medium(12.0))
                                        .color(palette.text),
                                );
                                if member_btn.clicked() {
                                    app.actions.push(Action::OpenChat(member_id.clone()));
                                }
                                if is_admin {
                                    ui.label(
                                        egui::RichText::new("Admin")
                                            .font(theme::bold(10.5))
                                            .color(palette.accent),
                                    );
                                }
                            });
                        }
                    });

                // Leave group button
                if chat.can_leave(&app.our_ids()) {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new(
                                egui::RichText::new("🚪 Sair do grupo")
                                    .font(theme::medium(12.0))
                                    .color(palette.danger),
                            )
                            .fill(palette.surface),
                        )
                        .clicked()
                    {
                        app.actions
                            .push(Action::ShowDialog(Dialog::ConfirmLeaveGroup(
                                chat.id.clone(),
                            )));
                    }
                }
            });
        });
}

fn render_shared_media_card(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    let mut media_list: Vec<(String, bool, Option<std::path::PathBuf>)> = Vec::new();
    let mut docs_list: Vec<(String, String, u64, Option<std::path::PathBuf>)> = Vec::new();
    let mut links_list: Vec<(String, String, Option<String>)> = Vec::new();

    if let Some(conv) = app.conversations.get(&chat.id) {
        for msg in &conv.messages {
            match &msg.content {
                Content::Image { media, .. } => {
                    media_list.push((msg.id.clone(), false, media.path.clone()));
                }
                Content::Video { media, .. } => {
                    media_list.push((msg.id.clone(), true, media.path.clone()));
                }
                Content::Document {
                    media, file_name, ..
                } => {
                    docs_list.push((
                        msg.id.clone(),
                        file_name.clone(),
                        media.size,
                        media.path.clone(),
                    ));
                }
                Content::Text { .. } => {
                    for (url, title) in msg.content.web_links() {
                        links_list.push((msg.id.clone(), url, title));
                    }
                }
                _ => {}
            }
        }
    }

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Download, 14.0, palette.accent);
                    ui.label(
                        egui::RichText::new("Mídias, Documentos e Links")
                            .font(theme::bold(12.5))
                            .color(palette.text),
                    );
                });

                ui.add_space(6.0);

                let media_tab_id = ui.scope_id().with("shared_media_tab");
                let current_tab: usize = ui.ctx().data(|d| d.get_temp(media_tab_id)).unwrap_or(0);

                let mut next_tab = current_tab;
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            current_tab == 0,
                            format!("🖼️ Mídias ({})", media_list.len()),
                        )
                        .clicked()
                    {
                        next_tab = 0;
                    }
                    if ui
                        .selectable_label(
                            current_tab == 1,
                            format!("📄 Docs ({})", docs_list.len()),
                        )
                        .clicked()
                    {
                        next_tab = 1;
                    }
                    if ui
                        .selectable_label(
                            current_tab == 2,
                            format!("🔗 Links ({})", links_list.len()),
                        )
                        .clicked()
                    {
                        next_tab = 2;
                    }
                });
                if next_tab != current_tab {
                    ui.ctx().data_mut(|d| d.insert_temp(media_tab_id, next_tab));
                }

                ui.add_space(8.0);

                match next_tab {
                    0 => {
                        if media_list.is_empty() {
                            ui.label(
                                egui::RichText::new("Nenhuma mídia compartilhada nesta conversa.")
                                    .font(theme::regular(11.5))
                                    .color(palette.dim),
                            );
                        } else {
                            let cell_w = 64.0;
                            let spacing = 6.0;
                            let avail = ui.available_width();
                            let cols =
                                ((avail + spacing) / (cell_w + spacing)).floor().max(1.0) as usize;

                            egui::Grid::new("shared_media_grid")
                                .spacing([spacing, spacing])
                                .show(ui, |ui| {
                                    for (i, (msg_id, is_video, path_opt)) in
                                        media_list.iter().enumerate()
                                    {
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::splat(cell_w),
                                            Sense::click(),
                                        );
                                        let is_video = *is_video;

                                        if let Some(path) = path_opt {
                                            let uri = format!("file://{}", path.to_string_lossy());
                                            egui::Image::new(&uri)
                                                .fit_to_exact_size(Vec2::splat(cell_w))
                                                .corner_radius(CornerRadius::same(4))
                                                .paint_at(ui, rect);
                                        } else {
                                            ui.painter().rect_filled(
                                                rect,
                                                CornerRadius::same(4),
                                                palette.panel,
                                            );
                                            theme::paint_icon(
                                                ui,
                                                if is_video { Icon::Video } else { Icon::Image },
                                                rect,
                                                20.0,
                                                palette.dim,
                                            );
                                        }

                                        if is_video {
                                            theme::paint_icon(
                                                ui,
                                                Icon::Video,
                                                rect,
                                                18.0,
                                                Color32::WHITE,
                                            );
                                        }

                                        if resp.clicked() {
                                            if let Some(path) = path_opt {
                                                if is_video {
                                                    app.actions.push(Action::ExpandVideo {
                                                        message: msg_id.clone(),
                                                        path: path.clone(),
                                                    });
                                                } else {
                                                    app.actions.push(Action::PreviewImage {
                                                        path: path.clone(),
                                                        chat: chat.id.clone(),
                                                        message: msg_id.clone(),
                                                        card: None,
                                                    });
                                                }
                                            } else {
                                                app.actions.push(Action::OpenMessage {
                                                    chat: chat.id.clone(),
                                                    message: msg_id.clone(),
                                                });
                                            }
                                        }

                                        if (i + 1) % cols == 0 {
                                            ui.end_row();
                                        }
                                    }
                                });
                        }
                    }
                    1 => {
                        if docs_list.is_empty() {
                            ui.label(
                                egui::RichText::new(
                                    "Nenhum documento compartilhado nesta conversa.",
                                )
                                .font(theme::regular(11.5))
                                .color(palette.dim),
                            );
                        } else {
                            for (msg_id, file_name, file_size, path_opt) in &docs_list {
                                ui.horizontal(|ui| {
                                    theme::icon(ui, Icon::FileText, 16.0, palette.accent);
                                    ui.vertical(|ui| {
                                        let name_btn = ui.link(
                                            egui::RichText::new(file_name)
                                                .font(theme::medium(12.0))
                                                .color(palette.text),
                                        );
                                        if name_btn.clicked() {
                                            if let Some(path) = path_opt {
                                                app.actions.push(Action::OpenFile(path.clone()));
                                            } else {
                                                app.actions.push(Action::OpenMessage {
                                                    chat: chat.id.clone(),
                                                    message: msg_id.clone(),
                                                });
                                            }
                                        }
                                        let size_str = crate::util::bytes(*file_size);
                                        ui.label(
                                            egui::RichText::new(size_str)
                                                .font(theme::regular(11.0))
                                                .color(palette.dim),
                                        );
                                    });
                                });
                                ui.add_space(4.0);
                            }
                        }
                    }
                    _ => {
                        if links_list.is_empty() {
                            ui.label(
                                egui::RichText::new("Nenhum link compartilhado nesta conversa.")
                                    .font(theme::regular(11.5))
                                    .color(palette.dim),
                            );
                        } else {
                            for (_msg_id, url, title_opt) in &links_list {
                                ui.horizontal(|ui| {
                                    theme::icon(ui, Icon::ExternalLink, 14.0, palette.accent);
                                    ui.vertical(|ui| {
                                        let label = title_opt.as_deref().unwrap_or(url.as_str());
                                        if ui
                                            .link(
                                                egui::RichText::new(label)
                                                    .font(theme::medium(11.5))
                                                    .color(palette.accent),
                                            )
                                            .clicked()
                                        {
                                            app.actions.push(Action::OpenUrl(url.clone()));
                                        }
                                        if title_opt.is_some() {
                                            ui.label(
                                                egui::RichText::new(url)
                                                    .font(theme::regular(10.5))
                                                    .color(palette.dim),
                                            );
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                            }
                        }
                    }
                }
            });
        });
}

fn render_crm_view(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat: &Chat,
    existing_deal: Option<&CrmDeal>,
) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            // Summary Header
            render_header(app, ui, palette, chat);

            // Origem do Lead (Click to WhatsApp / Anúncio Meta)
            render_lead_origin(app, ui, palette, &chat.id);

            // 1. Etapa do Funil (Pipeline Stage)
            render_stage_selector(app, ui, palette, &chat.id, existing_deal);

            // 2. Valor do Negócio (R$)
            render_deal_value(app, ui, palette, &chat.id, existing_deal);

            // 3. Etiquetas / Tags
            render_tags(app, ui, palette, &chat.id, existing_deal);

            // 4. Notas Internas (Criptografadas)
            render_internal_notes(app, ui, palette, &chat.id, existing_deal);

            // 5. Operational project, tasks, calls and timeline.
            render_operations(app, ui, palette, &chat.id, existing_deal);

            // 6. Lembretes de Follow-up (100% independentes de CrmDeal)
            render_followups(app, ui, palette, &chat.id);

            ui.add_space(20.0);
        });
}

fn render_lead_origin(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat_id: &str) {
    let origin = app.contact_origins.get(chat_id).cloned();
    let is_identified = origin.as_ref().is_some_and(|o| o.is_identified());

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                // Header row
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Tag, 14.0, palette.accent);
                    theme::text(ui, "Origem do Lead", theme::bold(13.0), palette.text);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_identified {
                            Frame::new()
                                .fill(palette.accent.gamma_multiply(0.15))
                                .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.4)))
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    theme::text(ui, "Meta Ads / CTWA", theme::medium(10.5), palette.accent);
                                });
                        } else {
                            Frame::new()
                                .fill(palette.surface_hover)
                                .stroke(Stroke::new(1.0, palette.outline))
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    theme::text(ui, "Não identificado", theme::medium(10.5), palette.dim);
                                });
                        }
                    });
                });

                ui.add_space(6.0);

                if let Some(origin) = origin.filter(|o| o.is_identified()) {
                    // Identified ad lead
                    ui.horizontal(|ui| {
                        // Thumbnail or Icon tile
                        let thumb_bytes = origin.thumbnail.as_deref().unwrap_or(&[]);
                        let (rect, _) = ui.allocate_exact_size(vec2(52.0, 52.0), egui::Sense::hover());
                        let mut painted_thumb = false;

                        if !thumb_bytes.is_empty() {
                            if let Ok(dyn_img) = image::load_from_memory(thumb_bytes) {
                                let rgba = dyn_img.to_rgba8();
                                let size = [rgba.width() as usize, rgba.height() as usize];
                                let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                                let tex_id = format!("lead_origin_thumb_{}", chat_id);
                                let handle = ui.ctx().load_texture(tex_id, color_img, egui::TextureOptions::LINEAR);
                                egui::Image::from_texture((handle.id(), vec2(52.0, 52.0)))
                                    .corner_radius(6.0)
                                    .paint_at(ui, rect);
                                painted_thumb = true;
                            }
                        }

                        if !painted_thumb {
                            ui.painter().rect_filled(rect, CornerRadius::same(6), palette.surface_hover);
                            ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, palette.outline), egui::StrokeKind::Inside);
                            let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(20.0));
                            Icon::ExternalLink.image(palette.dim, 20.0).paint_at(ui, icon_rect);
                        }

                        ui.add_space(6.0);

                        // Creative info
                        ui.vertical(|ui| {
                            let label = origin.display_label();
                            theme::text(ui, label, theme::bold(12.5), palette.text)
                                .on_hover_text(label);

                            let camp = origin.display_campaign();
                            if !camp.is_empty() && camp != label {
                                ui.add_space(1.0);
                                theme::text(ui, format!("Campanha: {}", camp), theme::medium(11.0), palette.secondary)
                                    .on_hover_text(camp);
                            }

                            if !origin.adset_name.is_empty() {
                                ui.add_space(1.0);
                                theme::text(ui, format!("Conjunto: {}", origin.adset_name), theme::regular(10.5), palette.dim)
                                    .on_hover_text(&origin.adset_name);
                            }
                        });
                    });

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);

                    // Details metadata
                    ui.horizontal(|ui| {
                        theme::icon(ui, Icon::Clock, 12.0, palette.dim);
                        let first_contact_str = format_timestamp(origin.first_contact_at);
                        theme::text(ui, format!("1º contato: {}", first_contact_str), theme::regular(11.0), palette.secondary);
                    });

                    if let Some(clid) = &origin.ctwa_clid {
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            theme::icon(ui, Icon::CheckCheck, 12.0, palette.accent);
                            let clid_snippet = if clid.len() > 16 {
                                format!("{}...", &clid[..16])
                            } else {
                                clid.clone()
                            };
                            theme::text(ui, format!("ID do clique: {}", clid_snippet), theme::regular(11.0), palette.dim)
                                .on_hover_text(format!("Código de rastreamento do clique do Meta (ctwa_clid):\n{}", clid));
                        });
                    }

                    if !origin.source_url.is_empty() {
                        ui.add_space(4.0);
                        if ui.link("🔗 Abrir anúncio no navegador").clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(&origin.source_url));
                        }
                    }

                    if let Some(ad_id) = &origin.ad_id {
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            theme::text(ui, format!("ID do anúncio: {}", ad_id), theme::regular(10.5), palette.dim);
                        });
                    }
                } else {
                    // Unidentified state
                    ui.horizontal(|ui| {
                        theme::icon(ui, Icon::Info, 14.0, palette.dim);
                        theme::text(ui, "Não identificado", theme::semibold(12.5), palette.dim);
                    });
                    ui.add_space(2.0);
                    theme::text(
                        ui,
                        "Este contato iniciou a conversa organicamente ou sem parâmetros de anúncio do WhatsApp.",
                        theme::regular(11.0),
                        palette.dim,
                    );
                }

                // Meta Conversions API Status & Manual Dispatch
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                let conversion = app.meta_conversions.get(chat_id).cloned();
                if let Some(conv) = conversion {
                    if conv.status == "sent" {
                        Frame::new()
                            .fill(palette.accent.gamma_multiply(0.12))
                            .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.35)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    theme::icon(ui, Icon::Check, 13.0, palette.accent);
                                    let val_reais = conv.value_cents as f64 / 100.0;
                                    theme::text(
                                        ui,
                                        format!("Conversão Meta enviada • R$ {:.2}", val_reais),
                                        theme::medium(11.0),
                                        palette.accent,
                                    );
                                });
                            });
                    } else if conv.status == "pending_confirmation" {
                        Frame::new()
                            .fill(palette.warning.gamma_multiply(0.12))
                            .stroke(Stroke::new(1.0, palette.warning.gamma_multiply(0.40)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    theme::icon(ui, Icon::Clock, 13.0, palette.warning);
                                    theme::text(
                                        ui,
                                        "Aguardando confirmação manual para envio ao Meta",
                                        theme::medium(10.5),
                                        palette.warning,
                                    );
                                });
                                ui.add_space(4.0);
                                if ui
                                    .button(
                                        egui::RichText::new("✓ Confirmar e Enviar Conversão")
                                            .size(11.0)
                                            .strong(),
                                    )
                                    .clicked()
                                {
                                    app.actions.push(Action::ConfirmMetaConversion(chat_id.to_string()));
                                }
                            });
                    } else if conv.status == "pending_no_click" {
                        Frame::new()
                            .fill(palette.dim.gamma_multiply(0.12))
                            .stroke(Stroke::new(1.0, palette.dim.gamma_multiply(0.30)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    theme::icon(ui, Icon::CircleAlert, 13.0, palette.dim);
                                    theme::text(
                                        ui,
                                        "Pendente: sem clique rastreado (ctwa_clid ausente). A API da Meta exige anúncio com clique.",
                                        theme::regular(10.5),
                                        palette.dim,
                                    );
                                });
                            });
                    } else {
                        Frame::new()
                            .fill(palette.danger.gamma_multiply(0.12))
                            .stroke(Stroke::new(1.0, palette.danger.gamma_multiply(0.35)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    theme::icon(ui, Icon::CircleAlert, 13.0, palette.danger);
                                    theme::text(
                                        ui,
                                        format!("Falha Meta CAPI: {}", conv.error_message),
                                        theme::medium(10.5),
                                        palette.danger,
                                    );
                                });
                                ui.add_space(4.0);
                                if ui.button(egui::RichText::new("Tentar Novamente").size(10.5)).clicked() {
                                    app.actions.push(Action::SendMetaConversion {
                                        chat_id: chat_id.to_string(),
                                        force: true,
                                    });
                                }
                            });
                    }
                } else {
                    let can_send = app.settings.meta_capi_enabled;
                    let btn = ui.add_enabled(
                        can_send,
                        egui::Button::new(
                            egui::RichText::new("🚀 Enviar Conversão ao Meta (CAPI)")
                                .size(11.0)
                                .color(if can_send { palette.text } else { palette.dim }),
                        ),
                    );
                    if !can_send {
                        btn.on_hover_text("Ative o Meta CAPI nas Configurações do ZapFast para enviar conversões.");
                    } else if btn.clicked() {
                        app.actions.push(Action::SendMetaConversion {
                            chat_id: chat_id.to_string(),
                            force: true,
                        });
                    }
                }
            });
        });
}

fn render_operations(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat_id: &str,
    deal: Option<&CrmDeal>,
) {
    let projects: Vec<_> = app
        .crm_projects
        .iter()
        .filter(|project| project.chat_ids.iter().any(|id| id == chat_id))
        .cloned()
        .collect();
    let project_ids: Vec<_> = projects.iter().map(|project| project.id.as_str()).collect();
    let tasks: Vec<_> = app
        .crm_tasks
        .iter()
        .filter(|task| {
            task.chat_id.as_deref() == Some(chat_id)
                || task
                    .project_id
                    .as_deref()
                    .is_some_and(|id| project_ids.contains(&id))
        })
        .cloned()
        .collect();

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                theme::icon(ui, Icon::ListChecks, 14.0, palette.accent);
                theme::text(
                    ui,
                    "Operações do cliente",
                    theme::semibold(12.5),
                    palette.text,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("Abrir CRM").clicked() {
                        app.actions.push(Action::OpenCrmView("overview".into()));
                    }
                });
            });
            if projects.is_empty() {
                theme::text(
                    ui,
                    "Nenhum projeto vinculado.",
                    theme::regular(11.0),
                    palette.dim,
                );
            }
            for project in &projects {
                ui.label(egui::RichText::new(&project.name).strong());
                ui.label(
                    egui::RichText::new(format!(
                        "{}{}",
                        project_status_label(&project.status),
                        if project.assignee.is_empty() {
                            String::new()
                        } else {
                            format!(" • {}", project.assignee)
                        }
                    ))
                    .small()
                    .color(palette.dim),
                );
            }
            let open_tasks = tasks
                .iter()
                .filter(|task| task.status != "done" && task.kind == "task")
                .count();
            let upcoming_calls = tasks
                .iter()
                .filter(|task| {
                    task.status != "done" && matches!(task.kind.as_str(), "call" | "conversation")
                })
                .count();
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{open_tasks} tarefa(s) aberta(s)"));
                ui.label(format!("{upcoming_calls} call(s) próxima(s)"));
            });

            let draft_id = egui::Id::unique(("crm-sidecar-quick-work", app.id.as_str(), chat_id));
            let mut draft = ui.data_mut(|data| {
                data.get_temp::<QuickWorkDraft>(draft_id)
                    .unwrap_or_default()
            });
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("+ Projeto").clicked() {
                    draft.open = true;
                    draft.kind = "project".into();
                    draft.project_id = None;
                    draft.title.clear();
                }
                if ui.small_button("+ Tarefa").clicked() {
                    draft.open = true;
                    draft.kind = "task".into();
                    draft.project_id = projects.first().map(|project| project.id.clone());
                    draft.assignee = projects
                        .first()
                        .map_or_else(String::new, |project| project.assignee.clone());
                }
                if ui.small_button("+ Call").clicked() {
                    draft.open = true;
                    draft.kind = "call".into();
                    draft.project_id = projects.first().map(|project| project.id.clone());
                    draft.assignee = projects
                        .first()
                        .map_or_else(String::new, |project| project.assignee.clone());
                }
            });
            if draft.open {
                ui.separator();
                ui.label(match draft.kind.as_str() {
                    "call" => "Nova call / reunião",
                    "project" => "Novo projeto",
                    _ => "Nova tarefa",
                });
                ui.add(egui::TextEdit::singleline(&mut draft.title).hint_text(
                    match draft.kind.as_str() {
                        "call" => "Assunto da call",
                        "project" => "Nome do projeto",
                        _ => "Título da tarefa",
                    },
                ));
                if draft.kind != "project" {
                    egui::ComboBox::from_id_salt(("crm-sidecar-project", chat_id))
                        .selected_text(
                            draft
                                .project_id
                                .as_ref()
                                .and_then(|id| projects.iter().find(|project| &project.id == id))
                                .map_or("Sem projeto", |project| project.name.as_str()),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut draft.project_id, None, "Sem projeto");
                            for project in &projects {
                                ui.selectable_value(
                                    &mut draft.project_id,
                                    Some(project.id.clone()),
                                    &project.name,
                                );
                            }
                        });
                }
                ui.add(egui::TextEdit::singleline(&mut draft.assignee).hint_text("Responsável"));
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "📅 {:02}/{:02}/{} às {:02}:{:02}",
                            draft.date.day(),
                            draft.date.month(),
                            draft.date.year(),
                            draft.hour,
                            draft.minute,
                        ))
                        .font(theme::medium(12.0))
                        .color(palette.text),
                    );
                    if ui
                        .small_button(if draft.cal_open {
                            "Fechar calendário"
                        } else {
                            "Escolher data..."
                        })
                        .clicked()
                    {
                        draft.cal_open = !draft.cal_open;
                    }
                });
                if draft.cal_open {
                    super::dialogs::date_time_picker(
                        ui,
                        app.locale,
                        palette,
                        "crm-sidecar-quick-work-date",
                        &mut draft.date,
                        &mut draft.hour,
                        &mut draft.minute,
                    );
                }
                if draft.kind == "call" {
                    egui::ComboBox::from_id_salt(("crm-sidecar-call-duration", chat_id))
                        .selected_text(format!("{} min", draft.duration_minutes))
                        .show_ui(ui, |ui| {
                            for minutes in [15, 30, 45, 60, 90, 120] {
                                ui.selectable_value(
                                    &mut draft.duration_minutes,
                                    minutes,
                                    format!("{minutes} min"),
                                );
                            }
                        });
                }
                ui.checkbox(&mut draft.link_chat, "Vincular a esta conversa");
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!draft.title.trim().is_empty(), egui::Button::new("Salvar"))
                        .clicked()
                    {
                        let now = crate::util::now();
                        let nonce = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_nanos();
                        if draft.kind == "project" {
                            app.actions.push(Action::SaveCrmProject(CrmProject {
                                id: format!("project-{nonce}"),
                                name: draft.title.trim().into(),
                                description: String::new(),
                                kind: "client".into(),
                                status: "active".into(),
                                color: "#00a884".into(),
                                icon: "briefcase".into(),
                                start_at: Some(now),
                                due_at: None,
                                created_at: now,
                                updated_at: now,
                                assignee: draft.assignee.trim().into(),
                                client_name: String::new(),
                                client_phone: String::new(),
                                client_email: String::new(),
                                chat_ids: if draft.link_chat {
                                    vec![chat_id.to_owned()]
                                } else {
                                    Vec::new()
                                },
                            }));
                        } else {
                            app.actions.push(Action::SaveCrmTask(CrmTask {
                                id: format!("{}-{nonce}", draft.kind),
                                chat_id: if draft.link_chat {
                                    Some(chat_id.to_owned())
                                } else {
                                    None
                                },
                                project_id: draft.project_id.clone(),
                                title: draft.title.trim().into(),
                                description: String::new(),
                                status: "todo".into(),
                                priority: "normal".into(),
                                kind: draft.kind.clone(),
                                duration_minutes: (draft.kind == "call")
                                    .then_some(draft.duration_minutes),
                                assignee: draft.assignee.trim().into(),
                                call_result: String::new(),
                                next_step: String::new(),
                                revenue_cents: 0,
                                due_at: crate::util::to_unix_seconds(
                                    draft.date,
                                    draft.hour,
                                    draft.minute,
                                ),
                                completed_at: None,
                                created_at: now,
                                updated_at: now,
                            }));
                        }
                        draft = QuickWorkDraft::default();
                    }
                    if ui.small_button("Cancelar").clicked() {
                        draft = QuickWorkDraft::default();
                    }
                });
            }
            ui.data_mut(|data| data.insert_temp(draft_id, draft));

            ui.collapsing("Linha do tempo", |ui| {
                let mut events: Vec<(i64, String, String)> = Vec::new();
                if let Some(conversation) = app.conversations.get(chat_id) {
                    for message in conversation.messages.iter().rev().take(20) {
                        events.push((
                            message.timestamp,
                            if message.from_me {
                                "Mensagem enviada"
                            } else {
                                "Mensagem recebida"
                            }
                            .into(),
                            message.summary(),
                        ));
                    }
                }
                for task in &tasks {
                    let is_closed_call = (task.status == "closed" || task.revenue_cents > 0)
                        && matches!(task.kind.as_str(), "call" | "conversation");
                    let kind_str = if is_closed_call {
                        "💰 Venda fechada".into()
                    } else if matches!(task.kind.as_str(), "call" | "conversation") {
                        "Call / reunião".into()
                    } else {
                        "Tarefa".into()
                    };
                    let detail_str = if task.revenue_cents > 0 {
                        format!(
                            "{} • R$ {:.2}",
                            task.title,
                            task.revenue_cents as f64 / 100.0
                        )
                        .replace('.', ",")
                    } else {
                        task.title.clone()
                    };
                    events.push((task.updated_at, kind_str, detail_str));
                }
                if let Some(deal) = deal.filter(|deal| !deal.notes.trim().is_empty()) {
                    events.push((
                        deal.updated_at,
                        "Anotação interna".into(),
                        deal.notes.clone(),
                    ));
                }
                if let Some(origin) = app.contact_origins.get(chat_id) {
                    let desc = if origin.is_identified() {
                        let camp = origin.display_campaign();
                        if !camp.is_empty() {
                            format!(
                                "Chegou pelo anúncio: {} (Campanha: {})",
                                origin.display_label(),
                                camp
                            )
                        } else {
                            format!("Chegou pelo anúncio: {}", origin.display_label())
                        }
                    } else {
                        "Origem: Não identificado".to_string()
                    };
                    events.push((origin.first_contact_at, "Origem do Lead".into(), desc));
                }
                events.sort_by_key(|event| std::cmp::Reverse(event.0));
                for (at, kind, detail) in events.into_iter().take(30) {
                    ui.label(
                        egui::RichText::new(format!("{} • {}", format_timestamp(at), kind))
                            .small()
                            .strong(),
                    );
                    ui.label(egui::RichText::new(detail).small().color(palette.dim));
                    ui.add_space(3.0);
                }
            });
        });
}

fn project_status_label(status: &str) -> &str {
    match status {
        "paused" => "Pausado",
        "completed" => "Concluído",
        _ => "Ativo",
    }
}

fn render_header(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat: &Chat) {
    let title = app.chat_title(chat);
    let subtitle = if chat.is_group() {
        "Grupo".to_owned()
    } else {
        chat.id.trim_end_matches("@s.whatsapp.net").to_owned()
    };

    ui.horizontal(|ui| {
        // Contact avatar and titles on the left
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::hover());
        let picture = app.avatar(&chat.id);
        super::widgets::paint_avatar(ui, palette, rect, &title, &chat.id, picture.as_deref());

        ui.add_space(4.0);

        let right_buttons_w = 110.0;
        let text_w = (ui.available_width() - right_buttons_w).max(40.0);
        ui.allocate_ui_with_layout(vec2(text_w, 34.0), Layout::top_down(Align::Min), |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&title)
                        .font(theme::semibold(13.0))
                        .color(palette.text),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&subtitle)
                        .font(theme::regular(11.0))
                        .color(palette.dim),
                )
                .truncate(),
            );
        });

        // Right action buttons anchored at the right border without hit-test conflicts
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::ChevronRight,
                16.0,
                palette.secondary,
                palette.accent,
                "Recolher lateral",
            )
            .clicked()
            {
                app.actions.push(Action::ToggleCrmSidecar);
            }

            if theme::icon_button(
                ui,
                Icon::X,
                15.0,
                palette.dim,
                palette.text,
                "Fechar painel",
            )
            .clicked()
            {
                app.actions.push(Action::ToggleCrmSidecar);
            }

            if theme::icon_button(
                ui,
                Icon::ListChecks,
                16.0,
                palette.secondary,
                palette.accent,
                "Ver no Funil",
            )
            .clicked()
            {
                app.actions.push(Action::OpenCrmView("funnel".into()));
            }
        });
    });
}

fn render_stage_selector(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat_id: &str,
    deal: Option<&CrmDeal>,
) {
    let columns = if app.crm_columns.is_empty() {
        crate::ui::kanban::default_columns()
    } else {
        app.crm_columns.clone()
    };

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                match deal {
                    None => {
                        ui.horizontal(|ui| {
                            theme::text(ui, "Etapa do Funil", theme::semibold(12.5), palette.text);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                Frame::new()
                                    .fill(palette.surface_hover)
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(6, 2))
                                    .show(ui, |ui| {
                                        theme::text(
                                            ui,
                                            "Fora do funil",
                                            theme::regular(10.5),
                                            palette.dim,
                                        );
                                    });
                            });
                        });

                        ui.add_space(6.0);
                        theme::text(
                            ui,
                            "Este contato não possui um negócio aberto no funil comercial.",
                            theme::regular(11.5),
                            palette.dim,
                        );

                        ui.add_space(8.0);
                        let first_col =
                            columns
                                .first()
                                .cloned()
                                .unwrap_or_else(|| crate::model::CrmColumn {
                                    id: "lead".to_owned(),
                                    title: "Lead".to_owned(),
                                    color: "#3b82f6".to_owned(),
                                    order: 0,
                                });

                        egui::ComboBox::from_id_salt("sidecar_pick_initial_stage")
                            .selected_text(format!("+ Adicionar ao funil ({})", first_col.title))
                            .width(ui.available_width() - 4.0)
                            .show_ui(ui, |ui| {
                                for col in &columns {
                                    let dot_color =
                                        parse_hex_color(&col.color).unwrap_or(palette.accent);
                                    ui.horizontal(|ui| {
                                        let (r, _) = ui.allocate_exact_size(
                                            Vec2::splat(8.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(r.center(), 4.0, dot_color);
                                        if ui.selectable_label(false, &col.title).clicked() {
                                            let new_deal = CrmDeal {
                                                chat_id: chat_id.to_owned(),
                                                column_id: col.id.clone(),
                                                value_cents: 0,
                                                notes: String::new(),
                                                tags: Vec::new(),
                                                updated_at: crate::util::now(),
                                            };
                                            app.actions.push(Action::SaveCrmDeal(new_deal));
                                        }
                                    });
                                }
                            });
                    }
                    Some(deal) => {
                        let current_col = columns
                            .iter()
                            .find(|c| c.id == deal.column_id)
                            .or_else(|| columns.first());
                        let current_title = current_col.map(|c| c.title.as_str()).unwrap_or("Lead");
                        let current_color = current_col
                            .and_then(|c| parse_hex_color(&c.color))
                            .unwrap_or(palette.accent);

                        ui.horizontal(|ui| {
                            theme::text(ui, "Etapa do Funil", theme::semibold(12.5), palette.text);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                // Current stage dot
                                let (dot_rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                                ui.painter()
                                    .circle_filled(dot_rect.center(), 4.0, current_color);
                            });
                        });

                        ui.add_space(6.0);

                        // ComboBox Dropdown
                        egui::ComboBox::from_id_salt("sidecar_stage_selector")
                            .selected_text(current_title)
                            .width(ui.available_width() - 4.0)
                            .show_ui(ui, |ui| {
                                for col in &columns {
                                    let dot_color =
                                        parse_hex_color(&col.color).unwrap_or(palette.accent);
                                    ui.horizontal(|ui| {
                                        let (r, _) = ui.allocate_exact_size(
                                            Vec2::splat(8.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(r.center(), 4.0, dot_color);
                                        if ui
                                            .selectable_label(deal.column_id == col.id, &col.title)
                                            .clicked()
                                        {
                                            let mut updated = deal.clone();
                                            updated.column_id = col.id.clone();
                                            updated.updated_at = crate::util::now();
                                            app.actions.push(Action::SaveCrmDeal(updated));
                                        }
                                    });
                                }
                            });

                        ui.add_space(6.0);

                        // Visual Pipeline Step Progress Bar
                        if !columns.is_empty() {
                            let total_stages = columns.len();
                            let current_idx = columns
                                .iter()
                                .position(|c| c.id == deal.column_id)
                                .unwrap_or(0);
                            let spacing = 3.0;
                            let bar_w = ((ui.available_width()
                                - (total_stages as f32 - 1.0) * spacing)
                                / total_stages as f32)
                                .max(4.0);

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = spacing;
                                for i in 0..total_stages {
                                    let (seg_rect, _) = ui.allocate_exact_size(
                                        vec2(bar_w, 4.0),
                                        egui::Sense::hover(),
                                    );
                                    let seg_color = if i <= current_idx {
                                        current_color
                                    } else {
                                        palette.surface_hover
                                    };
                                    ui.painter().rect_filled(seg_rect, 2.0, seg_color);
                                }
                            });
                        }

                        // Delete deal button with confirmation
                        let delete_confirm_id =
                            egui::Id::unique(("sidecar_delete_deal_confirm", chat_id));
                        let is_deleting = ui
                            .ctx()
                            .data(|d| d.get_temp::<bool>(delete_confirm_id))
                            .unwrap_or(false);

                        ui.add_space(6.0);
                        if is_deleting {
                            Frame::new()
                                .fill(palette.danger.gamma_multiply(0.12))
                                .stroke(Stroke::new(1.0, palette.danger))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(8))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        theme::text(
                                            ui,
                                            "Excluir negócio do funil?",
                                            theme::semibold(12.0),
                                            palette.danger,
                                        );
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Cancelar").clicked() {
                                                ui.ctx().data_mut(|d| {
                                                    d.insert_temp(delete_confirm_id, false)
                                                });
                                            }
                                            let btn = egui::Button::new(
                                                egui::RichText::new("Sim, excluir")
                                                    .color(palette.danger),
                                            )
                                            .small();
                                            if ui.add(btn).clicked() {
                                                app.actions.push(Action::DeleteCrmDeal(
                                                    chat_id.to_owned(),
                                                ));
                                                ui.ctx().data_mut(|d| {
                                                    d.insert_temp(delete_confirm_id, false)
                                                });
                                            }
                                        });
                                    });
                                });
                        } else {
                            ui.horizontal(|ui| {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("Excluir negócio")
                                                    .color(palette.dim)
                                                    .font(theme::regular(11.0)),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text("Remove este contato do funil comercial")
                                        .clicked()
                                    {
                                        ui.ctx()
                                            .data_mut(|d| d.insert_temp(delete_confirm_id, true));
                                    }
                                });
                            });
                        }
                    }
                }
            });
        });
}

fn render_deal_value(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat_id: &str,
    deal: Option<&CrmDeal>,
) {
    let current_val = deal.map(|d| d.value_cents).unwrap_or(0);

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    theme::text(ui, "Valor do Negócio", theme::semibold(12.5), palette.text);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let formatted = format_currency(current_val);
                        theme::text(ui, &formatted, theme::bold(13.5), palette.accent);
                    });
                });

                ui.add_space(6.0);

                let value_input_id = egui::Id::unique(("sidecar_deal_value_input", chat_id));
                let value_err_id = egui::Id::unique(("sidecar_deal_value_error", chat_id));
                let mut val_str = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(value_input_id))
                    .unwrap_or_else(|| {
                        if current_val > 0 {
                            let reais = current_val / 100;
                            let cents = (current_val % 100).abs();
                            format!("{reais},{cents:02}")
                        } else {
                            String::new()
                        }
                    });
                let is_error = ui
                    .ctx()
                    .data(|d| d.get_temp::<bool>(value_err_id))
                    .unwrap_or(false);

                ui.horizontal(|ui| {
                    theme::text(ui, "R$", theme::semibold(13.0), palette.dim);
                    let stroke = if is_error {
                        Stroke::new(1.0, palette.danger)
                    } else {
                        Stroke::new(1.0, palette.surface_hover)
                    };

                    let (save_clicked, enter_pressed) = ui
                        .with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let save_clicked = ui.button("Salvar").clicked();
                            let text_w = (ui.available_width() - 4.0).max(50.0);

                            let mut enter_pressed = false;
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut val_str)
                                        .hint_text("0,00")
                                        .desired_width(text_w)
                                        .margin(Margin::symmetric(6, 4)),
                                );
                                if is_error {
                                    ui.painter().rect_stroke(
                                        response.rect,
                                        4.0,
                                        stroke,
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                enter_pressed = response.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            });
                            (save_clicked, enter_pressed)
                        })
                        .inner;

                    if save_clicked || enter_pressed {
                        if val_str.trim().is_empty() {
                            ui.ctx().data_mut(|d| d.insert_temp(value_err_id, false));
                            if let Some(d) = deal {
                                if d.value_cents != 0 {
                                    let mut updated = d.clone();
                                    updated.value_cents = 0;
                                    updated.updated_at = crate::util::now();
                                    app.actions.push(Action::SaveCrmDeal(updated));
                                }
                            }
                        } else if let Some(cents) = parse_currency_cents(&val_str) {
                            ui.ctx().data_mut(|d| d.insert_temp(value_err_id, false));
                            if let Some(d) = deal {
                                if cents != d.value_cents {
                                    let mut updated = d.clone();
                                    updated.value_cents = cents;
                                    updated.updated_at = crate::util::now();
                                    app.actions.push(Action::SaveCrmDeal(updated));
                                }
                            } else {
                                let first_col = app
                                    .crm_columns
                                    .first()
                                    .map(|c| c.id.clone())
                                    .unwrap_or_else(|| "lead".to_owned());
                                let new_deal = CrmDeal {
                                    chat_id: chat_id.to_owned(),
                                    column_id: first_col,
                                    value_cents: cents,
                                    notes: String::new(),
                                    tags: Vec::new(),
                                    updated_at: crate::util::now(),
                                };
                                app.actions.push(Action::SaveCrmDeal(new_deal));
                            }
                        } else {
                            ui.ctx().data_mut(|d| d.insert_temp(value_err_id, true));
                        }
                    }
                });

                if is_error {
                    ui.add_space(2.0);
                    theme::text(
                        ui,
                        "Valor inválido (ex: 1.500,00 ou 1500)",
                        theme::regular(10.5),
                        palette.danger,
                    );
                }

                ui.ctx()
                    .data_mut(|d| d.insert_temp(value_input_id, val_str));
            });
        });
}

fn render_tags(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat_id: &str,
    deal: Option<&CrmDeal>,
) {
    let empty_tags = Vec::new();
    let tags = deal.map(|d| &d.tags).unwrap_or(&empty_tags);

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                theme::text(
                    ui,
                    "Etiquetas do Contato",
                    theme::semibold(12.5),
                    palette.text,
                );
                ui.add_space(6.0);

                // Existing tags
                if !tags.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for (idx, tag) in tags.iter().enumerate() {
                            Frame::new()
                                .fill(palette.surface_hover)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 3))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(tag)
                                                    .font(theme::medium(11.5))
                                                    .color(palette.text),
                                            )
                                            .truncate(),
                                        );
                                        if theme::icon_button(
                                            ui,
                                            Icon::X,
                                            10.0,
                                            palette.dim,
                                            palette.danger,
                                            "Remover",
                                        )
                                        .clicked()
                                        {
                                            if let Some(d) = deal {
                                                let mut updated = d.clone();
                                                updated.tags.remove(idx);
                                                updated.updated_at = crate::util::now();
                                                app.actions.push(Action::SaveCrmDeal(updated));
                                            }
                                        }
                                    });
                                });
                        }
                    });
                    ui.add_space(6.0);
                }

                // Add tag row
                let tag_input_id = egui::Id::unique(("sidecar_new_tag_input", chat_id));
                let mut new_tag = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(tag_input_id))
                    .unwrap_or_default();

                ui.horizontal(|ui| {
                    let (add_clicked, enter_pressed) = ui
                        .with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let add_clicked = ui.button("+ Adicionar").clicked();
                            let text_w = (ui.available_width() - 4.0).max(50.0);
                            let mut enter_pressed = false;

                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                let text_resp = ui.add(
                                    egui::TextEdit::singleline(&mut new_tag)
                                        .hint_text("+ Nova tag...")
                                        .desired_width(text_w),
                                );
                                enter_pressed = text_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            });
                            (add_clicked, enter_pressed)
                        })
                        .inner;

                    if (add_clicked || enter_pressed) && !new_tag.trim().is_empty() {
                        let trimmed = new_tag.trim().to_owned();
                        if let Some(d) = deal {
                            if !d.tags.contains(&trimmed) {
                                let mut updated = d.clone();
                                updated.tags.push(trimmed);
                                updated.updated_at = crate::util::now();
                                app.actions.push(Action::SaveCrmDeal(updated));
                            }
                        } else {
                            let first_col = app
                                .crm_columns
                                .first()
                                .map(|c| c.id.clone())
                                .unwrap_or_else(|| "lead".to_owned());
                            let new_deal = CrmDeal {
                                chat_id: chat_id.to_owned(),
                                column_id: first_col,
                                value_cents: 0,
                                notes: String::new(),
                                tags: vec![trimmed],
                                updated_at: crate::util::now(),
                            };
                            app.actions.push(Action::SaveCrmDeal(new_deal));
                        }
                        new_tag.clear();
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(tag_input_id, new_tag));
                });
            });
        });
}

fn render_internal_notes(
    app: &mut App,
    ui: &mut egui::Ui,
    palette: &Palette,
    chat_id: &str,
    deal: Option<&CrmDeal>,
) {
    let saved_notes = deal.map(|d| d.notes.as_str()).unwrap_or("");

    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                let notes_id = egui::Id::unique(("sidecar_internal_notes", chat_id));
                let mut notes_draft = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(notes_id))
                    .unwrap_or_else(|| saved_notes.to_owned());

                let is_dirty = notes_draft != saved_notes;

                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Lock, 13.0, palette.secondary);
                    theme::text(ui, "Notas Internas", theme::semibold(12.5), palette.text);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_dirty {
                            if ui.button("Salvar").clicked() {
                                if let Some(d) = deal {
                                    let mut updated = d.clone();
                                    updated.notes = notes_draft.clone();
                                    updated.updated_at = crate::util::now();
                                    app.actions.push(Action::SaveCrmDeal(updated));
                                } else {
                                    let first_col = app.crm_columns.first().map(|c| c.id.clone()).unwrap_or_else(|| "lead".to_owned());
                                    let new_deal = CrmDeal {
                                        chat_id: chat_id.to_owned(),
                                        column_id: first_col,
                                        value_cents: 0,
                                        notes: notes_draft.clone(),
                                        tags: Vec::new(),
                                        updated_at: crate::util::now(),
                                    };
                                    app.actions.push(Action::SaveCrmDeal(new_deal));
                                }
                            }
                            theme::text(ui, "● Alterado", theme::medium(10.5), palette.accent);
                        } else {
                            theme::text(ui, "✓ Salvo", theme::regular(10.5), palette.dim);
                        }
                    });
                });

                ui.add_space(4.0);

                let res = ui.add(
                    egui::TextEdit::multiline(&mut notes_draft)
                        .desired_rows(4)
                        .desired_width(ui.available_width())
                        .hint_text("Adicione anotações particulares sobre este cliente, acordos, reuniões..."),
                );

                let ctrl_enter = res.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
                if ctrl_enter && is_dirty {
                    if let Some(d) = deal {
                        let mut updated = d.clone();
                        updated.notes = notes_draft.clone();
                        updated.updated_at = crate::util::now();
                        app.actions.push(Action::SaveCrmDeal(updated));
                    } else {
                        let first_col = app.crm_columns.first().map(|c| c.id.clone()).unwrap_or_else(|| "lead".to_owned());
                        let new_deal = CrmDeal {
                            chat_id: chat_id.to_owned(),
                            column_id: first_col,
                            value_cents: 0,
                            notes: notes_draft.clone(),
                            tags: Vec::new(),
                            updated_at: crate::util::now(),
                        };
                        app.actions.push(Action::SaveCrmDeal(new_deal));
                    }
                }

                ui.ctx().data_mut(|d| d.insert_temp(notes_id, notes_draft));
            });
        });
}

fn render_followups(app: &mut App, ui: &mut egui::Ui, palette: &Palette, chat_id: &str) {
    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Clock, 14.0, palette.accent);
                    theme::text(
                        ui,
                        "Follow-ups e Cobranças",
                        theme::semibold(12.5),
                        palette.text,
                    );
                });

                ui.add_space(6.0);

                let now = crate::util::now();
                let followups: Vec<CrmFollowup> = app
                    .crm_followups
                    .iter()
                    .filter(|f| f.chat_id == chat_id)
                    .cloned()
                    .collect();

                for f in &followups {
                    let is_past = f.remind_at <= now;
                    let (bg, text_col) = if f.done {
                        (palette.surface_hover, palette.dim)
                    } else if is_past {
                        (palette.danger.gamma_multiply(0.18), palette.danger)
                    } else {
                        (palette.panel, palette.text)
                    };

                    Frame::new()
                        .fill(bg)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    let icon = if f.done {
                                        Icon::CircleCheck
                                    } else if is_past {
                                        Icon::CircleAlert
                                    } else {
                                        Icon::Clock
                                    };
                                    theme::icon(ui, icon, 13.0, text_col);
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&f.title)
                                                .font(theme::medium(12.0))
                                                .color(text_col),
                                        )
                                        .wrap(),
                                    );
                                });

                                ui.horizontal(|ui| {
                                    let date_str = format_timestamp(f.remind_at);
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        if theme::icon_button(
                                            ui,
                                            Icon::Trash,
                                            12.0,
                                            palette.dim,
                                            palette.danger,
                                            "Excluir",
                                        )
                                        .clicked()
                                        {
                                            app.actions
                                                .push(Action::DeleteCrmFollowup(f.id.clone()));
                                        }

                                        if !f.done {
                                            if theme::icon_button(
                                                ui,
                                                Icon::Check,
                                                12.0,
                                                palette.accent,
                                                palette.accent,
                                                "Concluir",
                                            )
                                            .clicked()
                                            {
                                                app.actions.push(Action::CompleteCrmFollowup(
                                                    f.id.clone(),
                                                ));
                                            }
                                            if ui
                                                .small_button("+1d")
                                                .on_hover_text("Adiar 1 dia")
                                                .clicked()
                                            {
                                                let next_day = f.remind_at.max(now) + 86400;
                                                app.actions.push(Action::SnoozeCrmFollowup {
                                                    id: f.id.clone(),
                                                    until: next_day,
                                                });
                                            }
                                        }

                                        let text_w = ui.available_width().max(40.0);
                                        ui.allocate_ui_with_layout(
                                            vec2(text_w, 18.0),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                theme::text(
                                                    ui,
                                                    &date_str,
                                                    theme::regular(10.5),
                                                    palette.dim,
                                                );
                                            },
                                        );
                                    });
                                });
                            });
                        });
                    ui.add_space(4.0);
                }

                // Add reminder section
                ui.add_space(4.0);
                let reminder_input_id = egui::Id::unique(("sidecar_new_followup_title", chat_id));
                let mut title = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(reminder_input_id))
                    .unwrap_or_default();

                ui.add(
                    egui::TextEdit::singleline(&mut title)
                        .hint_text("Lembrete (ex: Ligar para fechar)")
                        .desired_width(ui.available_width()),
                );

                ui.add_space(4.0);

                // 2x2 grid of quick schedule buttons
                let half_w = (ui.available_width() - 6.0) / 2.0;
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(vec2(half_w, 24.0), egui::Button::new("⏱ +1 hora"))
                        .clicked()
                    {
                        create_followup(app, chat_id, &title, now + 3600);
                        title.clear();
                    }
                    if ui
                        .add_sized(vec2(half_w, 24.0), egui::Button::new("🌅 Amanhã 09h"))
                        .clicked()
                    {
                        create_followup(app, chat_id, &title, tomorrow_nine_am(now));
                        title.clear();
                    }
                });
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(vec2(half_w, 24.0), egui::Button::new("📅 +2 dias"))
                        .clicked()
                    {
                        create_followup(app, chat_id, &title, now + 172800);
                        title.clear();
                    }
                    if ui
                        .add_sized(vec2(half_w, 24.0), egui::Button::new("🗓 +1 semana"))
                        .clicked()
                    {
                        create_followup(app, chat_id, &title, now + 604800);
                        title.clear();
                    }
                });

                ui.ctx()
                    .data_mut(|d| d.insert_temp(reminder_input_id, title));
            });
        });
}

fn create_followup(app: &mut App, chat_id: &str, title: &str, when: i64) {
    let task_title = if title.trim().is_empty() {
        "Retornar contato".to_owned()
    } else {
        title.trim().to_owned()
    };
    let new_id = format!("fu_{}_{:08x}", crate::util::now(), rand::random::<u32>());
    let followup = CrmFollowup {
        id: new_id,
        chat_id: chat_id.to_owned(),
        title: task_title,
        remind_at: when,
        done: false,
        created_at: crate::util::now(),
    };
    app.actions.push(Action::SaveCrmFollowup(followup));
}

/// Parses a monetary string in BRL (ex: "1.500,00", "1500,00") or standard format (ex: "1500.00")
/// into integer cents. Returns None if invalid or negative.
pub fn parse_currency_cents(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Some(0);
    }
    let mut cleaned = trimmed
        .replace("R$", "")
        .replace("r$", "")
        .trim()
        .to_owned();
    cleaned.retain(|c| c.is_ascii_digit() || c == ',' || c == '.');
    if cleaned.is_empty() {
        return None;
    }

    let has_comma = cleaned.contains(',');
    let has_dot = cleaned.contains('.');
    let (int_part, frac_part) = if has_comma && has_dot {
        let comma_idx = cleaned.rfind(',').unwrap();
        let dot_idx = cleaned.rfind('.').unwrap();
        if comma_idx > dot_idx {
            let int_str = cleaned[..comma_idx].replace('.', "");
            let frac_str = &cleaned[comma_idx + 1..];
            (int_str, frac_str.to_owned())
        } else {
            let int_str = cleaned[..dot_idx].replace(',', "");
            let frac_str = &cleaned[dot_idx + 1..];
            (int_str, frac_str.to_owned())
        }
    } else if has_comma {
        let comma_idx = cleaned.rfind(',').unwrap();
        let int_str = cleaned[..comma_idx].to_owned();
        let frac_str = &cleaned[comma_idx + 1..];
        (int_str, frac_str.to_owned())
    } else if has_dot {
        let dot_idx = cleaned.rfind('.').unwrap();
        let after_dot = &cleaned[dot_idx + 1..];
        if after_dot.len() <= 2 {
            let int_str = cleaned[..dot_idx].to_owned();
            (int_str, after_dot.to_owned())
        } else {
            let int_str = cleaned.replace('.', "");
            (int_str, String::new())
        }
    } else {
        (cleaned, String::new())
    };

    let int_val: i64 = if int_part.is_empty() {
        0
    } else {
        int_part.parse().ok()?
    };
    let frac_cents: i64 = if frac_part.is_empty() {
        0
    } else if frac_part.len() == 1 {
        let d: i64 = frac_part.parse().ok()?;
        d * 10
    } else {
        let two_digits = &frac_part[..2];
        two_digits.parse().ok()?
    };

    if int_val < 0 {
        return None;
    }
    int_val.checked_mul(100)?.checked_add(frac_cents)
}

pub fn format_currency(cents: i64) -> String {
    let reais = cents / 100;
    let centavos = (cents % 100).abs();
    let num_str = format!("{reais}");
    let mut with_dots = String::new();
    let len = num_str.len();
    for (i, ch) in num_str.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 && num_str.as_bytes()[0] != b'-' {
            with_dots.push('.');
        }
        with_dots.push(ch);
    }
    format!("R$ {with_dots},{centavos:02}")
}

pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Color32::from_rgb(r, g, b))
    } else {
        None
    }
}

pub(crate) fn format_timestamp(timestamp: i64) -> String {
    if let Some((d, h, m)) = crate::util::local_datetime(timestamp) {
        format!("{:02}/{:02} às {:02}:{:02}", d.day(), d.month(), h, m)
    } else {
        "Data inválida".to_owned()
    }
}

fn tomorrow_nine_am(now: i64) -> i64 {
    crate::util::today()
        .tomorrow()
        .ok()
        .and_then(|d| crate::util::to_unix_seconds(d, 9, 0))
        .unwrap_or(now + 86400)
}
