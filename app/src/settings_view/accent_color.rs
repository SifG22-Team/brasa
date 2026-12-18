//! Accent color picker in Settings > Appearance: lets the user switch Brasa's accent color and
//! Brasita's flame palette between presets or follow the active theme.

use std::collections::HashMap;

use brasa_core::ui::theme::color::internal_colors;
use brasaui::assets::asset_cache::AssetSource;
use brasaui::elements::{
    Align, Border, CacheOption, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment,
    Element, Empty, Flex, Hoverable, Image, MainAxisAlignment, MainAxisSize, MouseStateHandle,
    ParentElement, Radius, Text, Wrap,
};
use brasaui::fonts::{Properties, Weight};
use brasaui::platform::Cursor;
use brasaui::{AppContext, Entity, SingletonEntity, TypedActionView, View, ViewContext};
use enum_iterator::all;
use pathfinder_color::ColorU;

use crate::appearance::Appearance;
use crate::settings::{AccentColorPreset, AccentColorSettings};

#[derive(Clone, Debug)]
pub enum AccentColorAction {
    Select(AccentColorPreset),
}

pub struct AccentColorView {
    swatch_mouse_states: HashMap<AccentColorPreset, MouseStateHandle>,
}

impl AccentColorView {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        ctx.subscribe_to_model(&AccentColorSettings::handle(ctx), |_, _, _, ctx| {
            ctx.notify();
        });
        let swatch_mouse_states = all::<AccentColorPreset>()
            .map(|preset| (preset, MouseStateHandle::default()))
            .collect();
        Self {
            swatch_mouse_states,
        }
    }
}

impl Entity for AccentColorView {
    type Event = ();
}

impl View for AccentColorView {
    fn ui_name() -> &'static str {
        "AccentColorView"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();
        let surface = theme.surface_1().into_solid();
        let font = appearance.ui_font_family();
        let current = AccentColorSettings::current(app);
        let text_main = internal_colors::text_main(theme, surface);
        let text_sub = internal_colors::text_sub(theme, surface);
        let active_accent = theme.accent().into_solid();
        let border_default = theme.outline().into_solid();

        let mascot = ConstrainedBox::new(
            Image::new(
                AssetSource::Bundled {
                    path: current.mascot_svg_path(),
                },
                CacheOption::BySize,
            )
            .finish(),
        )
        .with_width(34.)
        .with_height(34.)
        .finish();

        let header = Flex::row()
            .with_spacing(12.)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(mascot)
            .with_child(
                Flex::column()
                    .with_spacing(2.)
                    .with_child(
                        Text::new("Accent & Brasita color", font, 14.)
                            .with_color(text_main)
                            .with_style(Properties {
                                weight: Weight::Semibold,
                                ..Default::default()
                            })
                            .finish(),
                    )
                    .with_child(
                        Text::new(
                            "Changes Brasa's highlight color and recolors Brasita.",
                            font,
                            12.,
                        )
                        .with_color(text_sub)
                        .finish(),
                    )
                    .finish(),
            )
            .finish();

        let mut swatches = Wrap::row().with_spacing(8.).with_run_spacing(8.);
        for preset in all::<AccentColorPreset>() {
            let selected = preset == current;
            let mouse_state = self
                .swatch_mouse_states
                .get(&preset)
                .cloned()
                .unwrap_or_default();
            let dot_color = preset.color().unwrap_or(active_accent);
            let ring_color = if selected {
                active_accent
            } else {
                border_default
            };
            let bg_idle = if selected {
                ColorU::new(active_accent.r, active_accent.g, active_accent.b, 32)
            } else {
                ColorU::transparent_black()
            };
            let bg_hover = ColorU::new(text_main.r, text_main.g, text_main.b, 18);

            let chip = Hoverable::new(mouse_state, move |state| {
                let bg = if state.is_hovered() && !selected {
                    bg_hover
                } else {
                    bg_idle
                };
                let dot = Container::new(
                    ConstrainedBox::new(Empty::new().finish())
                        .with_width(14.)
                        .with_height(14.)
                        .finish(),
                )
                .with_background_color(dot_color)
                .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                .finish();

                let label_color = if selected { text_main } else { text_sub };
                Container::new(
                    Flex::row()
                        .with_main_axis_size(MainAxisSize::Min)
                        .with_main_axis_alignment(MainAxisAlignment::Center)
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_spacing(8.)
                        .with_child(dot)
                        .with_child(
                            Text::new(preset.label(), font, 12.)
                                .with_color(label_color)
                                .with_style(Properties {
                                    weight: if selected {
                                        Weight::Semibold
                                    } else {
                                        Weight::Normal
                                    },
                                    ..Default::default()
                                })
                                .finish(),
                        )
                        .finish(),
                )
                .with_padding_left(10.)
                .with_padding_right(12.)
                .with_padding_top(6.)
                .with_padding_bottom(6.)
                .with_background_color(bg)
                .with_border(
                    Border::all(if selected { 1.5 } else { 1. }).with_border_color(ring_color),
                )
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(16.)))
                .finish()
            })
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(AccentColorAction::Select(preset));
            })
            .finish();

            swatches.add_child(chip);
        }

        Align::new(
            Flex::column()
                .with_spacing(14.)
                .with_child(header)
                .with_child(swatches.finish())
                .finish(),
        )
        .left()
        .finish()
    }
}

impl TypedActionView for AccentColorView {
    type Action = AccentColorAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        let AccentColorAction::Select(preset) = *action;
        AccentColorSettings::handle(ctx).update(ctx, |settings, ctx| {
            settings.set_preset(preset, ctx);
        });
    }
}
