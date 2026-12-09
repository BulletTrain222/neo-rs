//! The Whinny races mod's betting screen (play/race.rs; the user's request of 2026-12-09; this
//! build's own art, from no spec): a box in the middle of the screen while it is open, with the
//! Whinny picked in its colour, the three bets and what each pays back, the purse, and the
//! buttons. Play's own input moves the picks (`race_input`); this only draws them.
use bevy::prelude::*;

use crate::PlayState;
use neopets_sim::race::{Bet, STAKE};

#[derive(Component)]
pub struct BetScreen;

/// The colours' swatches on the screen (the racers' coats are recoloured from the disc's).
const SWATCH: [[f32; 3]; 6] = [[0.9, 0.2, 0.2], [0.25, 0.45, 0.95], [0.25, 0.8, 0.3], [0.6, 0.3, 0.9], [1.0, 0.45, 0.75], [0.95, 0.95, 0.95]];

/// Each frame: the screen built again when what it shows changes, and gone when it closes.
pub fn show_bet_screen(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    menu: Option<Res<crate::menu_view::Menu>>,
    screens: Query<Entity, With<BetScreen>>,
    mut last: Local<Option<(usize, usize, i32)>>,
) {
    // Not over a menu page.
    let playing = menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY);
    let now = play.as_ref().filter(|_| playing).and_then(|p| p.play.race_screen());
    if now == *last {
        return;
    }
    *last = now;
    for e in &screens {
        commands.entity(e).despawn();
    }
    let Some((k, b, purse)) = now else { return };
    let font = |px: f32| TextFont { font_size: bevy::text::FontSize::Px(px), ..default() };
    let cream = TextColor(Color::srgb(1.0, 0.95, 0.75));
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            GlobalZIndex(950),
            BetScreen,
        ))
        .with_children(|root| {
            root.spawn((
                Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(10), padding: UiRect::all(px(22)), border_radius: BorderRadius::all(px(8)), min_width: px(420), ..default() },
                BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.85)),
            ))
            .with_children(|b_| {
                b_.spawn((Text::new(format!("Whinny Races: bet {STAKE} NP")), font(30.0), TextColor(Color::srgb(1.0, 0.85, 0.3))));
                // The Whinny, in its colour.
                b_.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|row| {
                    row.spawn((Text::new("<"), font(30.0), cream));
                    let c = SWATCH[k];
                    row.spawn((Node { width: px(26), height: px(26), border_radius: BorderRadius::all(px(13)), ..default() }, BackgroundColor(Color::srgb(c[0], c[1], c[2]))));
                    row.spawn((Text::new(crate::play::race::NAMES[k]), font(30.0), cream));
                    row.spawn((Text::new(">"), font(30.0), cream));
                });
                // The bets.
                for (i, bet) in Bet::ALL.iter().enumerate() {
                    let picked = i == b;
                    let what = match bet {
                        Bet::Win => "1st",
                        Bet::Place => "1st or 2nd",
                        Bet::Show => "1st, 2nd or 3rd",
                    };
                    b_.spawn((
                        Text::new(format!("{}  ({what})  pays {} NP", bet.name(), bet.pays())),
                        font(22.0),
                        TextColor(if picked { Color::srgb(1.0, 0.85, 0.3) } else { Color::srgb(0.75, 0.72, 0.62) }),
                        BackgroundColor(if picked { Color::srgba(1.0, 1.0, 1.0, 0.12) } else { Color::NONE }),
                        Node { padding: UiRect::axes(px(12), px(3)), ..default() },
                    ));
                }
                b_.spawn((Text::new(format!("You have {purse} NP")), font(20.0), cream));
                b_.spawn((Text::new("Left/Right: Whinny   Up/Down: bet   Circle: place the bet   Triangle: back"), font(16.0), TextColor(Color::srgb(0.7, 0.7, 0.7))));
            });
        });
}
