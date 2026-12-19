//! In-app update modal for Brasa's Windows updater.

use brasa_core::ui::appearance::Appearance;
use brasaui::assets::asset_cache::AssetSource;
use brasaui::elements::{
    Align, Border, CacheOption, ChildAnchor, ClippedScrollStateHandle, ClippedScrollable,
    ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Dismiss, DropShadow, Element,
    Empty, Fill as UiFill, Flex, Image, MainAxisAlignment, MainAxisSize, MouseStateHandle,
    OffsetPositioning, ParentAnchor, ParentElement, ParentOffsetBounds, Radius, ScrollbarWidth,
    Shrinkable, Stack, Text,
};
use brasaui::fonts::{Properties, Weight};
use brasaui::keymap::FixedBinding;
use brasaui::platform::Cursor;
use brasaui::ui_components::button::ButtonVariant;
use brasaui::ui_components::components::{UiComponent, UiComponentStyles};
use brasaui::{AppContext, Entity, SingletonEntity, TypedActionView, View, ViewContext};
use pathfinder_color::ColorU;
use pathfinder_geometry::vector::vec2f;

use crate::brasa_update::{BrasaUpdateModel, BrasaUpdateStatus, parse_release_notes};
use crate::settings::AccentColorSettings;
use crate::ui_components::blended_colors;

const MODAL_WIDTH: f32 = 480.;
const CORNER_RADIUS: f32 = 12.;
const PANEL_PADDING: f32 = 24.;
const CLOSE_BUTTON_DIAMETER: f32 = 20.;
const NOTES_MAX_HEIGHT: f32 = 230.;
const BACKDROP_OPACITY: u8 = 145;

pub fn init(app: &mut AppContext) {
    use brasaui::keymap::macros::*;

    app.register_fixed_bindings([FixedBinding::new(
        "escape",
        BrasaUpdateModalAction::Later,
        id!("BrasaUpdateModal"),
    )]);
}

#[derive(Clone, Debug)]
pub enum BrasaUpdateModalAction {
    Install,
    Later,
}

#[derive(Clone, Copy, Debug)]
pub enum BrasaUpdateModalEvent {
    Close,
}

#[derive(Default)]
struct StateHandles {
    close_button: MouseStateHandle,
    later_button: MouseStateHandle,
    install_button: MouseStateHandle,
    notes_scroll: ClippedScrollStateHandle,
}

pub struct BrasaUpdateModal {
    state_handles: StateHandles,
}

impl BrasaUpdateModal {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        if ctx.has_singleton_model::<BrasaUpdateModel>() {
            ctx.subscribe_to_model(&BrasaUpdateModel::handle(ctx), |_, _, _, ctx| {
                ctx.notify();
            });
        }
        Self {
            state_handles: StateHandles::default(),
        }
    }

    fn render_close_button(&self, appearance: &Appearance) -> Box<dyn Element> {
        appearance
            .ui_builder()
            .close_button(
                CLOSE_BUTTON_DIAMETER,
                self.state_handles.close_button.clone(),
            )
            .build()
            .on_click(|ctx, _, _| ctx.dispatch_typed_action(BrasaUpdateModalAction::Later))
            .finish()
    }

    fn render_buttons(&self, appearance: &Appearance, is_installing: bool) -> Box<dyn Element> {
        let later_button = appearance
            .ui_builder()
            .button(
                ButtonVariant::Secondary,
                self.state_handles.later_button.clone(),
            )
            .with_style(UiComponentStyles {
                font_size: Some(13.),
                height: Some(32.),
                ..Default::default()
            })
            .with_centered_text_label("Later".to_string())
            .build()
            .with_cursor(Cursor::PointingHand)
            .on_click(|ctx, _, _| {
                ctx.dispatch_typed_action(BrasaUpdateModalAction::Later);
            })
            .finish();

        let install_label = if is_installing {
            "Installing..."
        } else {
            "Install & restart"
        };
        let mut install_button = appearance
            .ui_builder()
            .button(
                ButtonVariant::Accent,
                self.state_handles.install_button.clone(),
            )
            .with_style(UiComponentStyles {
                font_size: Some(13.),
                height: Some(32.),
                ..Default::default()
            })
            .with_centered_text_label(install_label.to_string())
            .build();
        if is_installing {
            install_button = install_button.disable();
        } else {
            install_button =
                install_button
                    .with_cursor(Cursor::PointingHand)
                    .on_click(|ctx, _, _| {
                        ctx.dispatch_typed_action(BrasaUpdateModalAction::Install);
                    });
        }

        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::End)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(8.)
            .with_child(later_button)
            .with_child(install_button.finish())
            .finish()
    }
}

impl Entity for BrasaUpdateModal {
    type Event = BrasaUpdateModalEvent;
}

impl TypedActionView for BrasaUpdateModal {
    type Action = BrasaUpdateModalAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        if !ctx.has_singleton_model::<BrasaUpdateModel>() {
            ctx.emit(BrasaUpdateModalEvent::Close);
            return;
        }
        let window_id = ctx.window_id();
        match action {
            BrasaUpdateModalAction::Install => {
                BrasaUpdateModel::handle(ctx).update(ctx, |model, ctx| {
                    model.install_update(Some(window_id), ctx);
                });
                ctx.emit(BrasaUpdateModalEvent::Close);
            }
            BrasaUpdateModalAction::Later => {
                BrasaUpdateModel::handle(ctx).update(ctx, |model, ctx| {
                    model.dismiss_modal(true, ctx);
                });
                ctx.emit(BrasaUpdateModalEvent::Close);
            }
        }
    }
}

impl View for BrasaUpdateModal {
    fn ui_name() -> &'static str {
        "BrasaUpdateModal"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        if !app.has_singleton_model::<BrasaUpdateModel>() {
            return Empty::new().finish();
        }
        let model = BrasaUpdateModel::as_ref(app);
        let Some(update) = model.ready_update() else {
            return Empty::new().finish();
        };
        let is_installing = matches!(model.status(), BrasaUpdateStatus::Installing { .. });

        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();
        let bg = blended_colors::neutral_1(theme);
        let notes_bg = blended_colors::neutral_2(theme);
        let text_main = blended_colors::text_main(theme, bg);
        let text_sub = blended_colors::text_sub(theme, bg);
        let accent = theme.accent().into_solid();
        let font = appearance.ui_font_family();
        let mascot_path = AccentColorSettings::current(app).mascot_svg_path();

        let mascot = ConstrainedBox::new(
            Image::new(
                AssetSource::Bundled { path: mascot_path },
                CacheOption::BySize,
            )
            .finish(),
        )
        .with_width(36.)
        .with_height(36.)
        .finish();

        let version_badge = Container::new(
            Text::new_inline(format!("v{}", update.version), font, 12.)
                .with_color(accent)
                .with_style(Properties {
                    weight: Weight::Semibold,
                    ..Default::default()
                })
                .finish(),
        )
        .with_background_color(ColorU::new(accent.r, accent.g, accent.b, 32))
        .with_border(
            Border::all(1.).with_border_color(ColorU::new(accent.r, accent.g, accent.b, 90)),
        )
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(99.)))
        .with_horizontal_padding(8.)
        .with_vertical_padding(2.)
        .finish();

        let version_row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(6.)
            .with_child(
                Text::new_inline(format!("v{}", update.current_version), font, 12.)
                    .with_color(text_sub)
                    .finish(),
            )
            .with_child(
                Text::new_inline("→", font, 12.)
                    .with_color(text_sub)
                    .finish(),
            )
            .with_child(version_badge)
            .finish();

        let header = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(12.)
            .with_child(mascot)
            .with_child(
                Flex::column()
                    .with_cross_axis_alignment(CrossAxisAlignment::Start)
                    .with_spacing(4.)
                    .with_child(
                        Text::new(format!("Brasa {} is ready", update.version), font, 16.)
                            .with_color(text_main)
                            .with_style(Properties {
                                weight: Weight::Bold,
                                ..Default::default()
                            })
                            .finish(),
                    )
                    .with_child(version_row)
                    .finish(),
            )
            .finish();

        let mut content = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_child(
                Container::new(header)
                    .with_margin_right(24.)
                    .with_margin_bottom(16.)
                    .finish(),
            );

        let notes_items = parse_release_notes(&update.notes);
        if !notes_items.is_empty() {
            let notes_text_main = blended_colors::text_main(theme, notes_bg);
            let notes_text_sub = blended_colors::text_sub(theme, notes_bg);
            let mut list = Flex::column()
                .with_cross_axis_alignment(CrossAxisAlignment::Start)
                .with_spacing(10.)
                .with_child(
                    Text::new("What's new", font, 11.)
                        .with_color(notes_text_sub)
                        .with_style(Properties {
                            weight: Weight::Semibold,
                            ..Default::default()
                        })
                        .finish(),
                );

            for item in notes_items {
                let bullet = Container::new(
                    ConstrainedBox::new(Empty::new().finish())
                        .with_width(5.)
                        .with_height(5.)
                        .finish(),
                )
                .with_background_color(accent)
                .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                .with_margin_top(6.)
                .finish();

                let text_col = if let Some(heading) = item.heading {
                    Flex::column()
                        .with_cross_axis_alignment(CrossAxisAlignment::Start)
                        .with_spacing(2.)
                        .with_child(
                            Text::new(heading, font, 13.)
                                .with_color(notes_text_main)
                                .with_style(Properties {
                                    weight: Weight::Semibold,
                                    ..Default::default()
                                })
                                .soft_wrap(true)
                                .finish(),
                        )
                        .with_child(
                            Text::new(item.body, font, 12.5)
                                .with_color(notes_text_sub)
                                .soft_wrap(true)
                                .finish(),
                        )
                        .finish()
                } else {
                    Text::new(item.body, font, 13.)
                        .with_color(notes_text_main)
                        .soft_wrap(true)
                        .finish()
                };

                list.add_child(
                    Flex::row()
                        .with_cross_axis_alignment(CrossAxisAlignment::Start)
                        .with_spacing(10.)
                        .with_child(bullet)
                        .with_child(Shrinkable::new(1., text_col).finish())
                        .finish(),
                );
            }

            let scrollable_notes = ClippedScrollable::vertical(
                self.state_handles.notes_scroll.clone(),
                Container::new(list.finish())
                    .with_uniform_padding(14.)
                    .finish(),
                ScrollbarWidth::Auto,
                theme.nonactive_ui_detail().into(),
                theme.active_ui_detail().into(),
                UiFill::None,
            )
            .finish();

            let notes_card = Container::new(
                ConstrainedBox::new(scrollable_notes)
                    .with_max_height(NOTES_MAX_HEIGHT)
                    .with_width(MODAL_WIDTH)
                    .finish(),
            )
            .with_background_color(notes_bg)
            .with_border(Border::all(1.).with_border_fill(theme.outline()))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
            .with_margin_bottom(14.)
            .finish();

            content.add_child(notes_card);
        }

        content.add_child(
            Container::new(
                Text::new(
                    "Brasa will close to install the update and reopen automatically.",
                    font,
                    12.,
                )
                .with_color(text_sub)
                .soft_wrap(true)
                .finish(),
            )
            .with_margin_bottom(20.)
            .finish(),
        );

        content.add_child(self.render_buttons(appearance, is_installing));

        let mut modal = Stack::new();
        modal.add_child(
            Container::new(
                ConstrainedBox::new(content.finish())
                    .with_width(MODAL_WIDTH)
                    .finish(),
            )
            .with_background_color(bg)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(CORNER_RADIUS)))
            .with_border(Border::all(1.).with_border_fill(theme.outline()))
            .with_uniform_padding(PANEL_PADDING)
            .with_drop_shadow(DropShadow::default())
            .finish(),
        );
        modal.add_positioned_child(
            self.render_close_button(appearance),
            OffsetPositioning::offset_from_parent(
                vec2f(-12., 12.),
                ParentOffsetBounds::ParentByPosition,
                ParentAnchor::TopRight,
                ChildAnchor::TopRight,
            ),
        );

        let modal = Dismiss::new(modal.finish())
            .on_dismiss(|ctx, _app| ctx.dispatch_typed_action(BrasaUpdateModalAction::Later))
            .prevent_interaction_with_other_elements()
            .finish();

        let mut stack = Stack::new();
        stack.add_positioned_child(
            modal,
            OffsetPositioning::offset_from_parent(
                vec2f(0., 0.),
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::Center,
                ChildAnchor::Center,
            ),
        );

        Container::new(Align::new(stack.finish()).finish())
            .with_background_color(ColorU::new(0, 0, 0, BACKDROP_OPACITY))
            .with_corner_radius(app.windows().window_corner_radius())
            .finish()
    }
}
