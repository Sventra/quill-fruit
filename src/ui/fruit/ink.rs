//! Fruit design's text on glass, row by row. Over Clear glass with Text on
//! glass at Auto, a chat row's text is dark where the flare behind it is
//! light at every moment of its animation and light elsewhere, read from
//! the flare's brightness map (`quill::fruit::brightness`).
//!
//! Each row records where it sat in the last frame drawn (a probe painted
//! with it). Its ink is decided only from a place it held for two frames in
//! a row, and kept while it moves, so rows never flip while the list
//! scrolls; they settle once it stops.
#![deny(clippy::indexing_slicing)]

use super::super::chat_row::RowInk;
use gpui_kit::*;
use quill::fruit::FruitLook;
use quill::fruit::brightness::{BrightnessMap, Ink, RowTone, row_tone};
use quill::fruit::flare::FlareSpec;
use quill::fruit::{FruitGlass, TextOnGlass};
use std::collections::HashMap;
use std::rc::Rc;

/// Fruit's dark ink, and its secondary shade.
const DARK: u32 = 0x15121e;
const DARK_SECONDARY_ALPHA: f32 = 0.72;

/// What the rows read: Fruit's choices and the map, while rows decide.
#[derive(Clone)]
struct RowsInk {
    glass: FruitGlass,
    text: TextOnGlass,
    map: Rc<BrightnessMap>,
}

/// One row's place (top and bottom, 0 to 1 of the window) and its ink.
#[derive(Clone, Copy, PartialEq)]
struct Seat {
    span: (f32, f32),
    settled: Option<RowTone>,
}

thread_local! {
    static ROWS: std::cell::Cell<Option<RowsInk>> = const { std::cell::Cell::new(None) };
    static MAP: std::cell::Cell<Option<(FlareSpec, Rc<BrightnessMap>)>> =
        const { std::cell::Cell::new(None) };
    static SEATS: std::cell::Cell<Option<HashMap<i64, Seat>>> = const { std::cell::Cell::new(None) };
}

/// Sets what rows read from the look in force (`apply_appearance`). The map
/// is worked out again only when the flare's colours or shape change.
pub(in crate::ui) fn sync(look: FruitLook, glass: FruitGlass, text: TextOnGlass) {
    let rows = match look {
        FruitLook::On(spec) => {
            let cached = MAP.with(std::cell::Cell::take);
            let map = match cached {
                Some((built_for, map)) if built_for == spec => map,
                _ => Rc::new(BrightnessMap::new(&spec)),
            };
            MAP.with(|cell| cell.set(Some((spec, map.clone()))));
            Some(RowsInk { glass, text, map })
        }
        FruitLook::Off => {
            MAP.with(|cell| cell.set(None));
            SEATS.with(|cell| cell.set(None));
            None
        }
    };
    let changed = ROWS.with(|cell| {
        let before = cell.take();
        let changed = match (&before, &rows) {
            (Some(a), Some(b)) => {
                a.glass != b.glass || a.text != b.text || !Rc::ptr_eq(&a.map, &b.map)
            }
            (None, None) => false,
            _ => true,
        };
        cell.set(rows);
        changed
    });
    if changed {
        // Every row decides again from where it sits.
        SEATS.with(|cell| {
            let seats = cell.take().map(|seats| {
                seats
                    .into_iter()
                    .map(|(id, seat)| {
                        (
                            id,
                            Seat {
                                settled: None,
                                ..seat
                            },
                        )
                    })
                    .collect()
            });
            cell.set(seats);
        });
    }
}

fn with_seats<R>(f: impl FnOnce(&mut HashMap<i64, Seat>) -> R) -> R {
    SEATS.with(|cell| {
        let mut seats = cell.take().unwrap_or_default();
        let out = f(&mut seats);
        cell.set(Some(seats));
        out
    })
}

fn rows() -> Option<RowsInk> {
    ROWS.with(|cell| {
        let rows = cell.take();
        cell.set(rows.clone());
        rows
    })
}

/// Records where row `id` was drawn, as a fraction of the window.
fn note_seat(id: i64, top: f32, bottom: f32) {
    let span = (top, bottom);
    let rows = rows();
    with_seats(|seats| {
        let previous = seats.get(&id).copied();
        let settled = match previous {
            // Held its place for two frames: decide from it.
            Some(seat) if seat.span == span => match (seat.settled, &rows) {
                (Some(tone), _) => Some(tone),
                (None, Some(rows)) => Some(row_tone(&rows.map, span, rows.glass, rows.text)),
                (None, None) => None,
            },
            // Moving: keep what it had.
            Some(seat) => seat.settled,
            None => None,
        };
        seats.insert(id, Seat { span, settled });
    });
}

/// A probe for row `id`: an empty canvas over the row that records where it
/// is drawn. Nothing while Fruit draws no rows' ink.
pub(in crate::ui) fn row_probe(id: i64) -> Option<AnyElement> {
    let rows = rows()?;
    if rows.text != TextOnGlass::Auto || rows.glass != FruitGlass::Clear {
        return None;
    }
    Some(
        canvas(
            move |bounds, window, _| {
                let height = f32::from(window.viewport_size().height).max(1.0);
                let top = f32::from(bounds.origin.y) / height;
                let bottom = f32::from(bounds.origin.y + bounds.size.height) / height;
                note_seat(id, top, bottom);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element(),
    )
}

/// `ink` with Fruit's dark text where row `id` takes it.
pub(in crate::ui) fn row_ink_of(id: i64, ink: RowInk) -> RowInk {
    let Some(rows) = rows() else {
        return ink;
    };
    let tone = match (rows.text, rows.glass) {
        (TextOnGlass::Dark, _) => Some(RowTone {
            ink: Ink::Dark,
            shade: 0.0,
        }),
        (TextOnGlass::Light, _) | (TextOnGlass::Auto, FruitGlass::Tinted) => None,
        (TextOnGlass::Auto, FruitGlass::Clear) => {
            with_seats(|seats| seats.get(&id).and_then(|seat| seat.settled))
        }
    };
    let Some(tone) = tone else {
        return ink;
    };
    // Just enough black under light text where the flare can be too light.
    let ink = if tone.shade > 0.0 {
        RowInk {
            fill: ink.fill.blend(black().opacity(tone.shade)),
            ..ink
        }
    } else {
        ink
    };
    match tone.ink {
        Ink::Theme => ink,
        Ink::Dark => {
            let text: Hsla = rgb(DARK).into();
            RowInk {
                title: Some(text),
                secondary: text.opacity(DARK_SECONDARY_ALPHA),
                ..ink
            }
        }
    }
}

/// How many rows settled dark, and how many with a shade (tests).
#[cfg(test)]
pub(in crate::ui) fn settled() -> (usize, usize) {
    with_seats(|seats| {
        let ink = |s: &&Seat| s.settled.map(|tone| tone.ink);
        let dark = seats.values().filter(|s| ink(s) == Some(Ink::Dark)).count();
        let shaded = seats
            .values()
            .filter(|s| s.settled.is_some_and(|tone| tone.shade > 0.0))
            .count();
        (dark, shaded)
    })
}
