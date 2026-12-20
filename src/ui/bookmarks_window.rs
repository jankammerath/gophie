//! Native Bookmarks window with live search, one-click open, delete, and add-current-site.

use eframe::egui::{
    self, Button, Color32, CornerRadius, CursorIcon, FontId, Frame, Key, Margin, RichText,
    ScrollArea, Sense, Stroke, TextEdit, Vec2, ViewportBuilder, ViewportCommand, ViewportId,
};

use crate::config::{BookmarkStore, Theme, WindowAppearance};
use crate::net::GopherItemType;

use super::assets::{feather_font, icons};

/// Actions emitted by `BookmarksWindow` to `MainWindow`.
#[derive(Debug, Clone)]
pub enum BookmarksWindowAction {
    Open {
        url: String,
        item_type: GopherItemType,
    },
    AddCurrent,
    Remove(u64),
}

/// Manages visibility and search state of the native Bookmarks window.
#[derive(Debug, Default)]
pub struct BookmarksWindow {
    visible: bool,
    search_query: String,
    request_search_focus: bool,
    applied_appearance: Option<WindowAppearance>,
}

impl BookmarksWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
        if self.visible {
            self.request_search_focus = true;
        } else {
            self.applied_appearance = None;
        }
    }

    /// Renders the native Bookmarks window when visible.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        bookmarks: &BookmarkStore,
        current_url: Option<&str>,
        theme: &Theme,
    ) -> Option<BookmarksWindowAction> {
        if !self.visible {
            return None;
        }

        let mut action = None;
        let mut close_requested = false;
        let viewport_id = ViewportId::from_hash_of("gophie_bookmarks_window");
        let builder = ViewportBuilder::default()
            .with_title("Bookmarks")
            .with_inner_size([440.0, 380.0])
            .with_min_inner_size([360.0, 260.0]);

        let already_bookmarked = current_url.is_some_and(|u| bookmarks.contains_url(u));
        let can_add_current = current_url.is_some_and(|u| !u.is_empty()) && !already_bookmarked;

        ctx.show_viewport_immediate(viewport_id, builder, |ctx, _class| {
            if self.applied_appearance != Some(theme.window_appearance) {
                ctx.send_viewport_cmd(ViewportCommand::SetTheme(
                    theme.window_appearance.to_system_theme(),
                ));
                self.applied_appearance = Some(theme.window_appearance);
            }

            if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                close_requested = true;
            }

            // Bottom blue action bar
            egui::TopBottomPanel::bottom("bookmarks_action_bar")
                .frame(
                    Frame::new()
                        .fill(theme.actionbar_background)
                        .inner_margin(Margin::symmetric(16, 10)),
                )
                .show(ctx, |ui| {
                    ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
                    ui.horizontal(|ui| {
                        let add_label = if already_bookmarked {
                            "Already Bookmarked"
                        } else {
                            "+ Add Current Site"
                        };
                        let text_color = if can_add_current {
                            theme.actionbar_text
                        } else {
                            theme.actionbar_inactive_text.gamma_multiply(0.65)
                        };
                        let fill = if can_add_current {
                            Color32::from_white_alpha(28)
                        } else {
                            Color32::TRANSPARENT
                        };

                        let add_btn = Button::new(
                            RichText::new(add_label)
                                .font(FontId::proportional(13.0))
                                .color(text_color),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(1.0_f32, text_color))
                        .corner_radius(CornerRadius::same(6))
                        .min_size(Vec2::new(130.0, 30.0));

                        let resp = ui.add_enabled(can_add_current, add_btn);
                        if can_add_current
                            && resp
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                        {
                            action = Some(BookmarksWindowAction::AddCurrent);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let count = bookmarks.items().len();
                            let count_label = if count == 1 {
                                "1 bookmark".to_string()
                            } else {
                                format!("{} bookmarks", count)
                            };
                            ui.label(
                                RichText::new(count_label)
                                    .font(FontId::proportional(12.0))
                                    .color(theme.actionbar_inactive_text),
                            );
                        });
                    });
                });

            // Top search bar inside Bookmarks window
            let is_light = theme.filelist_background.r() > 128;
            let search_bg = if is_light {
                Color32::from_rgb(0xEC, 0xEC, 0xEC)
            } else {
                Color32::from_rgb(0x24, 0x24, 0x24)
            };
            let input_bg = if is_light {
                Color32::WHITE
            } else {
                Color32::from_rgb(0x16, 0x16, 0x16)
            };
            let border_color = if is_light {
                Color32::from_rgb(0xD4, 0xD4, 0xD4)
            } else {
                Color32::from_rgb(0x36, 0x36, 0x36)
            };

            egui::TopBottomPanel::top("bookmarks_search_bar")
                .frame(
                    Frame::new()
                        .fill(search_bg)
                        .inner_margin(Margin::symmetric(12, 10)),
                )
                .show_separator_line(false)
                .show(ctx, |ui| {
                    ui.visuals_mut().extreme_bg_color = input_bg;
                    ui.visuals_mut().widgets.inactive.bg_stroke =
                        Stroke::new(1.0_f32, border_color);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(icons::SEARCH)
                                .font(feather_font(15.0))
                                .color(theme.download_text.gamma_multiply(0.7)),
                        );
                        ui.add_space(4.0);
                        let resp = ui.add(
                            TextEdit::singleline(&mut self.search_query)
                                .font(FontId::proportional(13.0))
                                .text_color(theme.download_title)
                                .hint_text("Search bookmarks…")
                                .margin(Vec2::new(8.0, 6.0))
                                .desired_width(ui.available_width()),
                        );
                        if self.request_search_focus {
                            resp.request_focus();
                            self.request_search_focus = false;
                        }
                    });
                });

            // Scrollable bookmark list
            egui::CentralPanel::default()
                .frame(Frame::new().fill(theme.filelist_background))
                .show(ctx, |ui| {
                    ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                    let visuals = ui.visuals_mut();
                    visuals.extreme_bg_color = theme.filelist_background;
                    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
                    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
                    visuals.widgets.active.bg_stroke = Stroke::NONE;

                    let query = self.search_query.trim().to_ascii_lowercase();
                    let hover_bg = if is_light {
                        Color32::from_rgb(0xE6, 0xEE, 0xF5)
                    } else {
                        Color32::from_rgb(0x28, 0x28, 0x28)
                    };

                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut any_shown = false;

                            for bookmark in bookmarks.items() {
                                if !query.is_empty()
                                    && !bookmark.title.to_ascii_lowercase().contains(&query)
                                    && !bookmark.url.to_ascii_lowercase().contains(&query)
                                {
                                    continue;
                                }
                                any_shown = true;

                                let row_id = ui.make_persistent_id(("bm_row", bookmark.id));
                                let mut row_hovered = false;
                                let mut open_clicked = false;
                                let mut delete_clicked = false;

                                let frame_resp = Frame::new()
                                    .inner_margin(Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let text_width = (ui.available_width() - 32.0).max(80.0);
                                            let text_resp = ui
                                                .allocate_ui(Vec2::new(text_width, 36.0), |ui| {
                                                    ui.vertical(|ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&bookmark.title)
                                                                    .font(FontId::monospace(14.5))
                                                                    .strong()
                                                                    .color(theme.page_link),
                                                            )
                                                            .selectable(false)
                                                            .truncate(),
                                                        );
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&bookmark.url)
                                                                    .font(FontId::monospace(12.5))
                                                                    .color(
                                                                        theme
                                                                            .download_text
                                                                            .gamma_multiply(0.75),
                                                                    ),
                                                            )
                                                            .selectable(false)
                                                            .truncate(),
                                                        );
                                                    });
                                                })
                                                .response
                                                .interact(Sense::click())
                                                .on_hover_cursor(CursorIcon::PointingHand);

                                            if text_resp.hovered() {
                                                row_hovered = true;
                                            }
                                            if text_resp.clicked() {
                                                open_clicked = true;
                                            }

                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    let (del_rect, del_resp) =
                                                        ui.allocate_exact_size(
                                                            Vec2::new(24.0, 24.0),
                                                            Sense::click(),
                                                        );
                                                    let del_color = if del_resp.hovered() {
                                                        Color32::from_rgb(0xE0, 0x55, 0x55)
                                                    } else {
                                                        theme.download_text.gamma_multiply(0.45)
                                                    };
                                                    ui.painter().text(
                                                        del_rect.center(),
                                                        egui::Align2::CENTER_CENTER,
                                                        icons::CLEAR_LIST,
                                                        feather_font(14.0),
                                                        del_color,
                                                    );
                                                    if del_resp
                                                        .on_hover_cursor(CursorIcon::PointingHand)
                                                        .on_hover_text("Remove bookmark")
                                                        .clicked()
                                                    {
                                                        delete_clicked = true;
                                                    }
                                                },
                                            );
                                        });
                                    })
                                    .response;

                                if row_hovered || frame_resp.hovered() {
                                    ui.painter().rect_filled(
                                        frame_resp.rect,
                                        CornerRadius::ZERO,
                                        hover_bg.gamma_multiply(0.35),
                                    );
                                }
                                let _ = row_id;

                                if delete_clicked {
                                    action = Some(BookmarksWindowAction::Remove(bookmark.id));
                                } else if open_clicked {
                                    action = Some(BookmarksWindowAction::Open {
                                        url: bookmark.url.clone(),
                                        item_type: bookmark.item_type,
                                    });
                                }
                            }

                            if !any_shown {
                                let empty_msg = if bookmarks.items().is_empty() {
                                    "No bookmarks yet — click \"+ Add Current Site\" below"
                                } else {
                                    "No bookmarks match your search"
                                };
                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        RichText::new(empty_msg)
                                            .font(FontId::proportional(13.0))
                                            .color(theme.download_text.gamma_multiply(0.6)),
                                    );
                                });
                            }
                        });
                });
        });

        if close_requested {
            self.visible = false;
            self.applied_appearance = None;
        }
        action
    }
}
