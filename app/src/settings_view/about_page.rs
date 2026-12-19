use brasa_core::ui::theme::color::internal_colors;
use brasaui::assets::asset_cache::AssetSource;
use brasaui::elements::{
    Align, Border, CacheOption, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment,
    Element, Empty, Flex, Image, MainAxisAlignment, MainAxisSize, MouseStateHandle, ParentElement,
    Radius, Shrinkable, Text, Wrap,
};
use brasaui::fonts::{Properties, Weight};
use brasaui::platform::Cursor;
use brasaui::ui_components::button::ButtonVariant;
use brasaui::ui_components::components::{UiComponent, UiComponentStyles};
use brasaui::{
    AppContext, Entity, SingletonEntity, TypedActionView, View, ViewContext, ViewHandle,
};
use pathfinder_color::ColorU;

use super::SettingsSection;
use super::settings_page::{
    MatchData, PageType, SettingsPageEvent, SettingsPageMeta, SettingsPageViewHandle,
    SettingsWidget,
};
use crate::appearance::Appearance;
use crate::brasa_update::{BrasaUpdateModel, BrasaUpdateStatus, parse_release_notes};
use crate::channel::ChannelState;
use crate::workspace::WorkspaceAction;

const UPDATE_CARD_WIDTH: f32 = 460.;

#[derive(Clone, Debug)]
pub enum AboutPageAction {
    CheckForUpdates,
    InstallUpdate,
}

pub struct AboutPageView {
    page: PageType<Self>,
}

impl AboutPageView {
    pub fn new(ctx: &mut ViewContext<AboutPageView>) -> Self {
        if ctx.has_singleton_model::<BrasaUpdateModel>() {
            ctx.subscribe_to_model(&BrasaUpdateModel::handle(ctx), |_, _, _, ctx| {
                ctx.notify();
            });
        }
        AboutPageView {
            page: PageType::new_monolith(AboutPageWidget::default(), None, false),
        }
    }
}

impl Entity for AboutPageView {
    type Event = SettingsPageEvent;
}

impl TypedActionView for AboutPageView {
    type Action = AboutPageAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        if !ctx.has_singleton_model::<BrasaUpdateModel>() {
            return;
        }
        let window_id = ctx.window_id();
        match action {
            AboutPageAction::CheckForUpdates => {
                BrasaUpdateModel::handle(ctx).update(ctx, |model, ctx| {
                    model.check_manually(None, ctx);
                });
            }
            AboutPageAction::InstallUpdate => {
                BrasaUpdateModel::handle(ctx).update(ctx, |model, ctx| {
                    model.install_update(Some(window_id), ctx);
                });
            }
        }
    }
}

impl View for AboutPageView {
    fn ui_name() -> &'static str {
        "AboutPage"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        self.page.render(self, app)
    }
}

#[derive(Default)]
struct AboutPageWidget {
    copy_version_button_mouse_state: MouseStateHandle,
    check_updates_button_mouse_state: MouseStateHandle,
    install_update_button_mouse_state: MouseStateHandle,
    website_link_mouse_state: MouseStateHandle,
    github_link_mouse_state: MouseStateHandle,
    upstream_link_mouse_state: MouseStateHandle,
}

impl AboutPageWidget {
    fn render_updates_card(&self, appearance: &Appearance, app: &AppContext) -> Box<dyn Element> {
        let theme = appearance.theme();
        let surface = theme.surface_1().into_solid();
        let text_main = internal_colors::text_main(theme, surface);
        let text_sub = internal_colors::text_sub(theme, surface);
        let accent = theme.accent().into_solid();
        let font = appearance.ui_font_family();

        let status = app
            .has_singleton_model::<BrasaUpdateModel>()
            .then(|| BrasaUpdateModel::as_ref(app).status().clone())
            .unwrap_or_default();

        let (headline, detail, detail_color, check_label, check_disabled) = match &status {
            BrasaUpdateStatus::Idle => (
                "Updates".to_owned(),
                "Check for a newer version of Brasa.".to_owned(),
                text_sub,
                "Check for updates",
                false,
            ),
            BrasaUpdateStatus::Checking => (
                "Updates".to_owned(),
                "Checking for updates...".to_owned(),
                text_sub,
                "Checking...",
                true,
            ),
            BrasaUpdateStatus::Downloading { version } => (
                format!("Downloading Brasa v{version}"),
                "Downloading and verifying the installer...".to_owned(),
                text_sub,
                "Downloading...",
                true,
            ),
            BrasaUpdateStatus::UpToDate { version } => (
                "Up to date".to_owned(),
                format!("You are running the latest version (v{version})."),
                text_sub,
                "Check again",
                false,
            ),
            BrasaUpdateStatus::Ready(update) => (
                format!("Brasa v{} is ready", update.version),
                "Downloaded and verified. Brasa will close to update and reopen.".to_owned(),
                text_sub,
                "Check again",
                false,
            ),
            BrasaUpdateStatus::Installing { version } => (
                format!("Installing Brasa v{version}"),
                "Starting the installer... Brasa will reopen automatically.".to_owned(),
                text_sub,
                "Installing...",
                true,
            ),
            BrasaUpdateStatus::Error(err) => (
                "Update check failed".to_owned(),
                err.clone(),
                theme.ansi_fg_red(),
                "Try again",
                false,
            ),
        };

        let mut actions_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Min)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(8.);

        if let BrasaUpdateStatus::Ready(_) = &status {
            let install_button = appearance
                .ui_builder()
                .button(
                    ButtonVariant::Accent,
                    self.install_update_button_mouse_state.clone(),
                )
                .with_style(UiComponentStyles {
                    font_size: Some(13.),
                    height: Some(30.),
                    ..Default::default()
                })
                .with_centered_text_label("Install & restart".to_string())
                .build()
                .with_cursor(Cursor::PointingHand)
                .on_click(|ctx, _, _| {
                    ctx.dispatch_typed_action(AboutPageAction::InstallUpdate);
                })
                .finish();
            actions_row.add_child(install_button);
        } else {
            let mut check_button = appearance
                .ui_builder()
                .button(
                    ButtonVariant::Secondary,
                    self.check_updates_button_mouse_state.clone(),
                )
                .with_style(UiComponentStyles {
                    font_size: Some(13.),
                    height: Some(30.),
                    ..Default::default()
                })
                .with_centered_text_label(check_label.to_string())
                .build();
            if check_disabled {
                check_button = check_button.disable();
            } else {
                check_button =
                    check_button
                        .with_cursor(Cursor::PointingHand)
                        .on_click(|ctx, _, _| {
                            ctx.dispatch_typed_action(AboutPageAction::CheckForUpdates);
                        });
            }
            actions_row.add_child(check_button.finish());
        }

        let header_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(12.)
            .with_child(
                Shrinkable::new(
                    1.,
                    Flex::column()
                        .with_cross_axis_alignment(CrossAxisAlignment::Start)
                        .with_spacing(3.)
                        .with_child(
                            Text::new(headline, font, 14.)
                                .with_color(text_main)
                                .with_style(Properties {
                                    weight: Weight::Semibold,
                                    ..Default::default()
                                })
                                .finish(),
                        )
                        .with_child(
                            Text::new(detail, font, 12.)
                                .with_color(detail_color)
                                .soft_wrap(true)
                                .finish(),
                        )
                        .finish(),
                )
                .finish(),
            )
            .with_child(actions_row.finish())
            .finish();

        let mut card_content = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_spacing(12.)
            .with_child(header_row);

        if let BrasaUpdateStatus::Ready(update) = &status {
            let items = parse_release_notes(&update.notes);
            if !items.is_empty() {
                let mut notes_col = Flex::column()
                    .with_cross_axis_alignment(CrossAxisAlignment::Start)
                    .with_spacing(8.);
                for item in items {
                    let dot = Container::new(
                        ConstrainedBox::new(Empty::new().finish())
                            .with_width(5.)
                            .with_height(5.)
                            .finish(),
                    )
                    .with_background_color(accent)
                    .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                    .with_margin_top(6.)
                    .finish();

                    let item_text = if let Some(heading) = item.heading {
                        Flex::column()
                            .with_cross_axis_alignment(CrossAxisAlignment::Start)
                            .with_spacing(1.)
                            .with_child(
                                Text::new(heading, font, 12.5)
                                    .with_color(text_main)
                                    .with_style(Properties {
                                        weight: Weight::Semibold,
                                        ..Default::default()
                                    })
                                    .soft_wrap(true)
                                    .finish(),
                            )
                            .with_child(
                                Text::new(item.body, font, 12.)
                                    .with_color(text_sub)
                                    .soft_wrap(true)
                                    .finish(),
                            )
                            .finish()
                    } else {
                        Text::new(item.body, font, 12.5)
                            .with_color(text_main)
                            .soft_wrap(true)
                            .finish()
                    };

                    notes_col.add_child(
                        Flex::row()
                            .with_cross_axis_alignment(CrossAxisAlignment::Start)
                            .with_spacing(8.)
                            .with_child(dot)
                            .with_child(Shrinkable::new(1., item_text).finish())
                            .finish(),
                    );
                }

                card_content.add_child(
                    Container::new(notes_col.finish())
                        .with_background_color(ColorU::new(accent.r, accent.g, accent.b, 16))
                        .with_border(
                            Border::all(1.)
                                .with_border_color(ColorU::new(accent.r, accent.g, accent.b, 55)),
                        )
                        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
                        .with_uniform_padding(12.)
                        .finish(),
                );
            }
        }

        Container::new(
            ConstrainedBox::new(card_content.finish())
                .with_width(UPDATE_CARD_WIDTH)
                .finish(),
        )
        .with_background_color(surface)
        .with_border(Border::all(1.).with_border_fill(theme.outline()))
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(10.)))
        .with_uniform_padding(16.)
        .with_margin_top(20.)
        .finish()
    }
}

impl SettingsWidget for AboutPageWidget {
    type View = AboutPageView;

    fn search_terms(&self) -> &str {
        "about brasa version license update updates check install"
    }

    fn render(
        &self,
        _view: &AboutPageView,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let image_path = "bundled/svg/brasa-logo.svg";

        let version =
            ChannelState::app_version().unwrap_or(concat!("v", env!("CARGO_PKG_VERSION")));

        let version_text = ui_builder
            .span(version.to_string())
            .with_soft_wrap()
            .build()
            .with_margin_top(16.)
            .finish();

        let copy_version_icon = appearance
            .ui_builder()
            .copy_button(16., self.copy_version_button_mouse_state.clone())
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(WorkspaceAction::CopyVersion(version));
            })
            .finish();

        let version_row = Wrap::row()
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_children([
                version_text,
                Container::new(copy_version_icon)
                    .with_margin_top(16.)
                    .with_padding_left(6.)
                    .finish(),
            ]);

        Align::new(
            Flex::column()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    ConstrainedBox::new(
                        Image::new(
                            AssetSource::Bundled { path: image_path },
                            CacheOption::BySize,
                        )
                        .finish(),
                    )
                    .with_max_height(100.)
                    .with_max_width(350.)
                    .finish(),
                )
                .with_child(
                    ui_builder
                        .span("Brasa, by SifG22")
                        .build()
                        .with_margin_top(16.)
                        .finish(),
                )
                .with_child(version_row.finish())
                .with_child(self.render_updates_card(appearance, app))
                .with_child(
                    Wrap::row()
                        .with_main_axis_alignment(MainAxisAlignment::Center)
                        .with_children([
                            link(
                                appearance,
                                "sifg.net",
                                "https://sifg.net",
                                self.website_link_mouse_state.clone(),
                            ),
                            link(
                                appearance,
                                "github.com/SifG22-Team",
                                "https://github.com/SifG22-Team",
                                self.github_link_mouse_state.clone(),
                            ),
                        ])
                        .finish(),
                )
                .with_child(
                    ui_builder
                        .span(
                            "Brasa is free software licensed under the AGPLv3 and its source code \
                             is public.",
                        )
                        .with_soft_wrap()
                        .build()
                        .with_margin_top(24.)
                        .finish(),
                )
                .with_child(link(
                    appearance,
                    "Brasa source code",
                    "https://github.com/SifG22-Team/brasa",
                    self.upstream_link_mouse_state.clone(),
                ))
                .finish(),
        )
        .finish()
    }
}

fn link(
    appearance: &Appearance,
    label: &str,
    url: &str,
    mouse_state: MouseStateHandle,
) -> Box<dyn Element> {
    Container::new(
        appearance
            .ui_builder()
            .link(label.to_string(), Some(url.to_string()), None, mouse_state)
            .soft_wrap(false)
            .build()
            .finish(),
    )
    .with_margin_top(12.)
    .with_horizontal_padding(8.)
    .finish()
}

impl SettingsPageMeta for AboutPageView {
    fn section() -> SettingsSection {
        SettingsSection::About
    }

    fn should_render(&self, _ctx: &AppContext) -> bool {
        true
    }

    fn update_filter(&mut self, query: &str, ctx: &mut ViewContext<Self>) -> MatchData {
        self.page.update_filter(query, ctx)
    }

    fn scroll_to_widget(&mut self, widget_id: &'static str) {
        self.page.scroll_to_widget(widget_id)
    }

    fn clear_highlighted_widget(&mut self) {
        self.page.clear_highlighted_widget();
    }
}

impl From<ViewHandle<AboutPageView>> for SettingsPageViewHandle {
    fn from(view_handle: ViewHandle<AboutPageView>) -> Self {
        SettingsPageViewHandle::About(view_handle)
    }
}
